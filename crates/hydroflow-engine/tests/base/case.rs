//! Test-side description of a run, and a watched engine that audits every step.

use hydroflow_engine::base::{Base, Grid, Setup, Side, StepInfo};

use crate::audit;

pub const WALLS: [Edge; 4] = [Edge::Wall; 4];
/// A dt_max above any stable step of these trials: the engine chooses.
pub const FREE: f64 = 1e6;

/// Mirror of the engine's side conditions, order west, east, south, north.
#[derive(Clone, Copy, Debug)]
pub enum Edge {
    Wall,
    Discharge { q: f64, speed: Option<f64> },
    Level { eta: f64, speed: f64 },
    Free,
}

#[derive(Clone)]
pub struct Case {
    pub nx: usize,
    pub ny: usize,
    pub dx: f64,
    pub bed: Vec<f64>,
    pub manning: Vec<f64>,
    pub sides: [Edge; 4],
    pub h: Vec<f64>,
    pub u: Vec<f64>,
    pub v: Vec<f64>,
}

impl Case {
    /// Water at rest, frictionless, four walls.
    pub fn new(nx: usize, ny: usize, dx: f64, bed: Vec<f64>, h: Vec<f64>) -> Self {
        Case {
            nx,
            ny,
            dx,
            bed,
            manning: vec![0.0; nx * ny],
            sides: WALLS,
            h,
            u: vec![0.0; (nx + 1) * ny],
            v: vec![0.0; nx * (ny + 1)],
        }
    }

    pub fn closed(&self) -> bool {
        self.sides.iter().all(|s| matches!(s, Edge::Wall))
    }

    pub fn engine(&self) -> Result<Base, String> {
        let side = |e: Edge| match e {
            Edge::Wall => Side::Wall,
            Edge::Discharge { q, speed } => Side::Discharge {
                q,
                speed,
                rate: 0.0,
            },
            Edge::Level { eta, speed } => Side::Level {
                eta,
                speed,
                rate: 0.0,
            },
            Edge::Free => Side::Free,
        };
        let [w, e, s, n] = self.sides;
        let grid = Grid {
            nx: self.nx,
            ny: self.ny,
            dx: self.dx,
        };
        let setup = Setup {
            grid,
            bed: self.bed.clone(),
            manning: self.manning.clone(),
            sides: grid.whole([side(w), side(e), side(s), side(n)]),
        };
        Base::new(
            setup,
            self.h.clone(),
            Some(self.u.clone()),
            Some(self.v.clone()),
        )
    }
}

/// Copy of the engine state, so that the audit never trusts borrowed buffers.
#[derive(Clone, PartialEq)]
pub struct State {
    pub h: Vec<f64>,
    pub u: Vec<f64>,
    pub v: Vec<f64>,
}

impl State {
    pub fn of(base: &Base) -> State {
        State {
            h: base.h().to_vec(),
            u: base.u().to_vec(),
            v: base.v().to_vec(),
        }
    }

    pub fn bits(&self) -> Vec<u64> {
        [&self.h, &self.u, &self.v]
            .into_iter()
            .flatten()
            .map(|x| x.to_bits())
            .collect()
    }
}

/// An engine whose every step is audited.
pub struct Watch {
    pub case: Case,
    pub base: Base,
    pub state: State,
    pub fx: Vec<f64>,
    pub fy: Vec<f64>,
    pub steps: usize,
    pub redone: u64,
}

impl Watch {
    pub fn new(case: &Case) -> Result<Watch, String> {
        let base = case.engine()?;
        let state = State::of(&base);
        if state.h != case.h || state.u.len() != case.u.len() || state.v.len() != case.v.len() {
            return Err("new() altered the initial depths or field sizes".into());
        }
        Ok(Watch {
            case: case.clone(),
            fx: vec![0.0; state.u.len()],
            fy: vec![0.0; state.v.len()],
            base,
            state,
            steps: 0,
            redone: 0,
        })
    }

    pub fn step(&mut self, dt_max: f64) -> Result<StepInfo, String> {
        self.steps += 1;
        let step = self.steps;
        let info = self
            .base
            .step(dt_max)
            .map_err(|e| format!("step {step}: engine error: {e}"))?;
        let after = State::of(&self.base);
        let (fx, fy) = self.base.fluxes();
        let (fx, fy) = (fx.to_vec(), fy.to_vec());
        audit::audit(&audit::Step {
            case: &self.case,
            before: &self.state,
            after: &after,
            flux: [&fx, &fy],
            dt_max,
            info: &info,
        })
        .map_err(|e| format!("step {step} (dt={:e}): {e}", info.dt))?;
        self.redone += u64::from(info.redone);
        self.state = after;
        self.fx = fx;
        self.fy = fy;
        Ok(info)
    }

    /// Advance by a duration with audited steps, stopping on any violation.
    pub fn run(&mut self, name: &str, duration: f64) {
        let mut time = 0.0;
        while duration - time > 1e-12 * duration {
            match self.step(duration - time) {
                Ok(info) => time += info.dt,
                Err(message) => panic!("{name}: {message}"),
            }
        }
    }
}

pub fn start(name: &str, case: &Case) -> Watch {
    match Watch::new(case) {
        Ok(watch) => watch,
        Err(message) => panic!("{name}: {message}"),
    }
}

/// Largest difference of two fields; a NaN is an infinite gap.
pub fn largest_gap(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len(), "field sizes differ");
    a.iter().zip(b).fold(0.0, |worst, (x, y)| {
        let gap = (x - y).abs();
        if gap.is_nan() {
            f64::INFINITY
        } else {
            worst.max(gap)
        }
    })
}

//! Test-side description of a run, and a watched engine that cuts steps itself.

use hydroflow_engine::base::{Base, Grid, Setup, Side, StepInfo};

use crate::audit;

pub const WALLS: [Edge; 4] = [Edge::Wall; 4];
const MAX_HALVINGS: u32 = 30;

/// Mirror of the engine's side conditions, order west, east, south, north.
#[derive(Clone, Copy, Debug)]
pub enum Edge {
    Wall,
    Discharge { q: f64, speed: Option<f64> },
    Level { eta: f64, speed: f64 },
    Free,
}

impl Edge {
    pub fn is_wall(self) -> bool {
        matches!(self, Edge::Wall)
    }
}

#[derive(Clone)]
pub struct Case {
    pub nx: usize,
    pub ny: usize,
    pub dx: f64,
    pub bed: Vec<f64>,
    pub manning: Vec<f64>,
    pub sides: [Edge; 4],
    /// Bounds of Fr^2 for sigma; only D7 departs from the convention.
    pub sigma: [f64; 2],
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
            sigma: [0.64, 1.0],
            h,
            u: vec![0.0; (nx + 1) * ny],
            v: vec![0.0; nx * (ny + 1)],
        }
    }

    pub fn closed(&self) -> bool {
        self.sides.iter().all(|s| s.is_wall())
    }

    pub fn engine(&self) -> Result<Base, String> {
        let side = |e: Edge| match e {
            Edge::Wall => Side::Wall,
            Edge::Discharge { q, speed } => Side::Discharge { q, speed },
            Edge::Level { eta, speed } => Side::Level { eta, speed },
            Edge::Free => Side::Free,
        };
        let [w, e, s, n] = self.sides;
        let setup = Setup {
            grid: Grid {
                nx: self.nx,
                ny: self.ny,
                dx: self.dx,
            },
            bed: self.bed.clone(),
            manning: self.manning.clone(),
            sides: [side(w), side(e), side(s), side(n)],
            sigma: self.sigma,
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

/// An engine whose every accepted sub-step is audited.
pub struct Watch {
    pub case: Case,
    pub base: Base,
    pub state: State,
    pub fx: Vec<f64>,
    pub fy: Vec<f64>,
    /// Accepted sub-steps and refused attempts so far.
    pub pieces: usize,
    pub refused: usize,
}

impl Watch {
    pub fn new(case: &Case) -> Result<Watch, String> {
        let base = case.engine()?;
        let state = State::of(&base);
        let given = State {
            h: case.h.clone(),
            u: case.u.clone(),
            v: case.v.clone(),
        };
        if state.h != given.h || state.u.len() != given.u.len() || state.v.len() != given.v.len() {
            return Err("new() altered the initial depths or field sizes".into());
        }
        Ok(Watch {
            case: case.clone(),
            fx: vec![0.0; state.u.len()],
            fy: vec![0.0; state.v.len()],
            base,
            state,
            pieces: 0,
            refused: 0,
        })
    }

    /// Advance by dt with step() only, halving refused steps at most 30 times.
    pub fn advance(&mut self, dt: f64) -> Result<(), String> {
        self.cut(dt, 0)
    }

    fn cut(&mut self, dt: f64, depth: u32) -> Result<(), String> {
        let energy = self.base.energy();
        match self.base.step(dt) {
            Ok(info) => self.accept(dt, energy, &info),
            Err(failure) => {
                self.refused += 1;
                if State::of(&self.base).bits() != self.state.bits()
                    || self.base.energy().to_bits() != energy.to_bits()
                {
                    return Err(format!("refused step dt={dt:e} changed the state"));
                }
                if depth >= MAX_HALVINGS {
                    return Err(format!(
                        "NotConverged after {MAX_HALVINGS} halvings: dt={:e} residual={:e}",
                        failure.dt, failure.residual
                    ));
                }
                self.cut(dt / 2.0, depth + 1)?;
                self.cut(dt / 2.0, depth + 1)
            }
        }
    }

    fn accept(&mut self, dt: f64, claimed_before: f64, info: &StepInfo) -> Result<(), String> {
        let after = State::of(&self.base);
        let (fx, fy) = self.base.fluxes();
        let (fx, fy) = (fx.to_vec(), fy.to_vec());
        self.pieces += 1;
        let step = audit::Step {
            case: &self.case,
            before: &self.state,
            after: &after,
            flux: [&fx, &fy],
            dt,
            info,
            claimed_energy: [claimed_before, self.base.energy()],
        };
        let faults = audit::audit(&step);
        if !faults.is_empty() {
            return Err(format!(
                "sub-step {} (dt={dt:e}): {}",
                self.pieces,
                faults.join("; ")
            ));
        }
        self.state = after;
        self.fx = fx;
        self.fy = fy;
        Ok(())
    }

    /// Advance and stop the test on the first violation.
    pub fn must(&mut self, name: &str, dt: f64) {
        if let Err(message) = self.advance(dt) {
            panic!("{name}: {message}");
        }
    }
}

pub fn start(name: &str, case: &Case) -> Watch {
    match Watch::new(case) {
        Ok(watch) => watch,
        Err(message) => panic!("{name}: {message}"),
    }
}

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

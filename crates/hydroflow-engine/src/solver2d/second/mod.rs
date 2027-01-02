//! Second-order integration, with optional pressure where vertical motion
//! matters. See docs/science/models/second-order.md.

mod assemble;
#[cfg(test)]
mod balance_tests;
mod edges;
#[cfg(test)]
mod energy_tests;
mod face;
mod fed;
mod flow;
mod geometry;
mod growth;
mod mask;
mod parallel;
mod pressure;
mod profile;
mod ramp;
mod region;
mod shut;
mod sides;
mod solve;
mod step;
#[cfg(test)]
mod tests;

use hydroflow_model::hydraulic::{HydraulicStudy, MAX_STEPS, Stop};
use rayon::ThreadPool;

use super::{
    BoundaryBalance, FineState, OpeningFlow, OpeningState, Restart,
    boundary::{Limits, Moment, OpenFaces},
    restart,
    state::{Grid, State},
    step::cfl_limit,
};
use crate::Real;
use flow::{Flow, Row, Scratch};
use mask::Mask;
use parallel::Team;
use ramp::Ramps;
use region::{Region, Water};
use step::{Input, Output};

pub use region::EnrichedState;

/// Halvings of a step that would drain a cell, before the run fails.
const RETRIES: u32 = 40;
/// Profiles go flat and pressure fades out below these depths, or below these
/// shares of a cell where cells are small.
const THIN_DEPTH: Real = 0.01;

/// The part of the state that only some schemes have.
#[derive(Clone, Copy)]
pub struct Enriched<'a> {
    region: Option<(&'a Region, &'a Grid<'a>, &'a [Row])>,
    faces: Option<[&'a [Real]; 2]>,
    openings: Option<(&'a [Real], &'a [OpeningFlow])>,
    fine: Option<[&'a [Real]; 2]>,
}

impl Enriched<'_> {
    /// Plain shallow water.
    pub const NONE: Self = Self {
        region: None,
        faces: None,
        openings: None,
        fine: None,
    };

    /// Copy what a restart needs. `None` without enrichment.
    pub fn save(&self) -> Option<EnrichedState> {
        self.region
            .map(|(region, grid, rows)| region.save(grid, rows))
    }

    /// Cells whose pressure is solved for at this step.
    pub fn cells(&self) -> Option<usize> {
        self.region.map(|(region, ..)| region.count)
    }

    /// Copy the face speeds that a restart needs. `None` unless they are unknowns.
    pub fn save_faces(&self) -> Option<[Vec<Real>; 2]> {
        self.faces.map(|faces| faces.map(<[Real]>::to_vec))
    }

    /// Copy the state of the structures. `None` without structures.
    pub fn save_openings(&self) -> Option<OpeningState> {
        self.openings.map(|(speeds, flows)| OpeningState {
            speeds: speeds.to_vec(),
            flows: flows.to_vec(),
        })
    }

    /// Copy the state of a divided grid. `None` on a whole one.
    pub fn save_fine(&self) -> Option<FineState> {
        self.fine.map(|[depths, speeds]| FineState {
            h: depths.to_vec(),
            speeds: speeds.to_vec(),
        })
    }

    /// Water through each opening, by structure. Empty without structures.
    pub fn opening_flows(&self) -> &[OpeningFlow] {
        self.openings.map_or(&[], |(_, flows)| flows)
    }
}

impl<'a> Enriched<'a> {
    pub(super) fn with_faces(
        u: &'a [Real],
        v: &'a [Real],
        openings: Option<(&'a [Real], &'a [OpeningFlow])>,
    ) -> Self {
        Self {
            region: None,
            faces: Some([u, v]),
            openings,
            fine: None,
        }
    }

    /// Depths of the fine cells and speeds of their faces.
    pub(super) fn with_fine(depths: &'a [Real], speeds: &'a [Real]) -> Self {
        Self {
            fine: Some([depths, speeds]),
            ..Self::NONE
        }
    }

    /// Depth of every cell after division, in the order of the study's division.
    pub fn fine_depths(&self) -> Option<&'a [Real]> {
        self.fine.map(|[depths, _]| depths)
    }
}

/// Buffers of one integration.
struct Solver<'a> {
    study: &'a HydraulicStudy,
    grid: Grid<'a>,
    manning: Option<Vec<Real>>,
    team: Team,
    flow: Flow,
    region: Option<Region>,
    open: OpenFaces,
    /// Accepted fields as the observer sees them, and where they hold water.
    fields: State,
    shown: Mask,
    /// Accepted and provisional states.
    now: Water,
    next: Water,
    /// Rates of change of the accepted state, and where they can differ from zero.
    rates: Vec<Row>,
    changing: Mask,
    scratch: Vec<Scratch>,
    /// Levels that change during the step.
    ramps: Option<Ramps>,
    /// The flow already holds the accepted water.
    loaded: bool,
}

impl Solver<'_> {
    /// Fluxes through the open sides, for the points of the flow.
    fn open_sides(&mut self, when: Moment) -> Result<Limits, String> {
        self.flow.shut(&self.grid, std::iter::empty());
        let flow = std::cell::RefCell::new(&mut self.flow);
        let limits = self.open.prepare_faces(
            self.study,
            when,
            |cell, axis, high| flow.borrow().open_face(&self.grid, cell, axis, high),
            |axis, face, value| flow.borrow_mut().store_open(&self.grid, axis, face, value),
        )?;
        self.flow.shut(&self.grid, self.open.shut());
        Ok(limits)
    }

    /// Water of the first stage: now + dt * rates, then friction.
    /// Returns false when a cell would hold less than no water.
    fn first_stage(&mut self, dt: Real) -> bool {
        let input = Input {
            grid: &self.grid,
            near: self.region.as_ref().map(|r| &r.near),
            least: self.region.as_ref().map_or(0.0, |r| r.fade_depth.0),
            now: &self.now,
            rates: &self.rates,
            changing: &self.changing,
            dt,
        };
        let points = self.region.is_none().then_some(&mut self.flow);
        let mut output = Output {
            water: &mut self.next,
            manning: self.manning.as_deref(),
        };
        step::first(&input, &mut output, points, self.team)
    }

    /// Water of the whole step: now + dt * mean rates of both stages. Friction acts
    /// at once unless a pressure comes before it.
    fn second_stage(&mut self, dt: Real) -> Result<Option<[Real; 2]>, String> {
        let input = Input {
            grid: &self.grid,
            near: self.region.as_ref().map(|r| &r.near),
            least: self.region.as_ref().map_or(0.0, |r| r.fade_depth.0),
            now: &self.now,
            rates: &self.rates,
            changing: &self.changing,
            dt,
        };
        let plain = self.region.is_none();
        let mut output = Output {
            water: &mut self.next,
            manning: self.manning.as_deref().filter(|_| plain),
        };
        step::second(
            &input,
            &mut output,
            &self.flow,
            &mut self.scratch,
            self.team,
        )
    }

    /// Try one Heun step. The pressure follows a trapezoidal rule: projecting each
    /// stage and averaging would push with the geometry of a later time.
    fn attempt(&mut self, time: Real, [dt, end]: [Real; 2]) -> Result<bool, String> {
        if let Some(ramps) = &mut self.ramps {
            ramps.average(
                self.study,
                &self.grid,
                &mut self.open,
                &mut self.rates,
                [time, end],
            )?;
        }
        if !self.first_stage(dt) {
            return Ok(false);
        }
        if let Some(region) = &mut self.region {
            // Cells that this stage dries carry no pressure.
            region.number(&self.grid, &mut self.next);
            region.weaken(&self.grid, &self.next, self.team);
            region.project(&self.grid, &mut self.next.rows, dt, false, self.team)?;
            // Cells just reached start the whole step with their kinematic value.
            region.seed(&self.grid, &mut self.now.rows);
            self.flow.load(&self.grid, &self.next, self.team);
        }
        self.flow.follow(&self.next.wet);
        let sides = self.open_sides(Moment::Over(time, end))?.speeds;
        let Some(speeds) = self.second_stage(dt)? else {
            return Ok(false);
        };
        // The first stage may have accelerated the water past what the step allows.
        let speeds = std::array::from_fn(|a| speeds[a].max(sides[a]));
        if cfl_limit(&self.grid, 1.0, speeds)?.is_some_and(|most| dt > most) {
            return Ok(false);
        }
        if let Some(region) = &mut self.region {
            region.number(&self.grid, &mut self.next);
            region.weaken(&self.grid, &self.next, self.team);
            let (old, manning) = (&self.now.rows, self.manning.as_deref());
            step::push(
                &self.grid,
                region,
                old,
                &mut self.next,
                manning,
                dt,
                self.team,
            );
            region.project(&self.grid, &mut self.next.rows, dt, true, self.team)?;
            return Ok(region.within(&self.grid, &self.next.rows, dt));
        }
        Ok(true)
    }

    /// Advance by one accepted step and return its end.
    fn advance(&mut self, time: Real, period_s: Option<u32>) -> Result<Real, String> {
        let (balance, team) = (self.open.balance, self.team);
        if let Some(region) = &mut self.region {
            region.begin(&self.grid, &mut self.now, team);
            region.weaken(&self.grid, &self.now, team);
        }
        if !self.loaded {
            self.flow.load(&self.grid, &self.now, team);
        }
        self.flow.follow(&self.now.wet);
        let mut limits = self.open_sides(Moment::At(time))?;
        let (rates, changing) = (&mut self.rates, &mut self.changing);
        let speeds = self
            .flow
            .rates(&self.grid, rates, changing, &mut self.scratch, team)?;
        for (limit, speed) in limits.speeds.iter_mut().zip(speeds) {
            *limit = limit.max(speed);
        }
        let (limit, mut dt, mut end) = self.open.fit(
            self.study,
            time,
            limits.speeds,
            |limit| restart::window(time, self.study.stop, period_s, limits.next_knot, limit),
            |speeds| cfl_limit(&self.grid, self.study.cfl, speeds),
            None,
        )?;
        let outward = self.open.fluxes();
        self.ramps = Ramps::new(
            self.study,
            &self.open,
            (&self.grid, &self.flow),
            &self.rates,
            [time, end],
        );
        let near = self.region.as_ref().map(|r| r.near.clone());
        let noted = self.open.balance;
        for _ in 0..=RETRIES {
            if !end.is_finite() || end <= time {
                break;
            }
            if limit.is_none() {
                return Ok(end);
            }
            if self.attempt(time, [dt, end])? {
                std::mem::swap(&mut self.now, &mut self.next);
                if let Some(region) = &mut self.region {
                    region.finish(&self.grid, &self.next.rows, &self.now, dt, team);
                }
                let outward = match &mut self.ramps {
                    Some(ramps) => ramps.outward(outward),
                    None => outward,
                };
                self.open.settle(balance, &outward, time, dt)?;
                let flow = self.region.is_none().then_some(&mut self.flow);
                self.loaded = flow.is_some();
                let (fields, shown) = (&mut self.fields, &mut self.shown);
                step::publish(&self.grid, &self.now, fields, shown, flow, team);
                return Ok(end);
            }
            // The step drained a cell or was too long. Start again from the same state.
            self.open.balance = noted;
            if let (Some(region), Some(near)) = (&mut self.region, &near) {
                region.near.clone_from(near);
                region.number(&self.grid, &mut self.now);
                region.weaken(&self.grid, &self.now, team);
                region.pressure.forget(&self.grid);
            }
            (dt, end) = (0.5 * dt, time + 0.5 * dt);
        }
        Err(format!("time failed to advance with dt={dt}"))
    }

    fn enriched(&self) -> Enriched<'_> {
        Enriched {
            region: (self.region.as_ref()).map(|r| (r, &self.grid, &self.now.rows[..])),
            faces: None,
            openings: None,
            fine: None,
        }
    }
}

pub(super) fn evolve(
    study: &HydraulicStudy,
    saved: Option<&Restart>,
    period_s: Option<u32>,
    pool: Option<&ThreadPool>,
    mut observer: impl FnMut(
        u64,
        Real,
        [&[Real]; 3],
        BoundaryBalance,
        Enriched<'_>,
    ) -> Result<bool, String>,
) -> Result<BoundaryBalance, String> {
    let manning = study
        .resolved_manning()
        .map_err(|error| error.to_string())?
        .filter(|coefficients| coefficients.iter().any(|&n| n > 0.0));
    let grid = Grid::new(study);
    let mut open = OpenFaces::new(study, &grid);
    let (step, mut time, fields) = match saved {
        Some(saved) => {
            open.balance = saved.balance;
            (saved.step, saved.time, saved.state())
        }
        None => (0, 0.0, State::initial(study)),
    };
    let team = Team(pool.map_or(1, ThreadPool::current_num_threads));
    // A single row or column has no width of its own.
    let cell = match (grid.nx, grid.ny) {
        (_, 1) => grid.dx,
        (1, _) => grid.dy,
        _ => grid.dx.min(grid.dy),
    };
    let thin = THIN_DEPTH * cell.min(1.0);
    let (nx, ny, cells) = (grid.nx, grid.ny, grid.bed.len());
    let rows = |i| [fields.h[i], fields.qx[i], fields.qy[i], 0.0];
    let mut now = Water {
        rows: (0..cells).map(rows).collect(),
        wet: Mask::from_fn(nx, ny, |c| fields.h[c] != 0.0),
        deep: Mask::new(nx, ny),
    };
    let past = saved.and_then(|s| s.enriched.as_ref());
    let choice = study.scheme.as_ref().and_then(|s| s.enrichment());
    let region = choice.map(|choice| Region::new(&grid, choice.threshold, thin, &mut now, past));
    let mut solver = Solver {
        study,
        manning,
        team,
        flow: Flow::new(&grid, thin),
        region,
        open,
        shown: now.wet.clone(),
        fields,
        next: Water {
            rows: vec![[0.0; 4]; cells],
            wet: Mask::new(nx, ny),
            deep: Mask::new(nx, ny),
        },
        now,
        rates: vec![[0.0; 4]; cells],
        changing: Mask::new(nx, ny),
        scratch: vec![],
        ramps: None,
        loaded: false,
        grid,
    };
    let mut watch = |solver: &Solver<'_>, step, time| {
        let State { h, qx, qy } = &solver.fields;
        let balance = solver.open.balance;
        observer(step, time, [h, qx, qy], balance, solver.enriched())
    };
    if !watch(&solver, step, time)? {
        return Ok(solver.open.balance);
    }
    for index in step + 1..=MAX_STEPS {
        let mut update = || {
            solver
                .advance(time, period_s)
                .map_err(|why| format!("step {index} at t={time}: {why}"))
        };
        time = match pool {
            Some(pool) => pool.install(update)?,
            None => update()?,
        };
        let done = match study.stop {
            Stop::Steps(count) => index == count,
            Stop::Time(target) => time == target,
        };
        if !watch(&solver, index, time)? || done {
            return Ok(solver.open.balance);
        }
    }
    Err(format!(
        "stop time not reached after {MAX_STEPS} steps at t={time}"
    ))
}

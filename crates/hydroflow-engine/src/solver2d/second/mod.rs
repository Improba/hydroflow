//! Second-order integration, with optional pressure where vertical motion
//! matters. See docs/science/models/second-order.md.

mod flow;
mod geometry;
mod parallel;
mod pressure;
mod profile;
mod region;
mod solve;
mod spans;
#[cfg(test)]
mod tests;

use std::sync::atomic::{AtomicBool, Ordering};

use hydroflow_model::hydraulic::{HydraulicStudy, MAX_STEPS, Stop};
use rayon::ThreadPool;

use super::{
    BoundaryBalance, Restart,
    boundary::{Limits, OpenFaces},
    friction, restart,
    state::{Cell, Grid, State},
    step::cfl_limit,
};
use crate::Real;
use flow::{Flow, Row};
use parallel::Team;
use region::{NEAR, Region};
use spans::{Span, merge};

pub use region::EnrichedState;

/// Halvings of a step that would drain a cell, before the run fails.
const RETRIES: u32 = 12;
/// Profiles go flat and pressure fades out below these depths, or below these
/// shares of a cell where cells are small.
const THIN_DEPTH: Real = 0.01;

/// The part of the state that only enriched runs have.
#[derive(Clone, Copy)]
pub struct Enriched<'a>(Option<(&'a Region, &'a [Row])>);

impl Enriched<'_> {
    /// Plain shallow water.
    pub const NONE: Self = Self(None);

    /// Copy what a restart needs. `None` without enrichment.
    pub fn save(&self) -> Option<EnrichedState> {
        self.0.map(|(region, rows)| region.save(rows))
    }

    /// Cells whose pressure is solved for at this step.
    pub fn cells(&self) -> Option<usize> {
        self.0.map(|(region, _)| region.list.len())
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
    /// Accepted fields as the observer sees them.
    fields: State,
    /// Accepted state, provisional state and both rates of change.
    now: Vec<Row>,
    next: Vec<Row>,
    rates: [Vec<Row>; 2],
    /// Where each of these buffers can differ from zero.
    held: Held,
}

struct Held {
    now: Vec<Span>,
    next: Vec<Span>,
    rates: [Vec<Span>; 2],
    fields: Vec<Span>,
}

impl Solver<'_> {
    /// Rates of change of the given state, with the fastest signals.
    fn balances(&mut self, stage: usize, time: Real) -> Result<Limits, String> {
        let (rows, held) = if stage == 0 {
            (&self.now, &self.held.now)
        } else {
            (&self.next, &self.held.next)
        };
        self.flow.reconstruct(&self.grid, rows, held, self.team);
        let flow = std::cell::RefCell::new(&mut self.flow);
        let mut limits = self.open.prepare_faces(
            self.study,
            time,
            |cell, axis, high| flow.borrow().open_face(&self.grid, cell, axis, high),
            |axis, face, value| flow.borrow_mut().store_open(&self.grid, axis, face, value),
        )?;
        let speeds = self.flow.sweep(&self.grid, self.team)?;
        for (limit, speed) in limits.speeds.iter_mut().zip(speeds) {
            *limit = limit.max(speed);
        }
        let (rates, held) = (&mut self.rates[stage], &mut self.held.rates[stage]);
        self.flow.rates(&self.grid, held, self.team, rates);
        held.clone_from(&self.flow.active);
        Ok(limits)
    }

    /// Set next = now + dt * rates and drop what moves in dry cells.
    /// Returns false when a cell would hold less than no water.
    fn combine(&mut self, dt: Real, second: bool) -> bool {
        let nx = self.grid.nx;
        // Water stays within the reach of the stages that moved it.
        let mut reach = merge(&self.held.now, &self.held.rates[0]);
        if second {
            reach = merge(&reach, &self.held.rates[1]);
        }
        let spans = merge(&reach, &self.held.next);
        let (now, [first, last]) = (&self.now, &self.rates);
        let flags = self.region.as_ref().map(|r| &r.flags);
        let dry = self.grid.dry_depth;
        let failed = AtomicBool::new(false);
        self.team.chunks(&mut self.next, nx, |j, out| {
            for i in spans[j].clone() {
                let c = j * nx + i;
                let old = &now[c];
                let mut new: Row = if second {
                    std::array::from_fn(|k| old[k] + 0.5 * dt * (first[c][k] + last[c][k]))
                } else {
                    std::array::from_fn(|k| old[k] + dt * first[c][k])
                };
                // Rounding alone can leave a drained cell a hair below zero.
                if new[0] < 0.0 && new[0] >= -8.0 * Real::EPSILON * old[0] {
                    new[0] = 0.0;
                }
                if flags.is_none_or(|f| f[c] & NEAR == 0) {
                    new[3] = 0.0;
                }
                let finite = new.iter().sum::<Real>().is_finite();
                if !(new[0] >= 0.0 && finite) {
                    failed.store(true, Ordering::Relaxed);
                }
                if new[0] <= dry {
                    new = [new[0], 0.0, 0.0, 0.0];
                }
                out[i] = new;
            }
        });
        self.held.next = reach;
        !failed.into_inner()
    }

    fn damp(&mut self, dt: Real) {
        let Some(manning) = &self.manning else { return };
        let (nx, g, held) = (self.grid.nx, self.grid.gravity, &self.held.next);
        self.team.chunks(&mut self.next, nx, |j, rows| {
            for i in held[j].clone() {
                let [h, qx, qy, _] = rows[i];
                let n = manning[j * nx + i];
                (rows[i][1], rows[i][2]) = friction::update(Cell { h, qx, qy }, dt, g, n);
            }
        });
    }

    fn project(&mut self, dt: Real, part: Option<&[Real]>) -> Result<(), String> {
        match &mut self.region {
            Some(region) => region.project(&self.grid, &mut self.next, dt, part, self.team),
            None => Ok(()),
        }
    }

    /// Try one Heun step. The pressure follows a trapezoidal rule: projecting each
    /// stage and averaging would push with the geometry of a later time.
    fn attempt(&mut self, dt: Real, end: Real) -> Result<bool, String> {
        if !self.combine(dt, false) {
            return Ok(false);
        }
        self.damp(dt);
        self.project(dt, None)?;
        if let Some(region) = &mut self.region {
            region.number(&self.grid, &mut self.next, &self.held.next, self.team);
            // Cells just reached start the whole step with their kinematic value.
            region.seed(&self.grid, &mut self.now);
        }
        // Signals that jump at the end of the step still have their value before it.
        self.balances(1, end.next_down())?;
        if !self.combine(dt, true) {
            return Ok(false);
        }
        let mut part = None;
        if let Some(region) = &mut self.region {
            region.number(&self.grid, &mut self.next, &self.held.next, self.team);
            part = Some(region.push_last(&self.grid, &self.now, &mut self.next, dt));
        }
        self.damp(dt);
        self.project(dt, part.as_deref())?;
        Ok(true)
    }

    /// Advance by one accepted step and return its end.
    fn advance(&mut self, time: Real, period_s: Option<u32>) -> Result<Real, String> {
        let balance = self.open.balance;
        if let Some(region) = &mut self.region {
            region.begin(&self.grid, &mut self.now, &self.held.now, self.team);
        }
        let limits = self.balances(0, time)?;
        let limit = cfl_limit(&self.grid, self.study.cfl, limits.speeds)?;
        let (limit, mut dt, mut end) = self.open.fit(
            self.study,
            time,
            limit,
            |limit| restart::window(time, self.study.stop, period_s, limits.next_knot, limit),
            |speeds| cfl_limit(&self.grid, self.study.cfl, speeds),
            None,
        )?;
        let outward = self.open.fluxes();
        let marks = self
            .region
            .as_ref()
            .map(|r| (r.flags.clone(), r.near.clone()));
        let noted = self.open.balance;
        for _ in 0..=RETRIES {
            if !end.is_finite() || end <= time {
                break;
            }
            if limit.is_none() {
                return Ok(end);
            }
            if self.attempt(dt, end)? {
                std::mem::swap(&mut self.now, &mut self.next);
                std::mem::swap(&mut self.held.now, &mut self.held.next);
                if let Some(region) = &mut self.region {
                    region.finish(
                        &self.grid,
                        &self.next,
                        &self.now,
                        &self.held.now,
                        dt,
                        self.team,
                    );
                }
                self.open.settle(balance, &outward, time, dt)?;
                self.publish();
                return Ok(end);
            }
            // The step drained a cell. Start again from the same state.
            self.open.balance = noted;
            if let (Some(region), Some((flags, near))) = (&mut self.region, &marks) {
                region.flags.clone_from(flags);
                region.near.clone_from(near);
                region.number(&self.grid, &mut self.now, &self.held.now, self.team);
            }
            (dt, end) = (0.5 * dt, time + 0.5 * dt);
        }
        Err(format!("time failed to advance with dt={dt}"))
    }

    fn publish(&mut self) {
        let (rows, nx) = (&self.now, self.grid.nx);
        let spans = merge(&self.held.fields, &self.held.now);
        let State { h, qx, qy } = &mut self.fields;
        for (k, field) in [h, qx, qy].into_iter().enumerate() {
            self.team.chunks(field, nx, |j, out| {
                for i in spans[j].clone() {
                    out[i] = rows[j * nx + i][k];
                }
            });
        }
        self.held.fields.clone_from(&self.held.now);
    }

    fn enriched(&self) -> Enriched<'_> {
        Enriched(self.region.as_ref().map(|r| (r, &self.now[..])))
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
    let team = Team(pool.is_some());
    // A single row or column has no width of its own.
    let cell = match (grid.nx, grid.ny) {
        (_, 1) => grid.dx,
        (1, _) => grid.dy,
        _ => grid.dx.min(grid.dy),
    };
    let thin = THIN_DEPTH * cell.min(1.0);
    let mut now: Vec<Row> = (0..grid.bed.len())
        .map(|i| [fields.h[i], fields.qx[i], fields.qy[i], 0.0])
        .collect();
    let past = saved.and_then(|s| s.enriched.as_ref());
    let choice = study.scheme.as_ref().and_then(|s| s.enrichment());
    let region = choice.map(|choice| {
        // Building the region is short: keep it on the caller's thread.
        Region::new(&grid, choice.threshold, thin, &mut now, past, Team(false))
    });
    let cells = grid.bed.len();
    let all = vec![0..grid.nx; grid.ny];
    let mut solver = Solver {
        study,
        manning,
        team,
        flow: Flow::new(&grid, thin),
        region,
        open,
        fields,
        next: now.clone(),
        now,
        rates: [vec![[0.0; 4]; cells], vec![[0.0; 4]; cells]],
        held: Held {
            now: all.clone(),
            next: all.clone(),
            rates: [all.clone(), all.clone()],
            fields: all,
        },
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

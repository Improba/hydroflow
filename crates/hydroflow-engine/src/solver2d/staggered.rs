//! Runs the explicit base engine for a study. The engine knows neither time signals nor
//! cell discharges, so they are handled here. See docs/science/models/staggered.md.

mod fine;
mod openings;

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy, MAX_STEPS, Signal, Stop};
use rayon::prelude::*;
use rayon::{ThreadPool, ThreadPoolBuilder};

use super::{BoundaryBalance, Enriched, Restart, restart, state::State};
use crate::{
    Real,
    base::{Base, Grid, Setup, Side, Sides, StepInfo},
};

pub use fine::FineState;
use openings::Structures;
pub use openings::{OpeningFlow, OpeningState};

struct Run<'a> {
    study: &'a HydraulicStudy,
    base: Base,
    /// Depths and discharges as the observer sees them.
    fields: State,
    balance: BoundaryBalance,
    structures: Option<Structures>,
}

pub(super) fn evolve(
    study: &HydraulicStudy,
    saved: Option<&Restart>,
    period_s: Option<u32>,
    pool: Option<&ThreadPool>,
    observer: impl FnMut(u64, Real, [&[Real]; 3], BoundaryBalance, Enriched<'_>) -> Result<bool, String>,
) -> Result<BoundaryBalance, String> {
    // Outside a pool the engine would take every core.
    let single;
    let pool = match pool {
        Some(pool) => pool,
        None => {
            single = ThreadPoolBuilder::new()
                .num_threads(1)
                .build()
                .map_err(|why| format!("cannot start the hydraulic worker: {why}"))?;
            &single
        }
    };
    if study.division.is_some() {
        let run = fine::Run::new(study, saved)?;
        return drive(run, study, saved, period_s, pool, observer);
    }
    let run = pool.install(|| Run::new(study, saved))?;
    drive(run, study, saved, period_s, pool, observer)
}

/// Receives the step, time, fields, side volumes and the state that only some schemes have.
trait Observer:
    FnMut(u64, Real, [&[Real]; 3], BoundaryBalance, Enriched<'_>) -> Result<bool, String>
{
}

impl<F> Observer for F where
    F: FnMut(u64, Real, [&[Real]; 3], BoundaryBalance, Enriched<'_>) -> Result<bool, String>
{
}

/// A run on a whole or on a divided grid.
trait Stepper: Send {
    /// Advance by one step with the side values of its start and return its end.
    fn advance(&mut self, time: Real, period_s: Option<u32>) -> Result<Real, String>;
    fn balance(&self) -> BoundaryBalance;
    fn show(&self, step: u64, time: Real, observer: &mut impl Observer) -> Result<bool, String>;
}

fn drive(
    mut run: impl Stepper,
    study: &HydraulicStudy,
    saved: Option<&Restart>,
    period_s: Option<u32>,
    pool: &ThreadPool,
    mut observer: impl Observer,
) -> Result<BoundaryBalance, String> {
    let (step, mut time) = saved.map_or((0, 0.0), |saved| (saved.step, saved.time));
    if !run.show(step, time, &mut observer)? {
        return Ok(run.balance());
    }
    for index in step + 1..=MAX_STEPS {
        time = pool
            .install(|| run.advance(time, period_s))
            .map_err(|why| format!("step {index} at t={time}: {why}"))?;
        let done = match study.stop {
            Stop::Steps(count) => index == count,
            Stop::Time(target) => time == target,
        };
        if !run.show(index, time, &mut observer)? || done {
            return Ok(run.balance());
        }
    }
    Err(format!(
        "stop time not reached after {MAX_STEPS} steps at t={time}"
    ))
}

impl<'a> Run<'a> {
    fn new(study: &'a HydraulicStudy, saved: Option<&Restart>) -> Result<Self, String> {
        let setup = Setup {
            grid: Grid {
                nx: study.nx,
                ny: study.ny,
                dx: study.dx,
            },
            bed: study.bed.clone(),
            manning: study
                .resolved_manning()
                .map_err(|error| error.to_string())?
                .unwrap_or_else(|| vec![0.0; study.bed.len()]),
            sides: sides_at(study, saved.map_or(0.0, |saved| saved.time))?,
        };
        let (fields, [u, v]) = match saved {
            Some(saved) => {
                let faces = saved.faces.clone();
                (saved.state(), faces.ok_or("restart without face speeds")?)
            }
            None => {
                let fields = State::initial(study);
                let speeds = face_speeds(study, &fields);
                (fields, speeds)
            }
        };
        let state = saved.and_then(|saved| saved.openings.as_ref());
        let (structures, openings) = Structures::new(study, state)?;
        let speeds = state.map(|state| state.speeds.clone());
        let h = fields.h.clone();
        let mut base = Base::with_openings(setup, h, Some(u), Some(v), openings, speeds)?;
        base.set_share(study.cfl)?;
        Ok(Self {
            study,
            base,
            fields,
            balance: saved.map_or_else(BoundaryBalance::default, |saved| saved.balance),
            structures,
        })
    }

    /// Add the volumes of a step, side by side, from its face discharges.
    fn settle(&mut self, time: Real, info: StepInfo) -> Result<(), String> {
        let (nx, ny) = (self.study.nx, self.study.ny);
        let (x, y) = self.base.fluxes();
        let area = self.study.dx * self.study.dx;
        let scale = info.dt * self.study.dx;
        let (mut entered, mut left) = (0.0, 0.0);
        let mut free = false;
        for (side, condition) in conditions(self.study).into_iter().enumerate() {
            let inward = if side % 2 == 0 { 1.0 } else { -1.0 };
            let count = if side < 2 { ny } else { nx };
            for k in 0..count {
                let (q, cell) = match side {
                    0 => (x[k * (nx + 1)], k * nx),
                    1 => (x[k * (nx + 1) + nx], k * nx + nx - 1),
                    2 => (y[k], k),
                    _ => (y[ny * nx + k], (ny - 1) * nx + k),
                };
                let q = inward * q;
                if q > 0.0 {
                    entered += q;
                } else {
                    left -= q;
                }
                let h = self.base.h()[cell];
                // Slower than the waves, the water should have felt what lies outside.
                let outlet = matches!(condition.at(k), Boundary::Outflow);
                free |= outlet && h > 0.0 && -q <= h * (self.study.gravity * h).sqrt();
            }
        }
        record(
            &mut self.balance,
            time,
            [scale * entered, scale * left],
            free,
        )?;
        debug_assert!(
            (scale * (entered - left) - area * info.inflow).abs()
                <= 1e-9 * (scale * (entered + left)),
            "face discharges and step report disagree"
        );
        Ok(())
    }

    /// Depths, and discharges as the mean of the two faces of each cell.
    fn publish(&mut self) {
        let (nx, dry_depth) = (self.study.nx, self.study.dry_depth);
        let (x, y) = self.base.fluxes();
        let State { h, qx, qy } = &mut self.fields;
        h.par_chunks_exact_mut(nx)
            .zip(self.base.h().par_chunks_exact(nx))
            .zip(qx.par_chunks_exact_mut(nx).zip(qy.par_chunks_exact_mut(nx)))
            .enumerate()
            .for_each(|(j, ((h, new), (qx, qy)))| {
                h.copy_from_slice(new);
                let x = &x[j * (nx + 1)..][..nx + 1];
                let (south, north) = (&y[j * nx..][..nx], &y[(j + 1) * nx..][..nx]);
                for i in 0..nx {
                    let wet = h[i] > dry_depth;
                    qx[i] = if wet { 0.5 * (x[i] + x[i + 1]) } else { 0.0 };
                    qy[i] = if wet {
                        0.5 * (south[i] + north[i])
                    } else {
                        0.0
                    };
                }
            });
    }
}

impl Stepper for Run<'_> {
    fn advance(&mut self, time: Real, period_s: Option<u32>) -> Result<Real, String> {
        let study = self.study;
        self.base.set_sides(&sides_at(study, time)?)?;
        let (most, end) = window(study, time, period_s, self.base.h());
        let info = self.base.step(most)?;
        let end = end_of(time, info.dt, most, end)?;
        self.settle(time, info)?;
        if let Some(structures) = &mut self.structures {
            structures.add(self.base.opening_flows(), study.dx, info.dt, end)?;
        }
        self.publish();
        Ok(end)
    }

    fn balance(&self) -> BoundaryBalance {
        self.balance
    }

    fn show(&self, step: u64, time: Real, observer: &mut impl Observer) -> Result<bool, String> {
        let openings = (self.structures.as_ref())
            .map(|structures| (self.base.opening_speeds(), structures.flows.as_slice()));
        let extra = Enriched::with_faces(self.base.u(), self.base.v(), openings);
        observer(step, time, self.fields.fields(), self.balance, extra)
    }
}

/// Longest step from `time`, and its end.
fn window(
    study: &HydraulicStudy,
    time: Real,
    period_s: Option<u32>,
    depths: &[Real],
) -> (Real, Real) {
    // The engine finds its own limit. Without water it has none, so a request
    // for a number of steps then moves by a second.
    let dry = depths.iter().all(|&h| h == 0.0);
    let limit = match study.stop {
        Stop::Steps(_) if !dry => Some(Real::MAX),
        _ => None,
    };
    restart::window(time, study.stop, period_s, next_knot(study, time), limit)
}

/// End of a step of `dt`, for a longest one of `most` that stops at `end`.
fn end_of(time: Real, dt: Real, most: Real, end: Real) -> Result<Real, String> {
    let end = if dt == most { end } else { time + dt };
    if !end.is_finite() || end <= time {
        return Err(format!("time failed to advance with dt={dt}"));
    }
    Ok(end)
}

/// Add the volumes that entered and left during a step. `free` tells that water left a free
/// side slower than its waves.
fn record(
    balance: &mut BoundaryBalance,
    time: Real,
    [entered, left]: [Real; 2],
    free: bool,
) -> Result<(), String> {
    balance.inflow_m3 += entered;
    balance.outflow_m3 += left;
    if free {
        balance.first_approximate_outflow_s.get_or_insert(time);
    }
    if !balance.inflow_m3.is_finite() || !balance.outflow_m3.is_finite() {
        return Err(format!(
            "nonfinite cumulative boundary volumes: {balance:?}"
        ));
    }
    Ok(())
}

/// West, east, south and north conditions.
fn conditions(study: &HydraulicStudy) -> [&Boundary; 4] {
    match &study.boundaries {
        Some(b) => [&b.west, &b.east, &b.south, &b.north],
        None => [&Boundary::Wall; 4],
    }
}

/// Condition of each face of the sides at this time.
fn sides_at(study: &HydraulicStudy, time: Real) -> Result<Sides, String> {
    let imposed = |condition: &Boundary| {
        Ok(match condition {
            Boundary::Wall => Side::Wall,
            Boundary::Outflow => Side::Free,
            Boundary::Level { stage_m, .. } => Side::Level {
                eta: stage_m.value_at(time),
                speed: 0.0,
            },
            Boundary::Discharge { inflow_m2_s, .. } => Side::Discharge {
                q: inflow_m2_s.value_at(time),
                speed: None,
            },
            // Validation refuses the others.
            other => return Err(format!("the staggered scheme does not support {other:?}")),
        })
    };
    let mut sides = Sides::default();
    for (d, (side, condition)) in sides.iter_mut().zip(conditions(study)).enumerate() {
        let count = if d < 2 { study.ny } else { study.nx };
        let parts = (condition.parts().iter().map(imposed)).collect::<Result<Vec<_>, String>>()?;
        side.extend((0..count).map(|along| parts[condition.part_at(along)]));
    }
    Ok(sides)
}

/// First sample of any side signal strictly after `time`.
fn next_knot(study: &HydraulicStudy, time: Real) -> Option<Real> {
    let parts = conditions(study).into_iter().flat_map(Boundary::parts);
    let signals = parts.filter_map(|part| match part {
        Boundary::Level {
            stage_m: signal, ..
        }
        | Boundary::Discharge {
            inflow_m2_s: signal,
            ..
        } => Some(signal),
        _ => None,
    });
    signals
        .filter_map(|signal: &Signal| signal.next_knot(time))
        .reduce(Real::min)
}

/// Mean discharge over mean depth on each face. A side face takes its only cell. No water
/// crosses a bank: a dry cell above the water of its neighbour. The engine clears the
/// faces that cannot move.
fn face_speeds(study: &HydraulicStudy, fields: &State) -> [Vec<Real>; 2] {
    let (nx, ny) = (study.nx, study.ny);
    let speed = |q: &[Real], a: usize, b: usize| {
        let (ha, hb) = (fields.h[a], fields.h[b]);
        let bank = |dry: usize, wet: usize| {
            fields.h[dry] == 0.0 && study.bed[dry] >= study.bed[wet] + fields.h[wet]
        };
        if ha + hb == 0.0 || bank(a, b) || bank(b, a) {
            0.0
        } else {
            (q[a] + q[b]) / (ha + hb)
        }
    };
    let cell = |i: usize, j: usize| j.min(ny - 1) * nx + i.min(nx - 1);
    let u = (0..(nx + 1) * ny).map(|k| {
        let (i, j) = (k % (nx + 1), k / (nx + 1));
        speed(&fields.qx, cell(i.saturating_sub(1), j), cell(i, j))
    });
    let v = (0..nx * (ny + 1)).map(|k| {
        let (i, j) = (k % nx, k / nx);
        speed(&fields.qy, cell(i, j.saturating_sub(1)), cell(i, j))
    });
    [u.collect(), v.collect()]
}

#[cfg(test)]
mod tests;

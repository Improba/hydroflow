//! Runs the explicit base engine for a study. The engine knows neither time signals nor
//! cell discharges, so they are handled here. See docs/science/models/staggered.md.

mod fine;
mod openings;
mod rivers;

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy, MAX_STEPS, Signal, Stop};
use rayon::prelude::*;
use rayon::{ThreadPool, ThreadPoolBuilder};

use super::{BoundaryBalance, Enriched, Meeting, Restart, restart, state::State};
use crate::{
    Real,
    base::{Base, Grid, Setup, Side, Sides, StepInfo},
};

pub use fine::FineState;
use openings::Structures;
pub use openings::{OpeningFlow, OpeningState};
use rivers::Start;
pub use rivers::{RiverEntry, river_entries};

struct Run<'a> {
    study: &'a HydraulicStudy,
    base: Base,
    /// Depths and discharges as the observer sees them.
    fields: State,
    balance: BoundaryBalance,
    structures: Option<Structures>,
    /// Side and place of the faces where a river enters.
    rivers: Vec<[usize; 2]>,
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
            rivers: rivers::faces(study),
        })
    }

    /// Add the volumes of a step, side by side, from its face discharges.
    fn settle(&mut self, time: Real, info: StepInfo, start: Start) -> Result<(), String> {
        let (nx, ny) = (self.study.nx, self.study.ny);
        let (x, y) = self.base.fluxes();
        let area = self.study.dx * self.study.dx;
        let scale = info.dt * self.study.dx;
        let inflow = |[side, k]: [usize; 2]| beside([x, y], [nx, ny], side, k);
        let torrent = start.is_torrent(self.rivers.iter().map(|face| inflow(*face)));
        let mut exchange = Exchange::default();
        for side in 0..4 {
            for k in 0..if side < 2 { ny } else { nx } {
                exchange.add(side, k, beside([x, y], [nx, ny], side, k));
            }
        }
        let Exchange { entered, left, .. } = exchange;
        let seen = [start.slow, torrent];
        exchange.record(self.study, &mut self.balance, time, scale, seen)?;
        debug_assert!(
            (scale * (entered - left) - area * info.inflow).abs()
                <= 1e-9 * (scale * (entered + left)),
            "face discharges and step report disagree"
        );
        Ok(())
    }

    /// Whether water stands at a free face without leaving faster than its waves.
    fn slow_outlet(&self) -> bool {
        let count = [self.study.nx, self.study.ny];
        let speeds = [self.base.u(), self.base.v()];
        let sides = conditions(self.study).into_iter().enumerate();
        sides.into_iter().any(|(side, condition)| {
            (0..count[1 - side / 2]).any(|k| {
                let inward = beside(speeds, count, side, k);
                matches!(condition.at(k), Boundary::Outflow)
                    && is_slow(
                        self.study,
                        self.base.h()[cell_beside(count, side, k)],
                        inward,
                    )
            })
        })
    }

    /// What the sides see before a step.
    fn start(&self) -> Start {
        let count = [self.study.nx, self.study.ny];
        let depth = |[side, k]: &[usize; 2]| self.base.h()[cell_beside(count, *side, *k)];
        Start {
            slow: self.slow_outlet(),
            rivers: self.rivers.iter().map(depth).collect(),
        }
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
        let start = self.start();
        let info = self.base.step(most)?;
        let end = end_of(time, info.dt, most, end)?;
        self.settle(time, info, start)?;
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

/// Inward value of face `k` of a side, among values along `x` and `y`.
fn beside([x, y]: [&[Real]; 2], [nx, ny]: [usize; 2], side: usize, k: usize) -> Real {
    match side {
        0 => x[k * (nx + 1)],
        1 => -x[k * (nx + 1) + nx],
        2 => y[k],
        _ => -y[ny * nx + k],
    }
}

/// Cell beside face `k` of a side.
fn cell_beside([nx, ny]: [usize; 2], side: usize, k: usize) -> usize {
    match side {
        0 => k * nx,
        1 => k * nx + nx - 1,
        2 => k,
        _ => (ny - 1) * nx + k,
    }
}

/// Slower than its waves, water that leaves should have felt what lies outside. The depth and the
/// speed are those of one instant, the start of a step.
fn is_slow(study: &HydraulicStudy, h: Real, inward: Real) -> bool {
    h > 0.0 && -inward <= (study.gravity * h).sqrt()
}

/// What crossed the sides during a step.
#[derive(Default)]
struct Exchange {
    entered: Real,
    left: Real,
    /// Last face seen on each side: its place and what entered there.
    last: [(usize, Real); 4],
    /// First places on each side where water entered beside water that left, with what crossed.
    meetings: [Option<[(usize, Real); 2]>; 4],
}

impl Exchange {
    /// Count what enters by a face, negative when it leaves. The faces of a side come in order.
    /// `along` is their place among the starting cells.
    fn add(&mut self, side: usize, along: usize, inward: Real) {
        if inward > 0.0 {
            self.entered += inward;
        } else {
            self.left -= inward;
        }
        let (before, last) = std::mem::replace(&mut self.last[side], (along, inward));
        if self.meetings[side].is_none() {
            if inward > 0.0 && last < 0.0 {
                self.meetings[side] = Some([(along, inward), (before, -last)]);
            } else if inward < 0.0 && last > 0.0 {
                self.meetings[side] = Some([(before, last), (along, -inward)]);
            }
        }
    }

    /// Add the step to the balance. `scale` turns what was counted into volumes, and `slow` tells
    /// that water stood at a free side without leaving faster than its waves. `torrent` tells that
    /// it stood below the critical depth beside a river that enters.
    fn record(
        self,
        study: &HydraulicStudy,
        balance: &mut BoundaryBalance,
        time: Real,
        scale: Real,
        [slow, torrent]: [bool; 2],
    ) -> Result<(), String> {
        balance.inflow_m3 += scale * self.entered;
        balance.outflow_m3 += scale * self.left;
        if slow {
            balance.first_approximate_outflow_s.get_or_insert(time);
        }
        if torrent {
            balance.torrential_inflow_s.get_or_insert([time; 2])[1] = time;
        }
        for (side, condition) in conditions(study).into_iter().enumerate() {
            if let (Some(faces), known @ None) =
                (self.meetings[side], &mut balance.first_meetings[side])
            {
                let several = condition.parts().len() > 1;
                *known = Some(Meeting {
                    time_s: time,
                    parts: several.then(|| faces.map(|(k, _)| condition.part_at(k) as u32)),
                    volumes_m3: faces.map(|(_, flow)| scale * flow),
                });
            }
        }
        if !balance.inflow_m3.is_finite() || !balance.outflow_m3.is_finite() {
            return Err(format!(
                "nonfinite cumulative boundary volumes: {balance:?}"
            ));
        }
        Ok(())
    }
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
    // A river is a segment of a side, or a whole side.
    let imposed = |side: usize, part: usize, condition: &Boundary| {
        Ok(match condition {
            Boundary::Wall => Side::Wall,
            Boundary::Outflow => Side::Free,
            Boundary::Level { stage_m, .. } => Side::Level {
                eta: stage_m.value_at(time),
                speed: 0.0,
                rate: stage_m.rate_at(time),
            },
            Boundary::Discharge { inflow_m2_s, .. } => Side::Discharge {
                q: inflow_m2_s.value_at(time),
                speed: None,
                rate: inflow_m2_s.rate_at(time),
            },
            Boundary::NormalDepth { slope } => Side::Normal { slope: *slope },
            Boundary::RiverInflow {
                discharge_m3_s,
                slope,
            } => Side::River {
                river: u32::try_from(4 * part + side).map_err(|_| "too many segments")?,
                slope: *slope,
                discharge: discharge_m3_s.value_at(time),
                rate: discharge_m3_s.rate_at(time),
            },
            // Validation refuses the others.
            other => return Err(format!("the staggered scheme does not support {other:?}")),
        })
    };
    let mut sides = Sides::default();
    for (d, (side, condition)) in sides.iter_mut().zip(conditions(study)).enumerate() {
        let count = if d < 2 { study.ny } else { study.nx };
        let parts = (condition.parts().iter().enumerate())
            .map(|(part, condition)| imposed(d, part, condition))
            .collect::<Result<Vec<_>, String>>()?;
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
        }
        | Boundary::RiverInflow {
            discharge_m3_s: signal,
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

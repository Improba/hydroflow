//! Damped semismooth Newton method for one step. It either converges or reports failure.

use rayon::prelude::*;

use super::{
    EPS,
    flow::{State, Step},
    frame::{Active, Frame, G, ROWS, open_cells},
    jacobian::System,
    linear::Solver,
    rows::{Measure, Motion, Work},
};

/// Residual sought; required over the whole step; required of each row relative to its own terms.
const AIM: f64 = 2e-14;
const TOLERANCE: f64 = 2e-12;
const LOCAL: f64 = 1e-6;
/// Residual from which one may tell which cells open, with a margin of 100 times the residual.
const ROUGH: f64 = 1e-3;
/// Merit below which Newton is close to the solution, and linear reduction asked before that.
const NEAR: f64 = 1e-2;
const FAR_LINEAR: f64 = 1e-6;
/// Iterations allowed without halving the residual.
const PATIENCE: usize = 10;
const LIMIT: usize = 200;

#[derive(Default)]
pub(super) struct Newton {
    work: Option<Work>,
    active: Active,
    system: System,
    solver: Solver,
}

pub(super) struct Outcome {
    pub state: State,
    pub measure: Measure,
    pub converged: bool,
    pub newton: usize,
    pub linear: usize,
}

impl Measure {
    fn good(&self) -> bool {
        self.global <= TOLERANCE && self.local <= LOCAL
    }
}

impl Newton {
    /// Solve one step, opening the closed cells that end above the start threshold.
    /// `finish` reads the converged step.
    pub fn solve<R>(
        &mut self,
        frame: &Frame,
        old: &State,
        dt: f64,
        finish: impl FnOnce(&Step, &Work, &State) -> R,
    ) -> (Outcome, Option<R>) {
        let mut open = open_cells(&old.h);
        let mut x = old.clone();
        let (mut newton, mut linear) = (0, 0);
        let mut work = self.work.take().unwrap_or_else(|| Work::new(frame.len()));
        loop {
            work.clear(&self.active);
            self.active = Active::new(frame, &open, &old.u);
            let active = std::mem::take(&mut self.active);
            let step = Step {
                frame,
                active: &active,
                open: &open,
                old,
                dt,
                lam: dt / frame.dx,
            };
            let mut outcome = self.iterate(&step, &mut work, x);
            newton += outcome.newton;
            linear += outcome.linear;
            (outcome.newton, outcome.linear) = (newton, linear);
            let filled = if outcome.converged {
                step.filled(&outcome.state, 0.0).0
            } else {
                Vec::new()
            };
            if filled.is_empty() {
                let result = outcome
                    .converged
                    .then(|| finish(&step, &work, &outcome.state));
                self.active = active;
                self.work = Some(work);
                return (outcome, result);
            }
            self.active = active;
            // The open set only grows, so this ends.
            for p in filled {
                open[p] = true;
            }
            x = outcome.state;
        }
    }

    fn iterate(&mut self, step: &Step, work: &mut Work, mut x: State) -> Outcome {
        let deepest = step.deepest();
        step.allow_all(&mut x);
        let mut now = work.evaluate(step, &x);
        let (mut newton, mut linear) = (0, 0);
        let (mut best, mut when) = (f64::INFINITY, 0);
        let mut history = Vec::new();
        let (mut reopen, mut y) = (false, x.clone());
        let mut stuck = Vec::new();
        for iteration in 0..LIMIT {
            if now.local <= AIM {
                break;
            }
            if now.local <= ROUGH {
                // Cells will open and the step will be solved again: no need to refine this one.
                let (filled, clear) = step.filled(&x, 100.0 * now.local);
                if clear && !filled.is_empty() {
                    reopen = true;
                    break;
                }
            }
            if now.local < 0.5 * best {
                (best, when) = (now.local, iteration);
            }
            if iteration - when > PATIENCE {
                break;
            }
            self.system.build(step, work, &x, deepest);
            // Far from the solution the path decides whether the step is halved: it must not
            // depend on the cell numbering. Nearby, solve as well as the next iterate can use.
            let useful = if now.merit > NEAR {
                FAR_LINEAR
            } else {
                (0.1 * now.local).min(1e-2).max(0.1 * AIM / now.local)
            };
            let (change, count) = self.solver.solve(&self.system, step.active, useful);
            newton += 1;
            linear += count;
            let Some(change) = change else { break };
            history.push(now.merit);
            let recent = &history[history.len().saturating_sub(4)..];
            let reference = recent.iter().fold(0.0_f64, |top, m| top.max(*m));
            stuck.clear();
            stuck.extend((step.active.cells.iter()).map(|&p| {
                let faces = work.rows[p as usize].face;
                faces.map(|f| f.motion == Motion::Stuck)
            }));
            let mut size = 1.0;
            let mut accepted = None;
            for _ in 0..14 {
                step.move_to(&mut y, &x, &change, &stuck, size);
                let trial = work.evaluate(step, &y);
                if trial.merit <= (1.0 - 1e-3 * size) * reference || trial.merit < 1e-12 {
                    accepted = Some(trial);
                    break;
                }
                size *= 0.5;
            }
            // Rounding floor: keep the better of two good states.
            let floor = |trial: &Measure| now.good() && trial.merit > 0.3 * now.merit;
            match accepted {
                Some(trial) if !floor(&trial) => {
                    std::mem::swap(&mut x, &mut y);
                    now = trial;
                }
                _ => {
                    now = work.evaluate(step, &x);
                    break;
                }
            }
        }
        Outcome {
            state: x,
            converged: reopen || now.good(),
            measure: now,
            newton,
            linear,
        }
    }
}

impl Step<'_> {
    /// Closed cells above the start threshold, and whether every closed cell is away from it by
    /// more than a relative `margin`.
    fn filled(&self, x: &State, margin: f64) -> (Vec<usize>, bool) {
        let closed = || {
            let cells = self.active.cells.iter().map(|&p| p as usize);
            cells.filter(|&p| self.frame.inside(p) && !self.open[p])
        };
        (
            closed().filter(|&p| x.h[p] > EPS).collect(),
            closed().all(|p| (x.h[p] - EPS).abs() > margin * EPS),
        )
    }

    fn deepest(&self) -> f64 {
        let mut top = self.old.h.iter().fold(1e-300_f64, |top, h| top.max(*h));
        for side in &self.frame.sides {
            if let super::Side::Discharge { q, .. } = side {
                top = top.max(q * self.lam);
            }
        }
        top
    }

    /// Velocity restricted to the directions allowed by the open cells.
    fn allow(&self, u: f64, p: usize, d: usize) -> f64 {
        if !self.awake(p, d) {
            return 0.0;
        }
        let u = if self.open[p] { u } else { u.min(0.0) };
        let high = p + self.frame.stride(d);
        if self.open[high] { u } else { u.max(0.0) }
    }

    fn allow_all(&self, x: &mut State) {
        for &p in &self.active.cells {
            for d in 0..2 {
                x.u[p as usize][d] = self.allow(x.u[p as usize][d], p as usize, d);
            }
        }
    }

    /// Write `x + size * change` to the active blocks of `y`. The depth stays positive by shortening its own move. A velocity
    /// moves in the variable `theta u + dt theta k |u| u`: same order as Newton, but a filling
    /// face, or one ruled by friction, is not thrown to an absurd speed.
    fn move_to(
        &self,
        y: &mut State,
        x: &State,
        change: &[[f64; 3]],
        stuck: &[[bool; 2]],
        size: f64,
    ) {
        let (w, cells) = (self.frame.w, &self.active.cells);
        y.h.par_chunks_mut(w)
            .zip(self.active.rows.par_windows(2))
            .enumerate()
            .with_min_len(ROWS)
            .for_each(|(j, (out, range))| {
                for k in range[0]..range[1] {
                    let p = cells[k] as usize;
                    let (h, dh, dry) = (x.h[p], size * change[k][0], self.old.h[p] == 0.0);
                    let next = h + dh;
                    if self.frame.inside(p) {
                        out[p - j * w] = if next > if dry { 1e-9 * h } else { 0.0 } {
                            next
                        } else if dh >= 0.0 {
                            h
                        } else if dry {
                            0.0
                        } else {
                            0.1 * h
                        };
                    }
                }
            });
        let depth = &y.h;
        y.u.par_chunks_mut(w)
            .zip(self.active.rows.par_windows(2))
            .enumerate()
            .with_min_len(ROWS)
            .for_each(|(j, (out, range))| {
                for k in range[0]..range[1] {
                    let p = cells[k] as usize;
                    for d in 0..2 {
                        if self.awake(p, d) {
                            let u = self.moved_speed(x, depth, p, d, size * change[k][1 + d]);
                            let rest = stuck[k][d]
                                && (x.u[p][d] + size * change[k][1 + d]).abs()
                                    <= 1e-9 * x.u[p][d].abs();
                            out[p - j * w][d] = if rest { 0.0 } else { self.allow(u, p, d) };
                        }
                    }
                }
            });
    }

    fn moved_speed(&self, x: &State, depth: &[f64], p: usize, d: usize, du: f64) -> f64 {
        let s = self.frame.stride(d);
        let (u, before) = (x.u[p][d], 0.5 * (x.h[p] + x.h[p + s]));
        let mut after = (0.5 * (depth[p] + depth[p + s])).max(before);
        if after == 0.0 {
            after = 1.0;
        }
        let before = if before > 0.0 { before } else { after };
        let rough = self.dt * self.frame.rough[p][d];
        let (k0, k1) = if rough > 0.0 {
            (rough / before.cbrt(), rough / after.cbrt())
        } else {
            (0.0, 0.0)
        };
        let m = after * u + k1 * u.abs() * u + (before + 2.0 * k0 * u.abs()) * du;
        2.0 * m / (after + (after * after + 4.0 * k1 * m.abs()).sqrt())
    }
}

/// Mechanical energy per unit of cell area, as in the reference equations.
pub(super) fn energy(frame: &Frame, x: &State) -> f64 {
    let mut total = 0.0;
    for p in 0..frame.len() {
        if frame.inside(p) {
            total += G * x.h[p] * (0.5 * x.h[p] + frame.bed[p]);
        }
        for d in 0..2 {
            if frame.kind[p][d].moves() {
                let theta = 0.5 * (x.h[p] + x.h[p + frame.stride(d)]);
                total += 0.5 * theta * x.u[p][d] * x.u[p][d];
            }
        }
    }
    total
}

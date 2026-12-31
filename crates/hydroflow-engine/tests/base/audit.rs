//! Checks of one accepted step, in the norm of the 1D tests (epreuves.py).

use hydroflow_engine::base::StepInfo;

use crate::case::{Case, Edge, State};
use crate::physics::{self, Axis, EPS, G, Transport};

pub struct Step<'a> {
    pub case: &'a Case,
    pub before: &'a State,
    pub after: &'a State,
    pub flux: [&'a [f64]; 2],
    pub dt: f64,
    pub info: &'a StepInfo,
    pub claimed_energy: [f64; 2],
}

#[derive(Default)]
struct Faults(Vec<(&'static str, f64, f64)>);

impl Faults {
    /// Record a violation of value <= limit; a NaN is always a violation.
    fn bound(&mut self, name: &'static str, value: f64, limit: f64) {
        if value <= limit {
            return;
        }
        match self.0.iter_mut().find(|f| f.0 == name) {
            Some(f) if f.1 >= value => {}
            Some(f) => f.1 = value,
            None => self.0.push((name, value, limit)),
        }
    }

    fn text(self) -> Vec<String> {
        self.0
            .into_iter()
            .map(|(name, v, lim)| format!("{name} = {v:e} (limit {lim:e})"))
            .collect()
    }
}

pub fn audit(step: &Step) -> Vec<String> {
    let mut faults = Faults::default();
    let Step {
        case,
        before,
        after,
        ..
    } = *step;
    let [fx, fy] = step.flux;
    let sizes = [
        after.h.len() == case.nx * case.ny,
        after.u.len() == (case.nx + 1) * case.ny && fx.len() == after.u.len(),
        after.v.len() == case.nx * (case.ny + 1) && fy.len() == after.v.len(),
    ];
    if sizes.contains(&false) {
        return vec!["wrong field sizes".into()];
    }
    let finite = [&after.h[..], &after.u, &after.v, fx, fy]
        .iter()
        .all(|f| f.iter().all(|x| x.is_finite()));
    if !finite {
        return vec!["non finite h, u, v or flux".into()];
    }
    let info = step.info;
    faults.bound("|info.dt - dt|", (info.dt - step.dt).abs(), 0.0);
    faults.bound("claimed residual", info.residual, 1e-11);
    faults.bound(
        "negative depth",
        -after.h.iter().fold(0.0, |m: f64, &h| m.min(h)),
        0.0,
    );
    mass(step, &mut faults);
    let w = boundary(step, &mut faults);
    momentum(step, &mut faults);
    let (low, high) = losses(step);

    let (e0, m0) = physics::energy(case, before);
    let (e1, m1) = physics::energy(case, after);
    let work = w.unwrap_or(info.boundary_work);
    let scale = m0.max(m1).max(info.loss.abs()).max(work.abs()).max(1e-12);
    for (claimed, mine) in step.claimed_energy.iter().zip([e0, e1]) {
        faults.bound("energy() error", (claimed - mine).abs() / scale, 1e-10);
    }
    faults.bound(
        "E - En + loss - work",
        (e1 - e0 + info.loss - work).abs() / scale,
        1e-9,
    );
    if let Some(w) = w {
        faults.bound(
            "boundary_work error",
            (w - info.boundary_work).abs() / scale,
            1e-9,
        );
    }
    faults.bound("negative loss", -info.loss / scale, 1e-9);
    faults.bound("loss below recomputed", (low - info.loss) / scale, 1e-9);
    if case.closed() {
        faults.bound("loss above recomputed", (info.loss - high) / scale, 1e-9);
        faults.bound("energy rise", (e1 - e0) / scale, 1e-12);
    }
    faults.text()
}

/// (A) on every cell and on the whole domain, and water leaving closed cells.
fn mass(step: &Step, faults: &mut Faults) {
    let Step {
        case,
        before,
        after,
        ..
    } = *step;
    let [fx, fy] = step.flux;
    let lam = step.dt / case.dx;
    let mut outflow = 0.0;
    for j in 0..case.ny {
        for i in 0..case.nx {
            let k = j * case.nx + i;
            let w = j * (case.nx + 1) + i;
            let leaving = [-fx[w], fx[w + 1], -fy[k], fy[k + case.nx]];
            let net: f64 = leaving.iter().sum();
            let gross: f64 = leaving.iter().map(|f| f.abs()).sum();
            let (h0, h1) = (before.h[k], after.h[k]);
            let rest = (h1 - h0 + lam * net).abs();
            faults.bound(
                "(A) cell residual",
                rest / h1.max(h0).max(lam * gross).max(1.0),
                1e-11,
            );
            let own = h0 + h1 + lam * gross + 1e-9;
            faults.bound("(A) relative to own terms", rest / own, 1e-6);
            // A cell below EPS at both ends which receives nothing gives nothing.
            if h0 < EPS && h1 <= EPS && leaving.iter().all(|&f| f >= 0.0) {
                faults.bound("water leaving a closed cell", lam * net, 1e-15);
            }
            let ends = [i == 0, i + 1 == case.nx, j == 0, j + 1 == case.ny];
            for (on, f) in ends.iter().zip(leaving) {
                if *on {
                    outflow += f;
                }
            }
        }
    }
    let total0: f64 = before.h.iter().sum();
    let total1: f64 = after.h.iter().sum();
    let scale = total0.max(total1).max(1.0);
    faults.bound(
        "global mass",
        (total1 - total0 + lam * outflow).abs() / scale,
        1e-11,
    );
    // Units of StepInfo::inflow are not fixed: depth sum or cubic metres.
    let depth = -lam * outflow;
    let gap = [depth, depth * case.dx * case.dx]
        .iter()
        .map(|v| (step.info.inflow - v).abs() / v.abs().max(scale))
        .fold(f64::INFINITY, f64::min);
    faults.bound("inflow error", gap, 1e-9);
}

/// Boundary flux laws and boundary work; None when a discharge has no speed.
fn boundary(step: &Step, faults: &mut Faults) -> Option<f64> {
    let Step { case, after, .. } = *step;
    let lam = step.dt / case.dx;
    let (mut work, mut known) = (0.0, true);
    for (a, axis) in Axis::both(case).iter().enumerate() {
        for j in 0..axis.nt {
            for (end, i, sign) in [(0, 0, -1.0), (1, axis.nn, 1.0)] {
                let n = axis.face(i, j);
                let k = axis.cell(if end == 0 { 0 } else { axis.nn - 1 }, j);
                let out = sign * step.flux[a][n];
                let u = axis.normal(after)[n];
                let mut phi = G * (after.h[k] + case.bed[k]);
                let carried = match axis.ends(case)[end] {
                    Edge::Wall => {
                        faults.bound("wall flux", out.abs(), 0.0);
                        faults.bound("wall velocity", u.abs(), 1e-12);
                        continue;
                    }
                    Edge::Discharge { q, speed } => {
                        faults.bound("discharge flux", (out + q).abs() / q.max(1.0), 1e-11);
                        speed
                    }
                    Edge::Level { speed, .. } => {
                        let f = physics::face(case, &after.h, axis, i, j);
                        let law = f.passage(u >= 0.0) * u;
                        faults.bound(
                            "level flux F - a u",
                            (sign * out - law).abs() / law.abs().max(1.0),
                            1e-11,
                        );
                        let ghost = if end == 0 { f.h_lo } else { f.h_hi };
                        phi = G * (ghost + case.bed[k]);
                        Some(if out > 0.0 { u } else { speed })
                    }
                    Edge::Free => {
                        let law = after.h[k] * (sign * u).max(0.0);
                        faults.bound("free outflow law", (out - law).abs() / law.max(1.0), 1e-11);
                        Some(u)
                    }
                };
                match carried {
                    Some(v) => work -= lam * out * (phi + v * v / 2.0),
                    None => known = false,
                }
            }
        }
    }
    known.then_some(work)
}

fn transports(step: &Step, axis: &Axis, a: usize) -> Vec<Option<Transport>> {
    let mut all = Vec::with_capacity(axis.nn * axis.nt);
    for j in 0..axis.nt {
        for i in 0..axis.nn {
            all.push(physics::transport(
                step.case,
                step.after,
                step.flux[a],
                axis,
                i,
                j,
            ));
        }
    }
    all
}

/// F = a u and (B) on faces whose stencil touches walls only, as in the 1D norm.
fn momentum(step: &Step, faults: &mut Faults) {
    let Step {
        case,
        before,
        after,
        ..
    } = *step;
    let lam = step.dt / case.dx;
    let axes = Axis::both(case);
    for (a, axis) in axes.iter().enumerate() {
        let cell_t = transports(step, axis, a);
        let [lo, hi] = axis.ends(case);
        let [side_lo, side_hi] = axes[1 - a].ends(case);
        let first = if lo.is_wall() { 1 } else { 2 };
        let last = if hi.is_wall() {
            axis.nn
        } else {
            axis.nn.saturating_sub(1)
        };
        let u = axis.normal(after);
        for j in 0..axis.nt {
            for i in 1..axis.nn {
                let n = axis.face(i, j);
                let f = physics::face(case, &after.h, axis, i, j);
                let flux = step.flux[a][n];
                let law = f.passage(u[n] >= 0.0) * u[n];
                faults.bound("F - a u", (flux - law).abs() / flux.abs().max(1.0), 1e-11);
                if i < first || i >= last {
                    continue;
                }
                if (j == 0 && !side_lo.is_wall()) || (j + 1 == axis.nt && !side_hi.is_wall()) {
                    continue;
                }
                let old = physics::face(case, &before.h, axis, i, j);
                let k = physics::friction(case, axis, i, j, f.theta);
                let norm = physics::speed(after, &axes, a, i, j);
                let mut rest = f.theta * u[n] - old.theta * axis.normal(before)[n]
                    + step.dt * f.theta * k * norm * u[n];
                let mut largest = 0.0_f64;
                for (row, sign) in [(j, -1.0), (j + 1, 1.0)] {
                    if row == 0 || row == axis.nt {
                        continue;
                    }
                    let gt = physics::cross(step.flux[1 - a], &axes, a, i, row);
                    let t = gt.max(0.0) * u[axis.face(i, row - 1)]
                        - (-gt).max(0.0) * u[axis.face(i, row)];
                    rest += sign * lam * t;
                    largest = largest.max(t.abs());
                }
                let (Some(tl), Some(tr)) = (cell_t[j * axis.nn + i - 1], cell_t[j * axis.nn + i])
                else {
                    continue;
                };
                let (mut low, mut high) = (
                    rest + lam * (tr.low - tl.high),
                    rest + lam * (tr.high - tl.low),
                );
                let stuck = u[n].abs() <= 1e-12;
                let pushed = f.passage(f.dphi < 0.0);
                let (c1, c2) = if stuck {
                    (pushed, f.theta)
                } else {
                    let c = if u[n] * f.dphi > 0.0 {
                        f.theta
                    } else {
                        f.passage(u[n] >= 0.0)
                    };
                    (c, c)
                };
                low += lam * (c1 * f.dphi).min(c2 * f.dphi);
                high += lam * (c1 * f.dphi).max(c2 * f.dphi);
                let shut = |c: usize| before.h[c] < EPS && after.h[c] <= EPS;
                let (shut_lo, shut_hi) = (shut(axis.cell(i - 1, j)), shut(axis.cell(i, j)));
                let above = if stuck && shut_hi { 0.0 } else { low };
                let below = if stuck && shut_lo { 0.0 } else { -high };
                let gap = above.max(below).max(0.0);
                for t in [tl.low, tl.high, tr.low, tr.high] {
                    largest = largest.max(t.abs());
                }
                let term = (lam * f.theta * G * (f.h_lo + f.h_hi + f.db.abs())).max(lam * largest);
                faults.bound("(B) residual", gap / term.max(1.0), 1e-11);
            }
        }
    }
}

/// Bounds on the numerical and physical losses D of SOCLE.md and SOCLE-2D.md.
/// Terms that the texts leave open on open sides only enter the upper bound.
fn losses(step: &Step) -> (f64, f64) {
    let Step {
        case,
        before,
        after,
        ..
    } = *step;
    let lam = step.dt / case.dx;
    let axes = Axis::both(case);
    let mut base: f64 = before
        .h
        .iter()
        .zip(&after.h)
        .map(|(a, b)| G / 2.0 * (b - a) * (b - a))
        .sum();
    let (mut extra_low, mut extra_high) = (0.0, 0.0);
    for (a, axis) in axes.iter().enumerate() {
        let u = axis.normal(after);
        let [lo, hi] = axis.ends(case);
        for (index, t) in transports(step, axis, a).iter().enumerate() {
            let i = index % axis.nn;
            let open = (i == 0 && !lo.is_wall()) || (i + 1 == axis.nn && !hi.is_wall());
            if let (false, Some(t)) = (open, t) {
                extra_low += lam * t.loss_low;
                extra_high += lam * t.loss_high;
            }
        }
        for j in 0..axis.nt {
            for i in 0..=axis.nn {
                let f = physics::face(case, &after.h, axis, i, j);
                if !f.mom {
                    continue;
                }
                let n = axis.face(i, j);
                let old = physics::face(case, &before.h, axis, i, j);
                base += old.theta * (u[n] - axis.normal(before)[n]).powi(2) / 2.0;
                let k = physics::friction(case, axis, i, j, f.theta);
                base += step.dt * f.theta * k * physics::speed(after, &axes, a, i, j) * u[n] * u[n];
                if u[n] * f.dphi > 0.0 {
                    base += lam * (f.theta - f.passage(u[n] >= 0.0)) * u[n] * f.dphi;
                }
                if j + 1 < axis.nt {
                    let gt = physics::cross(step.flux[1 - a], &axes, a, i, j + 1);
                    base += lam * gt.abs() * (u[axis.face(i, j + 1)] - u[n]).powi(2) / 2.0;
                }
            }
        }
    }
    (base + extra_low, base + extra_high)
}

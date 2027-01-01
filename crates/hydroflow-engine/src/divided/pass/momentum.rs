//! Momentum that the exchanges move between faces, and friction on these.

use super::{Duals, Kernel, State, both, carried, pos};

impl Kernel {
    /// Momentum gained by each face from its exchanges, and water that it lets out.
    pub(super) fn exchange(&mut self, x: &State, q: &mut Duals) {
        let (out, change) = (&mut self.left, &mut q.change);
        out.fill(0.0);
        change.fill(0.0);
        for run in &self.runs.1 {
            let flows = &mut self.flows[run.first..run.first + run.count];
            flows.fill(-0.0);
            for (face, weight) in &self.mesh.exchanges.terms[run.terms.clone()] {
                let face = *face as usize;
                for (flow, flux) in flows.iter_mut().zip(&q.flux[face..face + run.count]) {
                    *flow += weight * flux;
                }
            }
            let [from, to] = both(&x.u, run.faces, run.count);
            let [before, after] = both(&x.u, run.behind, run.count);
            let moved = &mut self.work[0][..run.count];
            for n in 0..run.count {
                let speed = carried(flows[n], [from[n], to[n]], [before[n], after[n]]);
                moved[n] = flows[n] * speed;
            }
            // A face met twice in the run is first the second of a pair: add in this order.
            for (face, sign) in [(run.faces[1], 1.0), (run.faces[0], -1.0)] {
                let out = &mut out[face..face + run.count];
                let change = &mut change[face..face + run.count];
                for n in 0..run.count {
                    out[n] += pos(-sign * flows[n]);
                    change[n] += sign * moved[n];
                }
            }
        }
        // Water entering at an imposed discharge has its own speed. The loop above counted it as zero.
        for to in &self.opposites {
            let entry = &self.entries[to.entry];
            let flow = self.flows[to.pair];
            let inner = if to.face > entry.face { flow } else { -flow };
            if inner > 0.0 {
                let share = if inner > to.brought {
                    to.brought / inner
                } else {
                    1.0
                };
                let speed = entry.water.speed_into(x.h[entry.cell]) * share.sqrt();
                change[to.face] += inner * entry.sign * speed;
            }
        }
        for weight in &self.weights {
            change[weight.face] += weight.factor * x.h[weight.cell];
        }
    }

    /// Friction term added to the depth of each face at the end of a pass of length `dt`.
    pub(super) fn drag(&mut self, x: &State, q: &Duals, dt: f64, out: &mut [f64]) {
        for run in &self.runs.0 {
            let own = run.first..run.first + run.count;
            let [momentum, weight] = self.work.each_mut().map(|sum| &mut sum[..run.count]);
            momentum.fill(0.0);
            weight.fill(0.0);
            for (face, length) in &self.mesh.exchanges.across[run.across.clone()] {
                let faces = *face as usize..*face as usize + run.count;
                let (moved, mass) = (&q.momentum[faces.clone()], &q.mass[faces]);
                for n in 0..run.count {
                    momentum[n] += length * moved[n];
                    weight[n] += length * mass[n];
                }
            }
            let [left, right] = both(&self.ended, run.cells, run.count);
            let (rough, own, out) = (&self.rough[own.clone()], &x.u[own.clone()], &mut out[own]);
            for n in 0..run.count {
                let end = run.shares[0] * left[n] + run.shares[1] * right[n];
                if end > 0.0 {
                    let across = if weight[n] > 0.0 {
                        momentum[n] / weight[n]
                    } else {
                        0.0
                    };
                    let speed = (own[n] * own[n] + across * across).sqrt();
                    out[n] = dt * (rough[n] * speed / libm::cbrt(end));
                }
            }
        }
    }
}

//! Pressure projection on the enriched corners.
use crate::DRY;
use crate::solve::{Cell, cg};
use crate::water::{Sim, State};

/// Share of the step pushed by the new pressure. One half is second order but lets the pressure
/// ring when the enriched region moves. This value damps the ringing by 0.8 per step.
pub(crate) const NEW: f64 = 0.55;

impl Sim {
    /// Mean depth of the cells around a corner.
    pub(crate) fn corner_depth(&self, h: &[f64], k: usize) -> f64 {
        let (nx, ny) = (self.nx, self.ny);
        let (i, j) = (k % (nx + 1), k / (nx + 1));
        let (mut s, mut n) = (0.0, 0.0);
        for jj in j.saturating_sub(1)..=j.min(ny - 1) {
            for ii in i.saturating_sub(1)..=i.min(nx - 1) {
                s += h[jj * nx + ii];
                n += 1.0;
            }
        }
        s / n
    }
    /// Add the share of the previous pressure force, on the geometry it acted on. Returns the
    /// share of the step left to the new force, by corner unknown: NEW, or 1 without a past.
    pub(crate) fn push_old(&mut self, h0: &[f64], h: &[f64], m: &mut State, dt: f64) -> Vec<f64> {
        let mut part = vec![1.0; self.nodes];
        for (k, &n) in self.node.iter().enumerate() {
            if n != usize::MAX && self.q_last[k].is_some() && self.fade[n] == 1.0 {
                part[n] = NEW;
            }
        }
        if self.opt.double {
            self.push_old2(h0, h, m, dt, &part);
        }
        let (r, gain) = (0.25 / self.dx, 1.0 + self.opt.inertia);
        for &c in &self.list {
            if self.opt.double || h[c] <= DRY || h0[c] <= DRY {
                continue;
            }
            let nb = self.nb(c);
            let bx = 0.25 * (self.b[nb[1]] - self.b[nb[0]]) * 0.5 / self.dx;
            let by = 0.25 * (self.b[nb[3]] - self.b[nb[2]]) * 0.5 / self.dx;
            for (i, k) in self.corners(c).into_iter().enumerate() {
                let n = self.node[k];
                if n == usize::MAX || part[n] == 1.0 {
                    continue;
                }
                let v = (1.0 - NEW) * dt * self.q_last[k].map_or(0.0, |q| q[0]);
                let hc = self.corner_depth(h0, k) * r;
                m[0][c] -= (if i % 2 == 1 { hc } else { -hc } + bx) * v;
                if self.ny > 1 {
                    m[1][c] -= (if i > 1 { hc } else { -hc } + by) * v;
                }
                m[2][c] += 0.25 * v / gain;
            }
        }
        // First guess for the solver.
        let per = self.per();
        for (i, q) in self.q.iter_mut().enumerate().take(per * self.nodes) {
            *q *= part[i / per];
        }
        part
    }
    /// Remember the new pressure itself rather than its share of the step.
    pub(crate) fn keep_force(&mut self, part: &[f64]) {
        let per = self.per();
        for (i, q) in self.q.iter_mut().enumerate().take(per * self.nodes) {
            *q /= part[i / per];
        }
        for (k, &n) in self.node.iter().enumerate() {
            self.q_last[k] =
                (n != usize::MAX).then(|| [self.q[per * n], self.q[per * n + per - 1]]);
        }
    }
    /// Enforce the vertical balance on enriched cells. Returns solver iterations.
    pub(crate) fn project(&mut self, h: &[f64], m: &mut State, dt: f64) -> usize {
        let mut free = self.on.clone();
        if self.opt.robust {
            // Cells without any active corner have no equation for w.
            free.fill(false);
            for &c in &self.list {
                free[c] = true;
            }
        }
        for c in 0..h.len() {
            if self.broken[c] {
                m[2][c] = 0.0;
            } else if self.near[c] && !free[c] {
                m[2][c] = h[c] * self.kinematic(c, h, m);
            }
            if self.opt.double && (self.broken[c] || !free[c]) {
                // One velocity here. The bottom layer rises less than the mean.
                (m[3][c], m[4][c]) = (0.0, 0.0);
                m[5][c] = if self.near[c] && !self.broken[c] {
                    0.25 * h[c] * h[c] * self.divergence(c, h, m)
                } else {
                    0.0
                };
            }
        }
        if self.nodes == 0 {
            return 0;
        }
        if self.opt.double {
            return self.solve2(h, m, dt);
        }
        let (ny, r, gain) = (self.ny, 0.25 / self.dx, 1.0 + self.opt.inertia);
        let dummy = self.nodes;
        let mut diag = vec![0.0; dummy + 1];
        let mut rhs = vec![0.0; dummy + 1];
        let cells: Vec<Cell> = self
            .list
            .iter()
            .map(|&c| {
                let (k, nb) = (self.corners(c), self.nb(c));
                let bx = 0.25 * (self.b[nb[1]] - self.b[nb[0]]) * 0.5 / self.dx;
                let by = 0.25 * (self.b[nb[3]] - self.b[nb[2]]) * 0.5 / self.dx;
                let mut e = Cell {
                    c,
                    n: [dummy; 4],
                    gx: [0.0; 4],
                    gy: [0.0; 4],
                    ih: 1.0 / h[c].max(DRY),
                    iw: 1.0 / h[c].max(DRY) / gain,
                    hg: 0.0,
                };
                if ny > 1 {
                    e.hg = 0.25 * (h[c] * r).powi(2) * e.ih;
                }
                for i in 0..4 {
                    if self.node[k[i]] != usize::MAX {
                        e.n[i] = self.node[k[i]];
                    }
                    let hc = self.corner_depth(h, k[i]) * r;
                    e.gx[i] = (if i % 2 == 1 { hc } else { -hc }) + bx;
                    e.gy[i] = if ny == 1 {
                        0.0
                    } else {
                        (if i > 1 { hc } else { -hc }) + by
                    };
                    diag[e.n[i]] +=
                        (e.gx[i].powi(2) + e.gy[i].powi(2)) * e.ih + 0.0625 * e.iw + e.hg;
                    rhs[e.n[i]] +=
                        (e.gx[i] * m[0][c] + e.gy[i] * m[1][c] - 0.25 * m[2][c]) * e.ih / dt;
                }
                e
            })
            .collect();
        // Fading adds a positive diagonal: q shrinks and the projection only loses energy.
        let mut extra = vec![0.0; dummy + 1];
        for n in 0..dummy {
            extra[n] = diag[n] * (1.0 / self.fade[n] - 1.0);
            diag[n] += extra[n];
        }
        for d in &mut diag {
            *d = if *d > 0.0 { 1.0 / *d } else { 0.0 };
        }
        diag[dummy] = 0.0;
        rhs[dummy] = 0.0;
        self.q.resize(dummy + 1, 0.0);
        self.q[dummy] = 0.0;
        let mut w = std::array::from_fn(|_| vec![0.0; dummy + 1]);
        let it = cg(&cells, &extra, &diag, &rhs, &mut self.q, &mut w);
        for e in &cells {
            for i in 0..4 {
                let v = dt * self.q[e.n[i]];
                m[0][e.c] -= e.gx[i] * v;
                m[1][e.c] -= e.gy[i] * v;
                m[2][e.c] += 0.25 * v / gain;
            }
        }
        it
    }
}

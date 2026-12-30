//! Pressure projection on the enriched corners.
use crate::DRY;
use crate::solve::{Cell, cg};
use crate::water::Sim;

impl Sim {
    /// Enforce the vertical balance on enriched cells. Returns solver iterations.
    pub(crate) fn project(&mut self, h: &[f64], m: &mut [Vec<f64>; 3], dt: f64) -> usize {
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
        }
        if self.nodes == 0 {
            return 0;
        }
        let (nx, ny, r) = (self.nx, self.ny, 0.25 / self.dx);
        let dummy = self.nodes;
        let corner = |k: usize| {
            let (i, j) = (k % (nx + 1), k / (nx + 1));
            let (mut s, mut n) = (0.0, 0.0);
            for jj in j.saturating_sub(1)..=j.min(ny - 1) {
                for ii in i.saturating_sub(1)..=i.min(nx - 1) {
                    s += h[jj * nx + ii];
                    n += 1.0;
                }
            }
            s / n
        };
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
                    hg: 0.0,
                };
                if ny > 1 {
                    e.hg = 0.25 * (h[c] * r).powi(2) * e.ih;
                }
                for i in 0..4 {
                    if self.node[k[i]] != usize::MAX {
                        e.n[i] = self.node[k[i]];
                    }
                    let hc = corner(k[i]) * r;
                    e.gx[i] = (if i % 2 == 1 { hc } else { -hc }) + bx;
                    e.gy[i] = if ny == 1 {
                        0.0
                    } else {
                        (if i > 1 { hc } else { -hc }) + by
                    };
                    diag[e.n[i]] += (e.gx[i].powi(2) + e.gy[i].powi(2) + 0.0625) * e.ih + e.hg;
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
                m[2][e.c] += 0.25 * v;
            }
        }
        it
    }
}

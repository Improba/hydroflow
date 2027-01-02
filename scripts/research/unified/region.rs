//! Where to enrich: the adaptive rule, breaking fronts, wet corners.
use crate::water::{Level, Sim};
use crate::{DRY, G, smooth};

/// Smit, Zijlema and Stelling (2013), hydrostatic front approximation: a cell turns hydrostatic
/// when d(eta)/dt > ONSET sqrt(g h), or > SPREAD sqrt(g h) beside a hydrostatic cell, and returns
/// when d(eta)/dt < 0. Vertical velocity is zero there. Values are theirs, not fitted here.
const ONSET: f64 = 0.6;
const SPREAD: f64 = 0.3;
/// Corners fade between these depths and carry no pressure below the first.
const FADE: (f64, f64) = (10.0 * DRY, 100.0 * DRY);

impl Sim {
    /// Select enriched cells. Adaptive: neglected bed pressure over g h exceeds tol.
    pub(crate) fn choose(&mut self) {
        let (nx, ny, robust) = (self.nx, self.ny, self.opt.robust);
        match self.level {
            Level::Hydrostatic => return,
            Level::Everywhere => self.on.fill(true),
            Level::Box(a, b) => {
                for c in 0..nx * ny {
                    let x = ((c % nx) as f64 + 0.5) * self.dx;
                    self.on[c] = x > a && x < b;
                }
            }
            Level::Adaptive(tol) => {
                let w: Vec<f64> = (0..nx * ny)
                    .map(|c| self.kinematic(c, &self.h, &self.m))
                    .collect();
                let hot: Vec<bool> = (0..nx * ny)
                    .map(|c| {
                        if self.h[c] <= if robust { FADE.0 } else { DRY } {
                            return false;
                        }
                        if self.clock == 0.0 {
                            // No rate is known yet: start enriched, the first choice trims it.
                            return robust;
                        }
                        let mut n = self.nb(c);
                        if robust {
                            n = n.map(|o| if self.h[o] > DRY { o } else { c });
                        }
                        let r = 0.5 / self.dx / self.h[c];
                        let adv = (self.m[0][c] * (w[n[1]] - w[n[0]])
                            + self.m[1][c] * (w[n[3]] - w[n[2]]))
                            * r;
                        ((w[c] - self.wold[c]) / self.clock + adv).abs() > tol * G
                    })
                    .collect();
                self.wold = w;
                self.clock = 0.0;
                // Grow by three depths so that waves stay inside until the next choice.
                let reach = (self.margin / self.dx).ceil() as usize;
                let mut row = vec![false; nx * ny];
                for j in 0..ny {
                    let mut last = None;
                    for i in 0..nx {
                        if hot[j * nx + i] {
                            last = Some(i);
                        }
                        row[j * nx + i] = last.is_some_and(|l| i - l <= reach);
                    }
                    last = None;
                    for i in (0..nx).rev() {
                        if hot[j * nx + i] {
                            last = Some(i);
                        }
                        row[j * nx + i] |= last.is_some_and(|l| l - i <= reach);
                    }
                }
                for i in 0..nx {
                    let mut last = None;
                    for j in 0..ny {
                        if row[j * nx + i] {
                            last = Some(j);
                        }
                        self.on[j * nx + i] = last.is_some_and(|l| j - l <= reach);
                    }
                    last = None;
                    for j in (0..ny).rev() {
                        if row[j * nx + i] {
                            last = Some(j);
                        }
                        self.on[j * nx + i] |= last.is_some_and(|l| l - j <= reach);
                    }
                }
            }
        }
        self.number();
    }
    /// Number the corners that carry q.
    fn number(&mut self) {
        let (nx, ny, per) = (self.nx, self.ny, self.per());
        // Keep warm-start values, then number corners whose cells are all enriched.
        for (k, &n) in self.node.iter().enumerate() {
            for l in 0..per {
                self.q_grid[per * k + l] = if n == usize::MAX {
                    0.0
                } else {
                    self.q[per * n + l]
                };
            }
        }
        self.nodes = 0;
        self.q.clear();
        self.fade.clear();
        for j in 0..=ny {
            for i in 0..=nx {
                let mut low = f64::MAX;
                let ok = (j.saturating_sub(1)..=j.min(ny - 1)).all(|jj| {
                    (i.saturating_sub(1)..=i.min(nx - 1)).all(|ii| {
                        let c = jj * nx + ii;
                        low = low.min(self.h[c]);
                        self.on[c] && !self.broken[c] && self.h[c] > FADE.0
                    })
                });
                let k = j * (nx + 1) + i;
                self.node[k] = if ok {
                    self.q
                        .extend_from_slice(&self.q_grid[per * k..per * k + per]);
                    self.fade.push(if self.opt.robust {
                        smooth(low, FADE.0, FADE.1).max(1e-6)
                    } else {
                        1.0
                    });
                    self.nodes += 1;
                    self.nodes - 1
                } else {
                    usize::MAX
                };
            }
        }
        self.list = (0..nx * ny)
            .filter(|&c| self.corners(c).iter().any(|&k| self.node[k] != usize::MAX))
            .collect();
        // Vertical momentum is transported only in enriched cells and next to them.
        let before = self.near.clone();
        self.near.fill(false);
        for &c in &self.list {
            self.near[c] = true;
        }
        for _ in 0..2 {
            let old = self.near.clone();
            for c in 0..nx * ny {
                if old[c] {
                    for n in self.nb(c) {
                        self.near[n] = true;
                    }
                }
            }
        }
        if self.opt.robust {
            // Vertical momentum was not tracked in these cells until now.
            for c in 0..nx * ny {
                if self.near[c] && !before[c] {
                    self.m[2][c] = self.h[c] * self.kinematic(c, &self.h, &self.m);
                    if self.opt.double {
                        self.m[5][c] =
                            0.25 * self.h[c].powi(2) * self.divergence(c, &self.h, &self.m);
                    }
                }
            }
        }
    }
    /// Renumber when water is thin or fronts are flagged anywhere.
    pub(crate) fn follow_shore(&mut self) {
        let thin = self.h.iter().any(|&h| h < FADE.1);
        if thin || self.opt.breaking {
            self.number();
        }
    }
    pub(crate) fn flag_fronts(&mut self, old: &[f64], dt: f64) {
        let was = self.broken.clone();
        for c in 0..old.len() {
            let rate = (self.h[c] - old[c]) / dt;
            let speed = (G * self.h[c]).sqrt();
            self.broken[c] = self.h[c] > DRY
                && if was[c] {
                    rate >= 0.0
                } else {
                    rate > ONSET * speed
                        || (rate > SPREAD * speed && self.nb(c).iter().any(|&o| was[o]))
                };
        }
    }
    pub(crate) fn corners(&self, c: usize) -> [usize; 4] {
        let k = c / self.nx * (self.nx + 1) + c % self.nx;
        [k, k + 1, k + self.nx + 1, k + self.nx + 2]
    }
}

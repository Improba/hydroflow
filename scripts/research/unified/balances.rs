//! Shallow-water fluxes and bed slope, with the exchange between two layers.
use crate::water::{Sim, State};
use crate::{DRY, G};

fn mm(a: f64, b: f64) -> f64 {
    // Monotonised central slope.
    if a * b <= 0.0 {
        0.0
    } else {
        a.signum() * (2.0 * a.abs()).min(2.0 * b.abs()).min(0.5 * (a + b).abs())
    }
}

impl Sim {
    /// Shallow-water fluxes with hydrostatic reconstruction. Adds dt L(state).
    pub(crate) fn balances(&self, h: &[f64], m: &State, dt: f64, dh: &mut [f64], dm: &mut State) {
        let (nx, ny) = (self.nx, self.ny);
        let r = dt / self.dx;
        let double = self.opt.double && !self.list.is_empty();
        // Water that must cross mid-depth to keep both layers equally thick.
        let mut rise = vec![0.0; if double { h.len() } else { 0 }];
        for axis in 0..2 {
            let (len, rows, st, rs) = if axis == 0 {
                (nx, ny, 1, nx)
            } else {
                (ny, nx, nx, 1)
            };
            if len == 1 {
                continue;
            }
            let (a, t) = (axis, 1 - axis);
            let parts = if double { 8 } else { 5 };
            // Primitive values: depth, level, normal, transverse, vertical velocity.
            let mut p = vec![[0.0f64; 8]; len + 2];
            let mut s = vec![[0.0f64; 8]; len + 2];
            for row in 0..rows {
                let id = |i: usize| row * rs + i * st;
                // Dry stretches at both ends exchange nothing.
                let Some(first) = (0..len).position(|i| h[id(i)] > 0.0) else {
                    continue;
                };
                let last = (0..len).rposition(|i| h[id(i)] > 0.0).unwrap();
                let (west, east) = (first.saturating_sub(3), (last + 4).min(len));
                for i in west..east {
                    let c = id(i);
                    let ih = if h[c] > self.dry { 1.0 / h[c] } else { 0.0 };
                    p[i + 1] = [
                        h[c],
                        h[c] + self.b[c],
                        m[a][c] * ih,
                        m[t][c] * ih,
                        m[2][c] * ih,
                        m[3 + a][c] * ih,
                        m[3 + t][c] * ih,
                        m[5][c] * ih,
                    ];
                }
                for (g, i) in [(0, 1), (len + 1, len)] {
                    p[g] = p[i];
                    p[g][2] = -p[i][2];
                    p[g][5] = -p[i][5];
                }
                for i in west + 1..=east {
                    if p[i][0] < 10.0 * DRY {
                        s[i] = [0.0; 8];
                        continue;
                    }
                    for k in 0..parts {
                        s[i][k] = mm(p[i][k] - p[i - 1][k], p[i + 1][k] - p[i][k]);
                    }
                    if p[i - 1][0].min(p[i + 1][0]).min(p[i][0]) < 10.0 * DRY {
                        s[i] = [0.0; 8];
                    }
                }
                for (g, i) in [(0, 1), (len + 1, len)] {
                    s[g] = s[i];
                    for k in [0, 1, 3, 4, 6, 7] {
                        s[g][k] = -s[i][k];
                    }
                }
                // Beyond the stretch, dry neighbours instead of leftovers of the last row.
                if west > 0 {
                    (p[west], s[west]) = (p[west + 1], [0.0; 8]);
                }
                if east < len {
                    (p[east + 1], s[east + 1]) = (p[east], [0.0; 8]);
                }
                for i in west..=east {
                    if p[i][0] <= 0.0 && p[i + 1][0] <= 0.0 {
                        continue;
                    }
                    let (mut l, mut q) = (p[i], p[i + 1]);
                    for k in 0..parts {
                        l[k] += 0.5 * s[i][k];
                        q[k] -= 0.5 * s[i + 1][k];
                    }
                    let bf = (l[1] - l[0]).max(q[1] - q[0]);
                    let (hl, hr) = ((l[1] - bf).max(0.0), (q[1] - bf).max(0.0));
                    let (cl, cr) = ((G * hl).sqrt(), (G * hr).sqrt());
                    let mut sl = (l[2] - cl).min(q[2] - cr).min(0.0);
                    let mut sr = (l[2] + cl).max(q[2] + cr).max(0.0);
                    if self.opt.robust && (hl <= self.dry) != (hr <= self.dry) {
                        // A front on dry ground runs at u + 2c (Toro 2001), not u + c.
                        if hr <= self.dry {
                            (sl, sr) = ((l[2] - cl).min(0.0), (l[2] + 2.0 * cl).max(0.0));
                        } else {
                            (sl, sr) = ((q[2] - 2.0 * cr).min(0.0), (q[2] + cr).max(0.0));
                        }
                    }
                    if sr - sl < 1e-12 {
                        continue;
                    }
                    let (ql, qr) = (hl * l[2], hr * q[2]);
                    let f0 = (sr * ql - sl * qr + sl * sr * (hr - hl)) / (sr - sl);
                    let f1 = (sr * (ql * l[2] + 0.5 * G * hl * hl)
                        - sl * (qr * q[2] + 0.5 * G * hr * hr)
                        + sl * sr * (qr - ql))
                        / (sr - sl);
                    let up = if f0 >= 0.0 { &l } else { &q };
                    // Momentum carried by the mean flow (normal, transverse, vertical).
                    let mut mean = [f1, f0 * up[3], f0 * up[4]];
                    let wet = |i: usize| i < len && self.near[id(i)];
                    if double && (wet(i) || (i > 0 && wet(i - 1))) {
                        // Each layer is carried by its own mass flux, upwind.
                        let fd = (sr * hl * l[5] - sl * hr * q[5]) / (sr - sl);
                        let (fb, ft) = (f0 + fd, f0 - fd);
                        let (ub, ut) = (
                            if fb >= 0.0 { &l } else { &q },
                            if ft >= 0.0 { &l } else { &q },
                        );
                        let mut apart = [0.0; 3];
                        for k in 0..3 {
                            let b = fb * (ub[2 + k] + ub[5 + k]);
                            let o = ft * (ut[2 + k] - ut[5 + k]);
                            mean[k] = 0.5 * (b + o) + if k == 0 { f1 - f0 * up[2] } else { 0.0 };
                            apart[k] = 0.5 * (b - o);
                        }
                        for (side, sign) in [(i.wrapping_sub(1), -r), (i, r)] {
                            if side < len && self.near[id(side)] {
                                let c = id(side);
                                rise[c] += sign * fd;
                                dm[3 + a][c] += sign * apart[0];
                                dm[3 + t][c] += sign * apart[1];
                                dm[5][c] += sign * apart[2];
                            }
                        }
                    }
                    if i > 0 {
                        let c = id(i - 1);
                        dh[c] -= r * f0;
                        dm[a][c] -= r * (mean[0] + 0.5 * G * (l[0] * l[0] - hl * hl));
                        dm[t][c] -= r * mean[1];
                        if self.near[c] {
                            dm[2][c] -= r * mean[2];
                        }
                    }
                    if i < len {
                        let c = id(i);
                        dh[c] += r * f0;
                        dm[a][c] += r * (mean[0] + 0.5 * G * (q[0] * q[0] - hr * hr));
                        dm[t][c] += r * mean[1];
                        if self.near[c] {
                            dm[2][c] += r * mean[2];
                        }
                    }
                }
                for i in west + 1..=east {
                    // Bed slope inside the cell, balanced with the face terms.
                    let (hw, he) = (p[i][0] - 0.5 * s[i][0], p[i][0] + 0.5 * s[i][0]);
                    dm[a][id(i - 1)] -= r * 0.5 * G * (hw + he) * (s[i][1] - s[i][0]);
                }
            }
        }
        for (c, rise) in rise.iter().enumerate() {
            if *rise != 0.0 && h[c] > self.dry {
                for k in 0..3 {
                    dm[3 + k][c] -= rise * m[k][c] / h[c];
                }
            }
        }
    }
}

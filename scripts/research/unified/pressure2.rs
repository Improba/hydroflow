//! Pressure projection with two equal layers per column, in one or two horizontal dimensions.
//!
//! The velocities are kept as the column mean and the bottom layer minus that mean, in
//! m[3..6]. Each corner carries the pressure at the bed, p0, and at mid-depth, p1. It is
//! linear in between and zero at the surface. With s0 the slope of the bed and s1 that of
//! mid-depth, the forces on the two layers are, times h/2,
//!     bottom: grad (h/2)(p0 + p1)/2 ... + s0 p0 - s1 p1,   p1 - p0
//!     top:    grad (h/2) p1/2 ...       + s1 p1,              - p1
//! and the constraint is the transpose, as in pressure.rs and layers.rs.
use crate::DRY;
use crate::pressure::NEW;
use crate::water::{Sim, State};

/// Forces on the bottom and top layers: x, y, z.
type Force = [[f64; 3]; 2];

struct Pair {
    c: usize,
    n: [usize; 4],
    /// Signed half depths of the corners over 4 dx.
    e: [f64; 4],
    /// Slopes of the bed and of mid-depth.
    s: [[f64; 2]; 2],
    weight: [f64; 3],
    hg: f64,
}

const X: [f64; 4] = [-1.0, 1.0, -1.0, 1.0];
const Y: [f64; 4] = [-1.0, -1.0, 1.0, 1.0];

impl Pair {
    fn new(sim: &Sim, h: &[f64], c: usize, geometry_only: bool) -> Self {
        let (k, nb, dummy) = (sim.corners(c), sim.nb(c), sim.nodes);
        let r = 0.25 / sim.dx;
        let d = |v: &[f64], a: usize| (v[nb[2 * a + 1]] - v[nb[2 * a]]) * 0.5 / sim.dx;
        let two = sim.ny > 1;
        let slope = |a: usize| {
            if a == 1 && !two {
                return [0.0; 2];
            }
            let b = d(&sim.b, a);
            [b, b + 0.5 * d(h, a)]
        };
        let (sx, sy) = (slope(0), slope(1));
        let w = 2.0 / h[c].max(DRY);
        let gain = 1.0 + sim.opt.inertia;
        Pair {
            c,
            n: k.map(|k| {
                if sim.node[k] == usize::MAX {
                    dummy
                } else {
                    sim.node[k]
                }
            }),
            e: k.map(|k| 0.5 * r * sim.corner_depth(h, k)),
            s: [[sx[0], sy[0]], [sx[1], sy[1]]],
            weight: [w, if two { w } else { 0.0 }, w / gain],
            hg: if two && !geometry_only {
                0.25 * (0.5 * h[c] * r).powi(2) * w
            } else {
                0.0
            },
        }
    }
    /// G p for the four corner pairs.
    fn force(&self, q: impl Fn(usize) -> [f64; 2]) -> Force {
        let (mut gx, mut gy, mut m) = ([0.0; 2], [0.0; 2], [0.0; 2]);
        for i in 0..4 {
            let p = q(i);
            for l in 0..2 {
                gx[l] += X[i] * self.e[i] * p[l];
                gy[l] += Y[i] * self.e[i] * p[l];
                m[l] += 0.25 * p[l];
            }
        }
        let side = |g: [f64; 2], a: usize| {
            let (low, mid) = (self.s[0][a] * m[0], self.s[1][a] * m[1]);
            (g[0] + g[1] + low - mid, g[1] + mid)
        };
        let ((x0, x1), (y0, y1)) = (side(gx, 0), side(gy, 1));
        [[x0, y0, m[1] - m[0]], [x1, y1, -m[1]]]
    }
    /// Transpose of `force` for corner i.
    fn gather(&self, f: &Force, i: usize) -> [f64; 2] {
        let (ex, ey, [b, t]) = (X[i] * self.e[i], Y[i] * self.e[i], f);
        let on = |s: &[f64; 2], v: &[f64; 3]| s[0] * v[0] + s[1] * v[1];
        [
            ex * b[0] + ey * b[1] + 0.25 * (on(&self.s[0], b) - b[2]),
            ex * (b[0] + t[0])
                + ey * (b[1] + t[1])
                + 0.25 * (on(&self.s[1], t) - on(&self.s[1], b) + b[2] - t[2]),
        ]
    }
    fn weigh(&self, mut f: Force) -> Force {
        for l in &mut f {
            for (v, w) in l.iter_mut().zip(&self.weight) {
                *v *= w;
            }
        }
        f
    }
    /// Subtract dt times the force, on h times velocity.
    fn push(&self, m: &mut State, f: &Force, dt: f64, gain: f64) {
        for (a, g) in [
            (0, 1.0),
            (1, if self.weight[1] > 0.0 { 1.0 } else { 0.0 }),
            (2, 1.0 / gain),
        ] {
            let (b, t) = (2.0 * dt * g * f[0][a], 2.0 * dt * g * f[1][a]);
            m[a][self.c] -= 0.5 * (b + t);
            m[a + 3][self.c] -= 0.5 * (b - t);
        }
    }
}

fn apply(cells: &[Pair], extra: &[[f64; 2]], q: &[[f64; 2]], out: &mut [[f64; 2]]) {
    for ((o, e), q) in out.iter_mut().zip(extra).zip(q) {
        *o = [e[0] * q[0], e[1] * q[1]];
    }
    for e in cells {
        let v = e.n.map(|n| q[n]);
        let f = e.weigh(e.force(|i| v[i]));
        for i in 0..4 {
            let g = e.gather(&f, i);
            for l in 0..2 {
                // The averaged gradient cannot see a checkerboard. Penalise it, O(dx^2).
                let odd = e.hg * (v[0][l] - v[1][l] - v[2][l] + v[3][l]) * X[i] * Y[i];
                out[e.n[i]][l] += g[l] + odd;
            }
        }
    }
}

fn dot(a: &[[f64; 2]], b: &[[f64; 2]]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(x, y)| x[0] * y[0] + x[1] * y[1])
        .sum()
}

impl Sim {
    pub(crate) fn push_old2(&self, h0: &[f64], h: &[f64], m: &mut State, dt: f64, part: &[f64]) {
        for &c in &self.list {
            if h[c] <= DRY || h0[c] <= DRY {
                continue;
            }
            let (e, k) = (Pair::new(self, h0, c, true), self.corners(c));
            let f = e.force(|i| {
                if e.n[i] == self.nodes || part[e.n[i]] == 1.0 {
                    [0.0; 2]
                } else {
                    self.q_last[k[i]].unwrap_or([0.0; 2])
                }
            });
            e.push(m, &f, (1.0 - NEW) * dt, 1.0 + self.opt.inertia);
        }
    }
    pub(crate) fn solve2(&mut self, h: &[f64], m: &mut State, dt: f64) -> usize {
        let dummy = self.nodes;
        let cells: Vec<Pair> = self
            .list
            .iter()
            .map(|&c| Pair::new(self, h, c, false))
            .collect();
        let zero = || vec![[0.0; 2]; dummy + 1];
        let (mut r, mut z, mut s, mut extra) = (zero(), zero(), zero(), zero());
        // Diagonal blocks: p0 p0, p0 p1, p1 p1.
        let mut block = vec![[0.0f64; 3]; dummy + 1];
        for e in &cells {
            let ih = 1.0 / h[e.c].max(DRY) / dt;
            let at = |a: usize, sign: f64| (m[a][e.c] + sign * m[a + 3][e.c]) * ih;
            let v = [1.0, -1.0].map(|sign| [at(0, sign), at(1, sign), at(2, sign)]);
            for i in 0..4 {
                let g = e.gather(&v, i);
                let o = &mut r[e.n[i]];
                (o[0], o[1]) = (o[0] + g[0], o[1] + g[1]);
                let one = |l: usize| {
                    let mut p = [0.0; 2];
                    p[l] = 1.0;
                    let f = e.weigh(e.force(|j| if j == i { p } else { [0.0; 2] }));
                    e.gather(&f, i)
                };
                let (a, b) = (one(0), one(1));
                let d = &mut block[e.n[i]];
                (d[0], d[1], d[2]) = (d[0] + a[0] + e.hg, d[1] + a[1], d[2] + b[1] + e.hg);
            }
        }
        for n in 0..dummy {
            // Fading adds a positive diagonal: the projection only loses energy.
            let f = 1.0 / self.fade[n] - 1.0;
            extra[n] = [block[n][0] * f, block[n][2] * f];
            block[n][0] += extra[n][0];
            block[n][2] += extra[n][1];
        }
        let solve = |r: &[[f64; 2]], z: &mut [[f64; 2]]| {
            for n in 0..dummy {
                let [a, b, d] = block[n];
                let det = 1.0 / (a * d - b * b);
                z[n] = [
                    (d * r[n][0] - b * r[n][1]) * det,
                    (a * r[n][1] - b * r[n][0]) * det,
                ];
            }
        };
        r[dummy] = [0.0; 2];
        let mut q: Vec<[f64; 2]> = self.q.chunks(2).take(dummy).map(|v| [v[0], v[1]]).collect();
        q.push([0.0; 2]);
        solve(&r, &mut z);
        let goal = dot(&r, &z) * 1e-12 + 1e-20 * dummy as f64;
        apply(&cells, &extra, &q, &mut s);
        for (r, s) in r.iter_mut().zip(&s).take(dummy) {
            *r = [r[0] - s[0], r[1] - s[1]];
        }
        solve(&r, &mut z);
        let mut p = z.clone();
        let (mut rz, mut count) = (dot(&r, &z), 0);
        while rz > goal {
            assert!(count < 4000, "pressure solve did not converge");
            count += 1;
            apply(&cells, &extra, &p, &mut s);
            s[dummy] = [0.0; 2];
            let al = rz / dot(&p, &s);
            for n in 0..dummy {
                for l in 0..2 {
                    q[n][l] += al * p[n][l];
                    r[n][l] -= al * s[n][l];
                }
            }
            solve(&r, &mut z);
            let nz = dot(&r, &z);
            let be = nz / rz;
            rz = nz;
            for n in 0..dummy {
                p[n] = [z[n][0] + be * p[n][0], z[n][1] + be * p[n][1]];
            }
        }
        for e in &cells {
            let f = e.force(|i| q[e.n[i]]);
            e.push(m, &f, dt, 1.0 + self.opt.inertia);
        }
        q.pop();
        self.q = q.into_iter().flatten().collect();
        count
    }
}

//! Pressure and velocity layers, chosen per column, in one horizontal dimension.
//!
//! Level 0: one velocity, hydrostatic. Level 1: one velocity and a pressure
//! linear over the depth. Level L >= 2: L equal sigma layers, pressure linear in
//! each layer and zero at the surface. One value of L per run.
//!
//! Layer l lies between z_l = b + l h/L and z_(l+1). Pressure p_k lives on faces
//! at height z_k. The force on the momentum of layer l is
//!     Gx p = d/dx[(h/L)(p_l + p_(l+1))/2] + p_l dz_l/dx - p_(l+1) dz_(l+1)/dx,
//!     Gz p = p_(l+1) - p_l,
//! and the constraint is the transpose, G^T (u, w) = 0.
//!
//! Columns of level 0 and 1 are the subspace "all layers equal, p_k = q (1 - k/L)".
//! A face takes the lower level of its two columns. Hence every mixture is an
//! orthogonal projection in the h-weighted norm. A coarse column receives the
//! mean of the layer fluxes: depth-integrated momentum is kept, the differences
//! between layers (shear, and the vertical profile of w) are lost.
use crate::{DRY, G};

pub const MAX: usize = 4;
pub type Col = [f64; MAX];
type Block = [Col; MAX];

pub struct Layers {
    pub n: usize,
    pub dx: f64,
    /// Number of layers in the columns of level 2 and above.
    pub fine: usize,
    pub h: Vec<f64>,
    pub b: Vec<f64>,
    /// h times layer velocity. Coarse columns use entry 0 only.
    pub u: Vec<Col>,
    pub w: Vec<Col>,
    pub level: Vec<usize>,
    /// Limit the slopes. Off only as a diagnostic on smooth waves.
    pub limit: bool,
    /// Factor on the vertical inertia. The mean w of a layer misses the kinetic energy of its
    /// variation inside the layer, so waves run too fast. The value is fitted to Airy waves.
    pub inertia: f64,
    /// Pressure unknowns per face: 0, 1 or `fine`.
    face: Vec<usize>,
    wide: Vec<bool>,
    wide_face: Vec<bool>,
    near: Vec<bool>,
    p: Vec<Col>,
    /// Pressure force on (u, w) at the end of the last step, per unit time.
    force: Option<(Vec<Col>, Vec<Col>)>,
    solver: Solver,
}

#[derive(Default)]
struct Solver {
    d: Vec<Block>,
    up: Vec<Block>,
    r: Vec<Col>,
}

#[derive(Clone)]
struct Row {
    /// Coefficients on the west and east faces.
    g: [Col; 2],
}

fn mm(a: f64, b: f64) -> f64 {
    if a * b <= 0.0 {
        0.0
    } else {
        a.signum() * (2.0 * a.abs()).min(2.0 * b.abs()).min(0.5 * (a + b).abs())
    }
}

fn mean(v: &Col, n: usize) -> f64 {
    if n == 1 {
        v[0]
    } else {
        v[..n].iter().sum::<f64>() / n as f64
    }
}

impl Layers {
    /// `bed`, `level` and `eta_u` take the distance from the west wall.
    pub fn new(
        n: usize,
        dx: f64,
        level: impl Fn(f64) -> usize,
        bed: impl Fn(f64) -> f64,
        eta_u: impl Fn(f64) -> (f64, f64),
    ) -> Self {
        let at = |c: usize| (c as f64 + 0.5) * dx;
        let level: Vec<usize> = (0..n).map(|c| level(at(c))).collect();
        let fine = level.iter().copied().max().unwrap().max(1);
        assert!(fine <= MAX && level.iter().all(|&l| l < 2 || l == fine));
        let b: Vec<f64> = (0..n).map(|c| bed(at(c))).collect();
        let h: Vec<f64> = (0..n).map(|c| (eta_u(at(c)).0 - b[c]).max(0.0)).collect();
        let any = |a: usize, z: usize| level[a..z.min(n)].iter().any(|&l| l > 1);
        let face: Vec<usize> = (0..=n)
            .map(|f| level[f.saturating_sub(1)].min(level[f.min(n - 1)]))
            .collect();
        let mut s = Layers {
            n,
            dx,
            fine,
            u: (0..n).map(|c| [h[c] * eta_u(at(c)).1; MAX]).collect(),
            w: vec![[0.0; MAX]; n],
            wide: (0..n).map(|c| any(c.saturating_sub(3), c + 4)).collect(),
            wide_face: (0..=n).map(|f| any(f.saturating_sub(2), f + 2)).collect(),
            near: (0..n)
                .map(|c| {
                    let a = c.saturating_sub(2);
                    face[a..(c + 4).min(n + 1)].iter().any(|&k| k > 0)
                })
                .collect(),
            p: vec![[0.0; MAX]; n + 1],
            force: None,
            solver: Solver::default(),
            h,
            b,
            level,
            limit: true,
            inertia: 1.0,
            face,
        };
        for c in 0..n {
            s.w[c] = [s.h[c] * s.kinematic(c, &s.h, &s.u); MAX];
        }
        s
    }
    pub fn count(&self, c: usize) -> usize {
        self.level[c].max(1)
    }
    pub fn volume(&self) -> f64 {
        self.h.iter().sum::<f64>() * self.dx
    }
    pub fn eta_at(&self, x: f64) -> f64 {
        let i = ((x / self.dx) as usize).min(self.n - 1);
        self.h[i] + self.b[i]
    }
    pub fn max_speed(&self) -> f64 {
        let layer = |c: usize| {
            self.u[c][..self.count(c)]
                .iter()
                .chain(&self.w[c][..self.count(c)])
        };
        (0..self.n)
            .filter(|&c| self.h[c] > DRY)
            .flat_map(|c| layer(c).map(move |v| v.abs() / self.h[c]))
            .fold(0.0, f64::max)
    }
    /// Pull a column towards a target level and layer velocities.
    pub fn relax(&mut self, c: usize, keep: f64, e: f64, u: &Col, w: &Col) {
        let old = self.h[c];
        self.h[c] = keep * old + (1.0 - keep) * (e - self.b[c]);
        for l in 0..self.count(c) {
            self.u[c][l] = self.h[c] * (keep * self.u[c][l] / old + (1.0 - keep) * u[l]);
            self.w[c][l] = self.h[c] * (keep * self.w[c][l] / old + (1.0 - keep) * w[l]);
        }
    }
    fn nb(&self, c: usize) -> [usize; 2] {
        [c.saturating_sub(1), (c + 1).min(self.n - 1)]
    }
    /// Mean vertical velocity implied by the mean horizontal motion.
    fn kinematic(&self, c: usize, h: &[f64], u: &[Col]) -> f64 {
        if h[c] <= DRY {
            return 0.0;
        }
        let nb = self.nb(c);
        let v = |o: usize| {
            let v = mean(&u[o], self.count(o)) / h[o].max(DRY);
            if o == c {
                -v
            } else if h[o] > DRY {
                v
            } else {
                0.0
            }
        };
        let r = 0.5 / self.dx;
        -0.5 * h[c] * (v(nb[1]) - v(nb[0])) * r
            + mean(&u[c], self.count(c)) / h[c] * (self.b[nb[1]] - self.b[nb[0]]) * r
    }
    /// Shallow-water balances of every layer, then vertical transfer between layers.
    fn balances(&self, dt: f64, h: &mut [f64], u: &mut [Col], w: &mut [Col]) {
        let (n, r, m) = (self.n, dt / self.dx, self.fine);
        // Depth and level, then layer velocities; ghosts mirror the end columns.
        let mut a = vec![[0.0f64; 2]; n + 2];
        let mut v = vec![[[0.0f64; MAX]; 2]; n + 2];
        let mut sa = a.clone();
        let mut sv = v.clone();
        let width = |i: usize| if self.wide[i - 1] { m } else { 1 };
        for i in 1..=n {
            let c = i - 1;
            let ih = if self.h[c] > DRY {
                1.0 / self.h[c]
            } else {
                0.0
            };
            a[i] = [self.h[c], self.h[c] + self.b[c]];
            for l in 0..width(i) {
                let k = if self.level[c] > 1 { l } else { 0 };
                v[i][0][l] = self.u[c][k] * ih;
                v[i][1][l] = self.w[c][k] * ih;
            }
        }
        let slope = |x: f64, y: f64| if self.limit { mm(x, y) } else { 0.5 * (x + y) };
        for (g, i) in [(0, 1), (n + 1, n)] {
            a[g] = a[i];
            v[g] = v[i];
            v[g][0].iter_mut().for_each(|x| *x = -*x);
        }
        for i in 1..=n {
            if a[i - 1][0].min(a[i + 1][0]).min(a[i][0]) < 10.0 * DRY {
                continue;
            }
            for k in 0..2 {
                sa[i][k] = slope(a[i][k] - a[i - 1][k], a[i + 1][k] - a[i][k]);
                for l in 0..width(i) {
                    sv[i][k][l] = slope(v[i][k][l] - v[i - 1][k][l], v[i + 1][k][l] - v[i][k][l]);
                }
            }
        }
        for (g, i) in [(0, 1), (n + 1, n)] {
            sa[g] = [-sa[i][0], -sa[i][1]];
            sv[g] = sv[i];
            sv[g][1].iter_mut().for_each(|x| *x = -*x);
        }
        // Mass flux of each layer, times L, on the west face of each column.
        let mut flux = vec![[0.0f64; MAX]; n + 1];
        for i in 0..=n {
            let k = if self.wide_face[i] { m } else { 1 };
            let side = |j: usize, s: f64| {
                let mut o = v[j];
                for (o, d) in o.iter_mut().zip(&sv[j]) {
                    for l in 0..k {
                        o[l] += s * d[l];
                    }
                }
                ([a[j][0] + s * sa[j][0], a[j][1] + s * sa[j][1]], o)
            };
            let ((l, vl), (q, vr)) = (side(i, 0.5), side(i + 1, -0.5));
            let (ul, ur) = (mean(&vl[0], k), mean(&vr[0], k));
            let bf = (l[1] - l[0]).max(q[1] - q[0]);
            let (hl, hr) = ((l[1] - bf).max(0.0), (q[1] - bf).max(0.0));
            let (cl, cr) = ((G * hl).sqrt(), (G * hr).sqrt());
            let sl = (ul - cl).min(ur - cr).min(0.0);
            let sr = (ul + cl).max(ur + cr).max(0.0);
            if sr - sl < 1e-12 {
                continue;
            }
            let hll =
                |fl: f64, fr: f64, jump: f64| (sr * fl - sl * fr + sl * sr * jump) / (sr - sl);
            let f0 = hll(hl * ul, hr * ur, hr - hl);
            let f1 = hll(
                hl * ul * ul + 0.5 * G * hl * hl,
                hr * ur * ur + 0.5 * G * hr * hr,
                hr * ur - hl * ul,
            );
            let (mut fu, mut fw) = ([f1; MAX], [0.0; MAX]);
            for j in 0..k {
                let f = if k == 1 {
                    f0
                } else {
                    hll(hl * vl[0][j], hr * vr[0][j], hr - hl)
                };
                let up = if f >= 0.0 { &vl } else { &vr };
                if k > 1 {
                    // Differences between layers are carried by the layer mass flux.
                    fu[j] += f * up[0][j] - f0 * if f0 >= 0.0 { ul } else { ur };
                }
                fw[j] = f * up[1][j];
                flux[i][j] = f;
            }
            for (c, s, lift) in [
                (i.wrapping_sub(1), -r, 0.5 * G * (l[0] * l[0] - hl * hl)),
                (i, r, 0.5 * G * (q[0] * q[0] - hr * hr)),
            ] {
                if c >= n {
                    continue;
                }
                h[c] += s * f0;
                if self.level[c] > 1 {
                    for j in 0..m {
                        u[c][j] += s * (fu[j] + lift);
                        w[c][j] += s * fw[j];
                    }
                } else {
                    u[c][0] += s * (mean(&fu, k) + lift);
                    if self.near[c] {
                        w[c][0] += s * mean(&fw, k);
                    }
                }
            }
        }
        for i in 1..=n {
            let c = i - 1;
            // Bed slope inside the column, balanced with the face terms.
            let (hw, he) = (a[i][0] - 0.5 * sa[i][0], a[i][0] + 0.5 * sa[i][0]);
            let s = r * 0.5 * G * (hw + he) * (sa[i][1] - sa[i][0]);
            for x in &mut u[c][..self.count(c)] {
                *x -= s;
            }
            if self.level[c] < 2 {
                continue;
            }
            // Water crossing the sigma interfaces keeps all layers equally thick.
            // It carries the mean velocity of the two layers, which conserves energy.
            let gain = |l: usize| r * (flux[c][l] - flux[c + 1][l]);
            let even = (0..m).map(gain).sum::<f64>() / m as f64;
            let mut rise = 0.0;
            for l in 0..m - 1 {
                rise += gain(l) - even;
                for (x, k) in [(&mut u[c], 0), (&mut w[c], 1)] {
                    let f = rise * 0.5 * (v[i][k][l] + v[i][k][l + 1]);
                    x[l] -= f;
                    x[l + 1] += f;
                }
            }
        }
    }
    /// Rows of G for one column, x rows first. Returns their number and weight.
    fn rows(&self, c: usize, h: &[f64], out: &mut [Row; 2 * MAX]) -> (usize, f64) {
        let (nb, r) = (self.nb(c), 0.5 / self.dx);
        let hf = [0.5 * (h[nb[0]] + h[c]) * r, 0.5 * (h[nb[1]] + h[c]) * r];
        let sign = [-1.0, 1.0];
        let bx = (self.b[nb[1]] - self.b[nb[0]]) * r;
        let count = [self.face[c], self.face[c + 1]];
        let m = self.count(c);
        out[..2 * m].fill(Row { g: [[0.0; MAX]; 2] });
        if m == 1 {
            for s in 0..2 {
                if count[s] > 0 {
                    out[0].g[s][0] = sign[s] * hf[s] + 0.5 * bx;
                    out[1].g[s][0] = -0.5;
                }
            }
            return (2, 1.0 / h[c].max(DRY));
        }
        let hx = (h[nb[1]] - h[nb[0]]) * r / m as f64;
        for l in 0..m {
            for s in 0..2 {
                let e = sign[s] * hf[s] / m as f64;
                let low = [e + 0.5 * (bx + l as f64 * hx), -0.5];
                let top = [e - 0.5 * (bx + (l + 1) as f64 * hx), 0.5];
                for k in 0..2 {
                    let g = &mut out[l + k * m].g[s];
                    if count[s] == m {
                        g[l] += low[k];
                        if l + 1 < m {
                            g[l + 1] += top[k];
                        }
                    } else if count[s] == 1 {
                        let (a, b) = (1.0 - l as f64 / m as f64, 1.0 - (l + 1) as f64 / m as f64);
                        g[0] += low[k] * a + top[k] * b;
                    }
                }
            }
        }
        (2 * m, m as f64 / h[c].max(DRY))
    }
    /// Orthogonal projection on G^T (u, w) = 0 by block tridiagonal elimination.
    fn project(&mut self, h: &[f64], u: &mut [Col], w: &mut [Col], dt: f64) {
        for c in 0..self.n {
            if self.level[c] == 0 && self.near[c] {
                w[c][0] = h[c] * self.kinematic(c, h, u);
            }
        }
        let n = self.n;
        let mut s = std::mem::take(&mut self.solver);
        s.d.clear();
        s.d.resize(n + 1, [[0.0; MAX]; MAX]);
        s.up.clear();
        s.up.resize(n + 1, [[0.0; MAX]; MAX]);
        s.r.clear();
        s.r.resize(n + 1, [0.0; MAX]);
        let mut rows: [Row; 2 * MAX] = std::array::from_fn(|_| Row { g: [[0.0; MAX]; 2] });
        for c in 0..n {
            let k = [self.face[c], self.face[c + 1]];
            if k == [0, 0] {
                continue;
            }
            let (m, (count, weight)) = (self.count(c), self.rows(c, h, &mut rows));
            for (i, row) in rows[..count].iter().enumerate() {
                let v = if i < m { u[c][i] } else { w[c][i - m] } / h[c].max(DRY) / dt;
                for a in 0..k[0] {
                    s.r[c][a] += row.g[0][a] * v;
                    let weight = if i < m { weight } else { weight / self.inertia };
                    for b in 0..k[0] {
                        s.d[c][a][b] += weight * row.g[0][a] * row.g[0][b];
                    }
                    for b in 0..k[1] {
                        s.up[c][a][b] += weight * row.g[0][a] * row.g[1][b];
                    }
                }
                for a in 0..k[1] {
                    s.r[c + 1][a] += row.g[1][a] * v;
                    let weight = if i < m { weight } else { weight / self.inertia };
                    for b in 0..k[1] {
                        s.d[c + 1][a][b] += weight * row.g[1][a] * row.g[1][b];
                    }
                }
            }
        }
        s.solve(&self.face, &mut self.p);
        for c in 0..n {
            if self.face[c] + self.face[c + 1] == 0 {
                continue;
            }
            let (m, (count, _)) = (self.count(c), self.rows(c, h, &mut rows));
            for (i, row) in rows[..count].iter().enumerate() {
                let mut f = 0.0;
                for (g, p) in row.g.iter().zip(&self.p[c..c + 2]) {
                    f += (0..self.fine).map(|a| g[a] * p[a]).sum::<f64>();
                }
                f *= dt * m as f64;
                if i < m {
                    u[c][i] -= f;
                } else {
                    w[c][i - m] -= f / self.inertia;
                }
            }
        }
        self.solver = s;
    }
    fn settle(&self, h: &mut [f64], u: &mut [Col], w: &mut [Col]) {
        for c in 0..self.n {
            if h[c] <= DRY {
                h[c] = h[c].max(0.0);
                (u[c], w[c]) = ([0.0; MAX], [0.0; MAX]);
            }
        }
    }
    /// Second-order step: Heun for the balances, trapezoidal rule for the pressure.
    /// Half of the pressure force is the one that ended the previous step, half is new and
    /// makes the final state satisfy the constraint on the final depth. Projecting each Heun
    /// stage and averaging would be first order, because the two stages push with the
    /// geometry of t + dt and t + 2 dt.
    pub fn step(&mut self, dt: f64) {
        let (h0, u0, w0) = (self.h.clone(), self.u.clone(), self.w.clone());
        let (mut h, mut u, mut w) = (h0.clone(), u0.clone(), w0.clone());
        self.balances(dt, &mut h, &mut u, &mut w);
        self.settle(&mut h, &mut u, &mut w);
        let (free_u, free_w) = (u.clone(), w.clone());
        self.project(&h, &mut u, &mut w, dt);
        (self.h, self.u, self.w) = (h.clone(), u, w);
        let (mut u, mut w) = (free_u, free_w);
        self.balances(dt, &mut h, &mut u, &mut w);
        let old = self.force.take();
        for c in 0..self.n {
            h[c] = 0.5 * (h0[c] + h[c]);
            for l in 0..self.count(c) {
                u[c][l] = 0.5 * (u0[c][l] + u[c][l]);
                w[c][l] = 0.5 * (w0[c][l] + w[c][l]);
                if let Some((fu, fw)) = &old {
                    u[c][l] += 0.5 * dt * fu[c][l];
                    w[c][l] += 0.5 * dt * fw[c][l];
                }
            }
        }
        self.settle(&mut h, &mut u, &mut w);
        // The first step has no previous force and is fully implicit.
        let part = if old.is_some() { 0.5 * dt } else { dt };
        let (mut fu, mut fw) = (u.clone(), w.clone());
        self.project(&h, &mut u, &mut w, part);
        for c in 0..self.n {
            for l in 0..self.count(c) {
                fu[c][l] = (u[c][l] - fu[c][l]) / part;
                fw[c][l] = (w[c][l] - fw[c][l]) / part;
            }
            if self.level[c] == 0 {
                // There w follows from the horizontal motion and is reset at every step.
                fw[c] = [0.0; MAX];
            }
        }
        self.force = Some((fu, fw));
        (self.h, self.u, self.w) = (h, u, w);
    }
}

impl Solver {
    /// Symmetric positive definite blocks, so no pivoting is needed.
    fn solve(&mut self, size: &[usize], p: &mut [Col]) {
        let last = size.len() - 1;
        for f in 0..=last {
            let k = size[f];
            let next = if f < last { size[f + 1] } else { 0 };
            let (d, up, r) = (&mut self.d[f], &mut self.up[f], &mut self.r[f]);
            let keep = *up;
            // Gauss-Jordan: up becomes D^-1 up, r becomes D^-1 r.
            for i in 0..k {
                let inv = 1.0 / d[i][i];
                d[i][i..k].iter_mut().for_each(|x| *x *= inv);
                up[i][..next].iter_mut().for_each(|x| *x *= inv);
                r[i] *= inv;
                for j in (0..k).filter(|&j| j != i) {
                    let e = d[j][i];
                    for a in i..k {
                        d[j][a] -= e * d[i][a];
                    }
                    for a in 0..next {
                        up[j][a] -= e * up[i][a];
                    }
                    r[j] -= e * r[i];
                }
            }
            let (up, r) = (*up, *r);
            for a in 0..next {
                for i in 0..k {
                    self.r[f + 1][a] -= keep[i][a] * r[i];
                    for b in 0..next {
                        self.d[f + 1][a][b] -= keep[i][a] * up[i][b];
                    }
                }
            }
        }
        for f in (0..=last).rev() {
            p[f] = [0.0; MAX];
            for i in 0..size[f] {
                p[f][i] = self.r[f][i];
                if f < last {
                    for a in 0..size[f + 1] {
                        p[f][i] -= self.up[f][i][a] * p[f + 1][a];
                    }
                }
            }
        }
    }
}

//! Finite volumes shared by both levels, and the choice of where to enrich.
use crate::solve::{Cell, cg};
use crate::{DRY, G};

#[derive(Clone, Copy)]
pub enum Level {
    Hydrostatic,
    Everywhere,
    Adaptive(f64),
    Box(f64, f64),
}

pub struct Sim {
    pub nx: usize,
    pub ny: usize,
    pub dx: f64,
    pub h: Vec<f64>,
    pub b: Vec<f64>,
    pub on: Vec<bool>,
    m: [Vec<f64>; 3],
    level: Level,
    near: Vec<bool>,
    node: Vec<usize>,
    nodes: usize,
    list: Vec<usize>,
    q: Vec<f64>,
    q_grid: Vec<f64>,
    wold: Vec<f64>,
    count: usize,
    clock: f64,
    /// Width added around detected cells, in metres. Three depths.
    pub margin: f64,
}

fn mm(a: f64, b: f64) -> f64 {
    // Monotonised central slope.
    if a * b <= 0.0 {
        0.0
    } else {
        a.signum() * (2.0 * a.abs()).min(2.0 * b.abs()).min(0.5 * (a + b).abs())
    }
}

impl Sim {
    pub fn new(nx: usize, ny: usize, dx: f64, level: Level) -> Self {
        let n = nx * ny;
        let z = || vec![0.0; n];
        let nn = (nx + 1) * (ny + 1);
        Sim {
            nx,
            ny,
            dx,
            h: z(),
            b: z(),
            on: vec![false; n],
            m: [z(), z(), z()],
            level,
            near: vec![false; n],
            node: vec![usize::MAX; nn],
            nodes: 0,
            list: vec![],
            q: vec![],
            q_grid: vec![0.0; nn],
            wold: z(),
            count: 0,
            clock: 0.0,
            margin: 30.0,
        }
    }
    pub fn fill(&mut self, b: impl Fn(f64, f64) -> f64, w: impl Fn(f64, f64) -> (f64, f64)) {
        for j in 0..self.ny {
            for i in 0..self.nx {
                let (x, y, c) = (
                    (i as f64 + 0.5) * self.dx,
                    (j as f64 + 0.5) * self.dx,
                    j * self.nx + i,
                );
                let (e, u) = w(x, y);
                self.b[c] = b(x, y);
                self.h[c] = (e - self.b[c]).max(0.0);
                self.m[0][c] = self.h[c] * u;
            }
        }
        for c in 0..self.h.len() {
            self.wold[c] = self.kinematic(c, &self.h, &self.m);
        }
        self.choose();
        for c in 0..self.h.len() {
            self.m[2][c] = self.h[c] * self.wold[c];
        }
    }
    /// Pull one cell towards a target level, velocity and vertical velocity.
    pub fn relax(&mut self, c: usize, keep: f64, [e, u, w]: [f64; 3]) {
        let still = -self.b[c];
        let v = [self.m[0][c] / self.h[c], self.m[2][c] / self.h[c]];
        self.h[c] = keep * self.h[c] + (1.0 - keep) * (still + e);
        self.m[0][c] = self.h[c] * (keep * v[0] + (1.0 - keep) * u);
        self.m[2][c] = self.h[c] * (keep * v[1] + (1.0 - keep) * w);
    }
    pub fn volume(&self) -> f64 {
        self.h.iter().sum::<f64>() * self.dx * self.dx
    }
    pub fn share(&self) -> f64 {
        self.list.len() as f64 / self.h.len() as f64
    }
    pub fn max_speed(&self) -> f64 {
        (0..self.h.len())
            .filter(|&c| self.h[c] > DRY)
            .map(|c| self.m[0][c].hypot(self.m[1][c]) / self.h[c])
            .fold(0.0, f64::max)
    }
    pub fn eta_at(&self, x: f64, y: f64) -> f64 {
        let i = ((x / self.dx) as usize).min(self.nx - 1);
        let j = ((y / self.dx) as usize).min(self.ny - 1);
        self.h[j * self.nx + i] + self.b[j * self.nx + i]
    }
    /// Neighbours W, E, S, N. A wall returns the cell itself.
    fn nb(&self, c: usize) -> [usize; 4] {
        let (i, j) = (c % self.nx, c / self.nx);
        [
            if i > 0 { c - 1 } else { c },
            if i + 1 < self.nx { c + 1 } else { c },
            if j > 0 { c - self.nx } else { c },
            if j + 1 < self.ny { c + self.nx } else { c },
        ]
    }
    /// Mean vertical velocity implied by the horizontal motion.
    fn kinematic(&self, c: usize, h: &[f64], m: &[Vec<f64>; 3]) -> f64 {
        if h[c] <= DRY {
            return 0.0;
        }
        let n = self.nb(c);
        let v = |k: usize, o: usize| {
            if o == c {
                -m[k][c] / h[c]
            } else if h[o] > DRY {
                m[k][o] / h[o]
            } else {
                0.0
            }
        };
        let r = 0.5 / self.dx;
        let div = (v(0, n[1]) - v(0, n[0]) + v(1, n[3]) - v(1, n[2])) * r;
        let slope = |p: usize, q: usize| (self.b[p] - self.b[q]) * r;
        -0.5 * h[c] * div + (m[0][c] * slope(n[1], n[0]) + m[1][c] * slope(n[3], n[2])) / h[c]
    }
    /// Select enriched cells. Adaptive: neglected bed pressure over g h exceeds tol.
    fn choose(&mut self) {
        let (nx, ny) = (self.nx, self.ny);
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
                        if self.h[c] <= DRY || self.clock == 0.0 {
                            return false;
                        }
                        let n = self.nb(c);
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
        // Keep warm-start values, then number corners whose cells are all enriched.
        for (k, &n) in self.node.iter().enumerate() {
            self.q_grid[k] = if n == usize::MAX { 0.0 } else { self.q[n] };
        }
        self.nodes = 0;
        self.q.clear();
        for j in 0..=ny {
            for i in 0..=nx {
                let ok = (j.saturating_sub(1)..=j.min(ny - 1)).all(|jj| {
                    (i.saturating_sub(1)..=i.min(nx - 1))
                        .all(|ii| self.on[jj * nx + ii] && self.h[jj * nx + ii] > 10.0 * DRY)
                });
                let k = j * (nx + 1) + i;
                self.node[k] = if ok {
                    self.q.push(self.q_grid[k]);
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
    }
    fn corners(&self, c: usize) -> [usize; 4] {
        let k = c / self.nx * (self.nx + 1) + c % self.nx;
        [k, k + 1, k + self.nx + 1, k + self.nx + 2]
    }
    /// Shallow-water fluxes with hydrostatic reconstruction. Adds dt L(state).
    fn balances(
        &self,
        h: &[f64],
        m: &[Vec<f64>; 3],
        dt: f64,
        dh: &mut [f64],
        dm: &mut [Vec<f64>; 3],
    ) {
        let (nx, ny) = (self.nx, self.ny);
        let r = dt / self.dx;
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
            // Primitive values: depth, level, normal, transverse, vertical velocity.
            let mut p = vec![[0.0f64; 5]; len + 2];
            let mut s = vec![[0.0f64; 5]; len + 2];
            for row in 0..rows {
                let id = |i: usize| row * rs + i * st;
                for i in 0..len {
                    let c = id(i);
                    let ih = if h[c] > DRY { 1.0 / h[c] } else { 0.0 };
                    p[i + 1] = [
                        h[c],
                        h[c] + self.b[c],
                        m[a][c] * ih,
                        m[t][c] * ih,
                        m[2][c] * ih,
                    ];
                }
                for (g, i) in [(0, 1), (len + 1, len)] {
                    p[g] = p[i];
                    p[g][2] = -p[i][2];
                }
                for i in 1..=len {
                    for k in 0..5 {
                        s[i][k] = mm(p[i][k] - p[i - 1][k], p[i + 1][k] - p[i][k]);
                    }
                    if p[i - 1][0].min(p[i + 1][0]).min(p[i][0]) < 10.0 * DRY {
                        s[i] = [0.0; 5];
                    }
                }
                for (g, i) in [(0, 1), (len + 1, len)] {
                    s[g] = s[i];
                    for k in [0, 1, 3, 4] {
                        s[g][k] = -s[i][k];
                    }
                }
                for i in 0..=len {
                    let (mut l, mut q) = (p[i], p[i + 1]);
                    for k in 0..5 {
                        l[k] += 0.5 * s[i][k];
                        q[k] -= 0.5 * s[i + 1][k];
                    }
                    let bf = (l[1] - l[0]).max(q[1] - q[0]);
                    let (hl, hr) = ((l[1] - bf).max(0.0), (q[1] - bf).max(0.0));
                    let (cl, cr) = ((G * hl).sqrt(), (G * hr).sqrt());
                    let sl = (l[2] - cl).min(q[2] - cr).min(0.0);
                    let sr = (l[2] + cl).max(q[2] + cr).max(0.0);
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
                    if i > 0 {
                        let c = id(i - 1);
                        dh[c] -= r * f0;
                        dm[a][c] -= r * (f1 + 0.5 * G * (l[0] * l[0] - hl * hl));
                        dm[t][c] -= r * f0 * up[3];
                        if self.near[c] {
                            dm[2][c] -= r * f0 * up[4];
                        }
                    }
                    if i < len {
                        let c = id(i);
                        dh[c] += r * f0;
                        dm[a][c] += r * (f1 + 0.5 * G * (q[0] * q[0] - hr * hr));
                        dm[t][c] += r * f0 * up[3];
                        if self.near[c] {
                            dm[2][c] += r * f0 * up[4];
                        }
                    }
                }
                for i in 1..=len {
                    // Bed slope inside the cell, balanced with the face terms.
                    let (hw, he) = (p[i][0] - 0.5 * s[i][0], p[i][0] + 0.5 * s[i][0]);
                    dm[a][id(i - 1)] -= r * 0.5 * G * (hw + he) * (s[i][1] - s[i][0]);
                }
            }
        }
    }
    /// Enforce the vertical balance on enriched cells. Returns solver iterations.
    fn project(&mut self, h: &[f64], m: &mut [Vec<f64>; 3], dt: f64) -> usize {
        for c in 0..h.len() {
            if self.near[c] && !self.on[c] {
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
        for d in &mut diag {
            *d = if *d > 0.0 { 1.0 / *d } else { 0.0 };
        }
        diag[dummy] = 0.0;
        rhs[dummy] = 0.0;
        self.q.resize(dummy + 1, 0.0);
        self.q[dummy] = 0.0;
        let mut w = std::array::from_fn(|_| vec![0.0; dummy + 1]);
        let it = cg(&cells, &diag, &rhs, &mut self.q, &mut w);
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
    /// Two-stage, second-order step. Pressure acts implicitly in each stage.
    pub fn step(&mut self, dt: f64) -> usize {
        if matches!(self.level, Level::Adaptive(_))
            && self.count.is_multiple_of(10)
            && self.count > 0
        {
            self.choose();
        }
        self.count += 1;
        self.clock += dt;
        let (h0, m0) = (self.h.clone(), self.m.clone());
        let mut it = 0;
        for _ in 0..2 {
            let (mut h, mut m) = (self.h.clone(), self.m.clone());
            self.balances(&self.h, &self.m, dt, &mut h, &mut m);
            for c in 0..h.len() {
                if h[c] <= DRY {
                    h[c] = h[c].max(0.0);
                    for k in 0..3 {
                        m[k][c] = 0.0;
                    }
                }
            }
            it += self.project(&h, &mut m, dt);
            self.h = h;
            self.m = m;
        }
        for c in 0..h0.len() {
            self.h[c] = 0.5 * (h0[c] + self.h[c]);
            for k in 0..3 {
                self.m[k][c] = 0.5 * (m0[k][c] + self.m[k][c]);
            }
        }
        it
    }
}

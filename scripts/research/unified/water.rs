//! Finite volumes shared by both levels, and the choice of where to enrich.
use crate::{DRY, G};

/// Dry depth when following the shoreline. Water crossing a dry bed must first set this film
/// in motion, so 1 mm slows a front as much as 1 mm of still water would.
const FILM: f64 = 1e-6;

#[derive(Clone, Copy)]
pub enum Level {
    Hydrostatic,
    Everywhere,
    Adaptive(f64),
    Box(f64, f64),
}

/// Options added after the smooth-wave trial. The default reproduces that trial.
#[derive(Clone, Copy, Default)]
pub struct Opt {
    /// Follow the shoreline: fade q in thin water and refresh the wet corners at every stage.
    pub robust: bool,
    /// Drop q at breaking fronts.
    pub breaking: bool,
    /// Manning coefficient, s/m^(1/3).
    pub manning: f64,
    /// Added vertical inertia, as a share. One pressure per column makes waves too fast.
    /// 0.127 keeps the frequency within 1.3 % of Airy waves up to k h = 2, instead of 2.8 %.
    pub inertia: f64,
    /// Two layers per enriched column, see pressure2.rs.
    pub double: bool,
}

/// h times mean velocity (x, y, z), then h times bottom layer minus mean, with two layers.
pub type State = [Vec<f64>; 6];

pub struct Sim {
    pub nx: usize,
    pub ny: usize,
    pub dx: f64,
    pub h: Vec<f64>,
    pub b: Vec<f64>,
    pub on: Vec<bool>,
    pub(crate) m: State,
    pub(crate) level: Level,
    pub(crate) near: Vec<bool>,
    pub(crate) node: Vec<usize>,
    pub(crate) nodes: usize,
    pub(crate) list: Vec<usize>,
    pub(crate) q: Vec<f64>,
    pub(crate) q_grid: Vec<f64>,
    /// Pressure at the end of the last step, by corner. None where no q acted.
    pub(crate) q_last: Vec<Option<[f64; 2]>>,
    pub(crate) wold: Vec<f64>,
    count: usize,
    pub(crate) opt: Opt,
    dry: f64,
    pub(crate) broken: Vec<bool>,
    pub(crate) fade: Vec<f64>,
    /// Depth added by clipping negative values, m.
    pub clipped: f64,
    pub(crate) clock: f64,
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
    pub fn new(nx: usize, ny: usize, dx: f64, level: Level, opt: Opt) -> Self {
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
            m: std::array::from_fn(|_| z()),
            level,
            near: vec![false; n],
            node: vec![usize::MAX; nn],
            nodes: 0,
            list: vec![],
            q: vec![],
            q_grid: vec![0.0; 2 * nn],
            q_last: vec![None; nn],
            wold: z(),
            count: 0,
            clock: 0.0,
            opt,
            dry: if opt.robust { FILM } else { DRY },
            broken: vec![false; n],
            fade: vec![],
            clipped: 0.0,
            margin: 30.0,
        }
    }
    pub fn fill(&mut self, b: impl Fn(f64, f64) -> f64, w: impl Fn(f64, f64) -> (f64, f64)) {
        self.fill2(b, |x, y| {
            let (e, u) = w(x, y);
            (e, u, 0.0)
        });
    }
    pub fn fill2(&mut self, b: impl Fn(f64, f64) -> f64, w: impl Fn(f64, f64) -> (f64, f64, f64)) {
        for j in 0..self.ny {
            for i in 0..self.nx {
                let (x, y, c) = (
                    (i as f64 + 0.5) * self.dx,
                    (j as f64 + 0.5) * self.dx,
                    j * self.nx + i,
                );
                let (e, u, v) = w(x, y);
                self.b[c] = b(x, y);
                self.h[c] = (e - self.b[c]).max(0.0);
                self.m[0][c] = self.h[c] * u;
                self.m[1][c] = self.h[c] * v;
            }
        }
        for c in 0..self.h.len() {
            self.wold[c] = self.kinematic(c, &self.h, &self.m);
        }
        self.choose();
        for c in 0..self.h.len() {
            self.m[2][c] = self.h[c] * self.wold[c];
            if self.opt.double && self.near[c] {
                self.m[5][c] = 0.25 * self.h[c].powi(2) * self.divergence(c, &self.h, &self.m);
            }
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
    /// Fastest signal, for the time step.
    pub fn signal(&self) -> f64 {
        (0..self.h.len())
            .filter(|&c| self.h[c] > self.dry)
            .map(|c| {
                self.m[0][c].abs().max(self.m[1][c].abs()) / self.h[c] + (G * self.h[c]).sqrt()
            })
            .fold(1e-6, f64::max)
    }
    /// Energy per density, crest level and place, front place, highest wet bed, speeds, shares.
    pub fn gauge(&self, mark: f64) -> [f64; 9] {
        let mut o = [
            0.0,
            f64::MIN,
            0.0,
            0.0,
            f64::MIN,
            0.0,
            0.0,
            self.share(),
            0.0,
        ];
        for c in 0..self.h.len() {
            let (h, x) = (self.h[c], ((c % self.nx) as f64 + 0.5) * self.dx);
            o[0] += G * h * (0.5 * h + self.b[c]);
            if h <= DRY {
                continue;
            }
            // In adaptive runs hydrostatic cells count their implied vertical motion too.
            // Counting it only once they are enriched would show a rise at every switch.
            let w = if self.near[c] {
                self.m[2][c]
            } else if matches!(self.level, Level::Adaptive(_)) {
                h * self.kinematic(c, &self.h, &self.m)
            } else {
                0.0
            };
            let flow = self.m[0][c].powi(2) + self.m[1][c].powi(2);
            o[0] += 0.5 * (flow + (1.0 + self.opt.inertia) * w * w) / h;
            let d = if self.near[c] || !matches!(self.level, Level::Adaptive(_)) {
                self.m[5][c]
            } else if self.opt.double {
                0.25 * h * h * self.divergence(c, &self.h, &self.m)
            } else {
                0.0
            };
            let shear = self.m[3][c].powi(2) + self.m[4][c].powi(2);
            o[0] += 0.5 * (shear + (1.0 + self.opt.inertia) * d * d) / h;
            let speed = flow.sqrt() / h;
            o[6] = o[6].max(speed);
            if h > 10.0 * DRY {
                o[4] = o[4].max(self.b[c]);
                if h + self.b[c] > o[1] {
                    (o[1], o[2]) = (h + self.b[c], x);
                }
                if h + self.b[c] > mark {
                    o[3] = x;
                }
            }
            if h > 100.0 * DRY {
                o[5] = o[5].max(speed);
            }
            o[8] += self.broken[c] as u8 as f64 / self.h.len() as f64;
        }
        o[0] *= self.dx * self.dx;
        o
    }
    /// x, y, depth, bed, u, v, w, enriched, broken.
    pub fn dump(&self, f: &mut impl std::io::Write) {
        for c in 0..self.h.len() {
            let ih = if self.h[c] > DRY {
                1.0 / self.h[c]
            } else {
                0.0
            };
            writeln!(
                f,
                "{} {} {:.9e} {:.9e} {:.9e} {:.9e} {:.9e} {} {}",
                ((c % self.nx) as f64 + 0.5) * self.dx,
                ((c / self.nx) as f64 + 0.5) * self.dx,
                self.h[c],
                self.b[c],
                self.m[0][c] * ih,
                self.m[1][c] * ih,
                self.m[2][c] * ih,
                self.on[c] as u8,
                self.broken[c] as u8
            )
            .unwrap();
        }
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
    pub(crate) fn nb(&self, c: usize) -> [usize; 4] {
        let (i, j) = (c % self.nx, c / self.nx);
        [
            if i > 0 { c - 1 } else { c },
            if i + 1 < self.nx { c + 1 } else { c },
            if j > 0 { c - self.nx } else { c },
            if j + 1 < self.ny { c + self.nx } else { c },
        ]
    }
    /// Pressure unknowns per corner.
    pub(crate) fn per(&self) -> usize {
        1 + self.opt.double as usize
    }
    /// Divergence of the mean horizontal velocity.
    pub(crate) fn divergence(&self, c: usize, h: &[f64], m: &State) -> f64 {
        if h[c] <= self.dry {
            return 0.0;
        }
        let n = self.nb(c);
        let v = |k: usize, o: usize| {
            if o == c {
                -m[k][c] / h[c]
            } else if h[o] > self.dry {
                m[k][o] / h[o]
            } else if self.opt.robust {
                m[k][c] / h[c]
            } else {
                0.0
            }
        };
        let r = 0.5 / self.dx;
        (v(0, n[1]) - v(0, n[0]) + v(1, n[3]) - v(1, n[2])) * r
    }
    /// Mean vertical velocity implied by the horizontal motion.
    pub(crate) fn kinematic(&self, c: usize, h: &[f64], m: &State) -> f64 {
        if h[c] <= self.dry {
            return 0.0;
        }
        let (n, r) = (self.nb(c), 0.5 / self.dx);
        let slope = |p: usize, q: usize| (self.b[p] - self.b[q]) * r;
        -0.5 * h[c] * self.divergence(c, h, m)
            + (m[0][c] * slope(n[1], n[0]) + m[1][c] * slope(n[3], n[2])) / h[c]
    }
    /// Shallow-water fluxes with hydrostatic reconstruction. Adds dt L(state).
    fn balances(&self, h: &[f64], m: &State, dt: f64, dh: &mut [f64], dm: &mut State) {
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
    fn settle(&mut self, h: &mut [f64], m: &mut State) {
        for c in 0..h.len() {
            if h[c] <= self.dry {
                self.clipped += (-h[c]).max(0.0);
                h[c] = h[c].max(0.0);
                for v in m.iter_mut() {
                    v[c] = 0.0;
                }
            }
        }
    }
    /// Second-order step: Heun for the balances, trapezoidal rule for the pressure.
    /// Projecting each Heun stage and averaging would be first order, because the two
    /// stages push with the geometry of t + dt and t + 2 dt. Here a corner that stays
    /// active takes part of its previous force and the rest from a new one, which makes the
    /// final state satisfy the constraint on the final depth. A corner that has just become
    /// active, or is fading near the shore, is fully implicit.
    pub fn step(&mut self, dt: f64) -> usize {
        if matches!(self.level, Level::Adaptive(_))
            && self.count.is_multiple_of(10)
            && self.count > 0
        {
            self.choose();
        }
        self.count += 1;
        self.clock += dt;
        let moving = self.opt.robust && !matches!(self.level, Level::Hydrostatic);
        if moving {
            self.follow_shore();
        }
        let (h0, m0) = (self.h.clone(), self.m.clone());
        let (mut h, mut free) = (h0.clone(), m0.clone());
        self.balances(&h0, &m0, dt, &mut h, &mut free);
        self.settle(&mut h, &mut free);
        let mut m = free.clone();
        if self.opt.manning > 0.0 {
            self.friction(&h, &mut m, dt);
        }
        let mut it = self.project(&h, &mut m, dt);
        (self.h, self.m) = (h.clone(), m);
        if moving {
            self.follow_shore();
        }
        let mut m = free;
        self.balances(&self.h, &self.m, dt, &mut h, &mut m);
        for c in 0..h.len() {
            h[c] = 0.5 * (h0[c] + h[c]);
            for k in 0..3 * self.per() {
                m[k][c] = 0.5 * (m0[k][c] + m[k][c]);
            }
        }
        self.settle(&mut h, &mut m);
        (self.h, self.m) = (h.clone(), m);
        if moving {
            self.follow_shore();
        }
        let mut m = self.m.clone();
        let part = self.push_old(&h0, &h, &mut m, dt);
        if self.opt.manning > 0.0 {
            self.friction(&h, &mut m, dt);
        }
        it += self.project(&h, &mut m, dt);
        self.keep_force(&part);
        self.m = m;
        if self.opt.breaking && !matches!(self.level, Level::Hydrostatic) {
            self.flag_fronts(&h0, dt);
        }
        it
    }
    /// Manning friction, implicit: solves m = m* - dt g n^2 |m| m / h^(7/3) exactly.
    fn friction(&self, h: &[f64], m: &mut State, dt: f64) {
        for c in 0..h.len() {
            if h[c] > self.dry {
                let k = dt * G * self.opt.manning.powi(2) / h[c].powf(7.0 / 3.0);
                let f = 2.0 / (1.0 + (1.0 + 4.0 * k * m[0][c].hypot(m[1][c])).sqrt());
                m[0][c] *= f;
                m[1][c] *= f;
                m[3][c] *= f;
                m[4][c] *= f;
            }
        }
    }
}

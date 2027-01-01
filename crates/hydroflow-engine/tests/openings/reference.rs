//! The explicit scheme with openings, rewritten from SOCLE-3 and OUVERTURES.md
//! for small frictionless grids: walls, and optionally an entry of given speed
//! on the west side. It shares no code with the engine.

use crate::law;
use crate::scene::{G, Gate, Scene};

#[derive(Clone)]
pub struct State {
    pub h: Vec<f64>,
    /// Face speeds of both axes; 0 on sides and opening faces.
    pub w: [Vec<f64>; 2],
    pub speeds: Vec<f64>,
}

pub struct Reference {
    nx: usize,
    ny: usize,
    dx: f64,
    bed: Vec<f64>,
    gates: Vec<Gate>,
    /// Unit discharge and speed entering on the west side.
    entry: Option<(f64, f64)>,
    /// Leave the jets out of the transverse transport, to show that a trial sees it.
    pub no_transverse_jet: bool,
    pub state: State,
    /// n_a q of each opening, mean of the last step.
    pub flows: Vec<f64>,
}

fn minmod(a: f64, b: f64) -> f64 {
    if a * b > 0.0 {
        if a.abs() < b.abs() { a } else { b }
    } else {
        0.0
    }
}

impl Reference {
    pub fn new(scene: &Scene, entry: Option<(f64, f64)>) -> Reference {
        let speeds = scene.gates.iter().zip(&scene.speeds);
        // Walls, the entry and opening faces hold no speed.
        let mut w = [scene.u.clone(), scene.v.clone()];
        for j in 0..scene.ny {
            w[0][j * (scene.nx + 1)] = 0.0;
            w[0][j * (scene.nx + 1) + scene.nx] = 0.0;
        }
        for i in 0..scene.nx {
            w[1][i] = 0.0;
            w[1][scene.ny * scene.nx + i] = 0.0;
        }
        for g in &scene.gates {
            w[g.axis][g.face(scene.nx)] = 0.0;
        }
        Reference {
            nx: scene.nx,
            ny: scene.ny,
            dx: scene.dx,
            bed: scene.bed.clone(),
            gates: scene.gates.clone(),
            entry,
            no_transverse_jet: false,
            state: State {
                h: scene.h.clone(),
                w,
                speeds: speeds
                    .map(|(g, &u)| if g.n_a() > 0.0 { u } else { 0.0 })
                    .collect(),
            },
            flows: vec![0.0; scene.gates.len()],
        }
    }

    /// Cells along axis `d` and lines across it.
    fn size(&self, d: usize) -> (usize, usize) {
        if d == 0 {
            (self.nx, self.ny)
        } else {
            (self.ny, self.nx)
        }
    }

    fn cell(&self, d: usize, i: usize, j: usize) -> usize {
        if d == 0 {
            j * self.nx + i
        } else {
            i * self.nx + j
        }
    }

    fn face(&self, d: usize, i: usize, j: usize) -> usize {
        if d == 0 {
            j * (self.nx + 1) + i
        } else {
            i * self.nx + j
        }
    }

    /// Openings of face `i` of line `j`.
    fn on(&self, d: usize, i: usize, j: usize) -> Vec<usize> {
        let cell = if d == 0 { [i, j] } else { [j, i] };
        (0..self.gates.len())
            .filter(|&k| self.gates[k].axis == d && self.gates[k].cell == cell)
            .collect()
    }

    /// Raised bottom and useful height.
    fn sill(&self, g: &Gate) -> (f64, f64) {
        let (l, r) = g.cells(self.nx);
        let z = g.bottom.max(self.bed[l]).max(self.bed[r]);
        (z, g.top - z)
    }

    /// One pass: the new state and the n_a q of its start.
    fn pass(&self, x: &State, dt: f64) -> (State, Vec<f64>) {
        let lambda = dt / self.dx;
        let (h, bed) = (&x.h, &self.bed);
        let level = |k: usize| h[k] + bed[k];
        // Discharge of each opening.
        let q: Vec<f64> = self
            .gates
            .iter()
            .enumerate()
            .map(|(n, g)| {
                let (l, r) = g.cells(self.nx);
                let (z, height) = self.sill(g);
                let from = if x.speeds[n] > 0.0 { l } else { r };
                let wet = height > 0.0 && g.n_a() > 0.0 && level(from) > z;
                if wet {
                    g.c * h[from] * x.speeds[n]
                } else {
                    0.0
                }
            })
            .collect();
        // Discharge of each face.
        let mut f = [vec![0.0; x.w[0].len()], vec![0.0; x.w[1].len()]];
        for d in 0..2 {
            let (nn, nt) = self.size(d);
            for j in 0..nt {
                if d == 0 {
                    f[0][self.face(0, 0, j)] = self.entry.map_or(0.0, |e| e.0);
                }
                let slope = |i: usize| {
                    let open = !self.on(d, i, j).is_empty() || !self.on(d, i + 1, j).is_empty();
                    if i == 0 || i + 1 == nn || open {
                        return 0.0;
                    }
                    let v = |i| h[self.cell(d, i, j)];
                    minmod(v(i) - v(i - 1), v(i + 1) - v(i))
                };
                for i in 1..nn {
                    let face = self.face(d, i, j);
                    let gates = self.on(d, i, j);
                    let (l, r) = (self.cell(d, i - 1, j), self.cell(d, i, j));
                    let u = x.w[d][face];
                    f[d][face] = if !gates.is_empty() {
                        gates.iter().map(|&k| self.gates[k].n_a() * q[k]).sum()
                    } else if h[l] + h[r] > 0.0 {
                        let depth = if u > 0.0 {
                            h[l] + slope(i - 1) / 2.0
                        } else {
                            h[r] - slope(i) / 2.0
                        };
                        depth * u
                    } else {
                        0.0
                    };
                }
            }
        }
        // Speed carried by face `i` as seen from cell `k`.
        let carried = |d: usize, i: usize, j: usize, k: usize| {
            let face = self.face(d, i, j);
            let gates = self.on(d, i, j);
            let bound = match self.entry {
                Some((_, speed)) if d == 0 && i == 0 => speed,
                _ if gates.is_empty() => x.w[d][face].abs(),
                _ => gates.iter().filter(|&&n| q[n] != 0.0).fold(0.0, |m, &n| {
                    let g = &self.gates[n];
                    let (l, r) = g.cells(self.nx);
                    let (z, height) = self.sill(g);
                    let (from, to) = if x.speeds[n] > 0.0 { (l, r) } else { (r, l) };
                    let head = (level(from) - z).max(0.0);
                    let t = (level(to) - z).max(2.0 / 3.0 * head).min(height);
                    f64::max(m, g.n_a() * x.speeds[n].abs() * h[from] / t)
                }),
            };
            if h[k] > 0.0 {
                bound.min((f[d][face] / h[k]).abs()).copysign(f[d][face])
            } else {
                0.0
            }
        };
        // Sections, new speeds and jets of the openings.
        let mut speeds = vec![0.0; self.gates.len()];
        let mut jets = [
            vec![(0.0, 0.0); x.w[0].len()],
            vec![(0.0, 0.0); x.w[1].len()],
        ];
        for (n, g) in self.gates.iter().enumerate() {
            let d = g.axis;
            let [a, b] = g.cell;
            let (i, j) = if d == 0 { (a, b) } else { (b, a) };
            let (z, height) = self.sill(g);
            if height <= 0.0 || g.n_a() == 0.0 {
                continue;
            }
            let (l, r) = g.cells(self.nx);
            let across = g.dir[1 - d] * g.dir[d].signum();
            let side = |k: usize, along: usize, opposite: usize, towards: f64| {
                // The two faces of the cell in the other axis.
                let vt = (carried(1 - d, j, along, k) + carried(1 - d, j + 1, along, k)) / 2.0;
                let v = towards * (g.n_a() * carried(d, opposite, j, k) + across * vt);
                let approach = if level(k) > z { v.max(0.0) } else { 0.0 };
                law::Side {
                    h: h[k],
                    eta: level(k),
                    approach,
                }
            };
            let (left, right) = (side(l, i - 1, i - 1, 1.0), side(r, i, i + 1, -1.0));
            let u = x.speeds[n];
            speeds[n] = law::pass_speed(z, height, g.c, left, right, u, lambda);
            let (from, to) = if u > 0.0 {
                (left, right)
            } else {
                (right, left)
            };
            let w = law::jet(z, height, g.c, from, to, u).copysign(u);
            let face = self.face(d, i, j);
            jets[d][face].0 += g.n_a() * q[n].abs() * w;
            jets[d][face].1 += q[n].abs();
        }
        let mut next = x.clone();
        next.speeds = speeds;
        for (k, depth) in next.h.iter_mut().enumerate() {
            let (i, j) = (k % self.nx, k / self.nx);
            let (west, south) = (j * (self.nx + 1) + i, k);
            *depth = h[k]
                - lambda * ((f[0][west + 1] - f[0][west]) + (f[1][south + self.nx] - f[1][south]));
        }
        for d in 0..2 {
            let (nn, nt) = self.size(d);
            let open = |i: usize, j: usize| !self.on(d, i, j).is_empty();
            // The value that the transport and the slopes see on each face.
            let value = |i: usize, j: usize| {
                let face = self.face(d, i, j);
                let (sum, weight) = jets[d][face];
                match open(i, j) {
                    true if weight > 0.0 => sum / weight,
                    true => 0.0,
                    false => x.w[d][face],
                }
            };
            let along = |i: usize, j: usize| {
                if i == 0 || i == nn || open(i, j) {
                    0.0
                } else {
                    minmod(value(i, j) - value(i - 1, j), value(i + 1, j) - value(i, j))
                }
            };
            let seen = |i: usize, j: usize| {
                if self.no_transverse_jet && open(i, j) {
                    0.0
                } else {
                    value(i, j)
                }
            };
            let across = |i: usize, j: usize| {
                if j == 0 || j + 1 == nt {
                    0.0
                } else {
                    minmod(seen(i, j) - seen(i, j - 1), seen(i, j + 1) - seen(i, j))
                }
            };
            // Momentum through cell `i`, between faces `i` and `i + 1`.
            let through = |i: usize, j: usize| {
                let g = (f[d][self.face(d, i, j)] + f[d][self.face(d, i + 1, j)]) / 2.0;
                if g == 0.0 {
                    return 0.0;
                }
                if let Some((q, speed)) = self.entry
                    && d == 0
                    && i == 0
                    && g > 0.0
                {
                    return g * speed * (q / g).min(1.0).sqrt();
                }
                let (k, sign) = if g > 0.0 { (i, 1.0) } else { (i + 1, -1.0) };
                if open(k, j) {
                    let flux = f[d][self.face(d, k, j)];
                    g * value(k, j) * (flux / g).abs().min(1.0).sqrt()
                } else {
                    g * (value(k, j) + sign * along(k, j) / 2.0)
                }
            };
            // Momentum through the corner line `j` (between lines `j - 1` and `j`).
            let corner = |i: usize, j: usize| {
                if j == 0 || j == nt {
                    return 0.0;
                }
                let o = 1 - d;
                let g = (f[o][self.face(o, j, i - 1)] + f[o][self.face(o, j, i)]) / 2.0;
                if g > 0.0 {
                    g * (seen(i, j - 1) + across(i, j - 1) / 2.0)
                } else {
                    g * (seen(i, j) - across(i, j) / 2.0)
                }
            };
            for j in 0..nt {
                for i in 1..nn {
                    let face = self.face(d, i, j);
                    if open(i, j) {
                        next.w[d][face] = 0.0;
                        continue;
                    }
                    let (l, r) = (self.cell(d, i - 1, j), self.cell(d, i, j));
                    let theta = (h[l] + h[r]) / 2.0;
                    let moved = through(i, j) - through(i - 1, j) + corner(i, j + 1) - corner(i, j);
                    let m = theta * x.w[d][face] - lambda * moved;
                    let p = lambda * G * (level(r) - level(l));
                    let (high, low) = if level(r) > level(l) {
                        (h[r], h[l])
                    } else {
                        (h[l], h[r])
                    };
                    let end = (next.h[l] + next.h[r]) / 2.0;
                    next.w[d][face] = if end > 0.0 {
                        let braked = (m - theta.max(low) * p) / end;
                        let pushed = (m - theta.min(high) * p) / end;
                        if braked * p >= 0.0 {
                            braked
                        } else if pushed * p <= 0.0 {
                            pushed
                        } else {
                            0.0
                        }
                    } else {
                        0.0
                    };
                }
            }
        }
        let flows = self.gates.iter().zip(q).map(|(g, q)| g.n_a() * q);
        (next, flows.collect())
    }

    /// `share` of the start and the rest of `y`, on h, theta u and U.
    fn mean(&self, share: f64, start: &State, mut y: State) -> State {
        let blend = |a: f64, b: f64| share * a + (1.0 - share) * b;
        let h: Vec<f64> = start
            .h
            .iter()
            .zip(&y.h)
            .map(|(&a, &b)| blend(a, b))
            .collect();
        for d in 0..2 {
            let (nn, nt) = self.size(d);
            for j in 0..nt {
                for i in 1..nn {
                    let face = self.face(d, i, j);
                    let (l, r) = (self.cell(d, i - 1, j), self.cell(d, i, j));
                    let theta = |h: &[f64]| (h[l] + h[r]) / 2.0;
                    let momentum = blend(
                        theta(&start.h) * start.w[d][face],
                        theta(&y.h) * y.w[d][face],
                    );
                    let end = theta(&h);
                    y.w[d][face] = if end > 0.0 { momentum / end } else { 0.0 };
                }
            }
        }
        for (new, &old) in y.speeds.iter_mut().zip(&start.speeds) {
            *new = blend(old, *new);
        }
        y.h = h;
        y
    }

    /// Three passes of the same length, averaged as Shu and Osher do.
    pub fn step(&mut self, dt: f64) {
        let start = self.state.clone();
        let (one, a) = self.pass(&start, dt);
        let (y, b) = self.pass(&one, dt);
        let two = self.mean(0.75, &start, y);
        let (y, c) = self.pass(&two, dt);
        self.state = self.mean(1.0 / 3.0, &start, y);
        for (k, flow) in self.flows.iter_mut().enumerate() {
            *flow = (a[k] + b[k] + 4.0 * c[k]) / 6.0;
        }
    }
}

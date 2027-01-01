//! One explicit pass over the cells, faces and exchanges of a divided grid. All comes from the
//! start of the pass, except the water that each face moves at its end.

mod sides;

use super::exchanges::{Exchanges, Link, Pair};
use super::{GRAVITY, Mesh, Side, Sides, finite};
use crate::base::{entry_speed, inward, kept, larger, minmod, pos, pushed, smaller, wave};

/// Depths of the cells then of their ghosts, and speeds of the faces then of those beyond.
#[derive(Clone)]
pub(super) struct State {
    pub h: Vec<f64>,
    pub u: Vec<f64>,
}

/// Depth, momentum and unit discharge of each face, and discharge of each exchange.
pub(super) struct Duals {
    pub mass: Vec<f64>,
    pub momentum: Vec<f64>,
    pub flux: Vec<f64>,
    pub flows: Vec<f64>,
}

/// Share of an earlier state, whose duals are `duals`, in the average that ends a pass.
#[derive(Clone, Copy)]
pub(super) struct Mean<'a> {
    pub share: f64,
    pub state: &'a State,
    pub duals: &'a Duals,
}

impl Mean<'_> {
    #[inline(always)]
    fn of(&self, earlier: f64, new: f64) -> f64 {
        self.share * earlier + (1.0 - self.share) * new
    }
}

/// An imposed discharge.
struct Entry {
    face: usize,
    cell: usize,
    /// 1 when it enters towards the increasing coordinate, -1 otherwise.
    sign: f64,
    q: f64,
    speed: Option<f64>,
}

/// A face opposite to an imposed discharge, in the same cell.
struct Opposite {
    face: usize,
    /// Index of the discharge.
    entry: usize,
    /// Their exchange.
    pair: usize,
    /// Part of the discharge meant for this face, by its length, m3/s.
    brought: f64,
}

/// An imposed level: its ghost and what condition (C3) reads there.
struct Level {
    face: usize,
    ghost: usize,
    speed: f64,
    /// Inverse of the smallest side of the cell inside, m-1.
    size: f64,
}

pub(super) struct Kernel {
    pub mesh: Mesh,
    /// Conditions of the faces of the sides, in the order of the mesh, and of the starting cells.
    conditions: Vec<Side>,
    sides: Sides,
    /// Beds of the cells, then of their ghosts.
    bed: Vec<f64>,
    /// `g n^2` on each face, empty without friction.
    rough: Vec<f64>,
    /// Inverse of the area whose water a face carries, zero where the speed is imposed, m-2.
    thin: Vec<f64>,
    /// `g` times the length of a face over that area, zero without pressure.
    pull: Vec<f64>,
    /// Faces whose speed is imposed.
    fixed: Vec<usize>,
    entries: Vec<Entry>,
    opposites: Vec<Opposite>,
    levels: Vec<Level>,
    /// Inverse sizes of each cell, and the smallest.
    sizes: Vec<[f64; 3]>,
    wave: f64,
    /// Work on cells, on faces and on exchanges.
    gain: Vec<f64>,
    ended: Vec<f64>,
    fastest: Vec<[f64; 2]>,
    pub(super) change: Vec<f64>,
}

/// Value of `q` in `a` extended towards `b`, by half the smaller of two differences.
#[inline(always)]
fn extended(q: &[f64], a: u32, b: u32, behind: u32) -> f64 {
    let (own, next, last) = (q[a as usize], q[b as usize], q[behind as usize]);
    own + 0.5 * minmod(own - last, next - own)
}

/// Value carried by a flow between two places, taken where the water comes from.
#[inline(always)]
fn carried(q: &[f64], flow: f64, [a, b]: [u32; 2], behind: [u32; 2]) -> f64 {
    if flow > 0.0 {
        extended(q, a, b, behind[0])
    } else {
        extended(q, b, a, behind[1])
    }
}

/// Each pair with the range of its terms.
fn ranges(pairs: &[Pair]) -> impl Iterator<Item = (&Pair, std::ops::Range<usize>)> {
    let mut first = 0;
    pairs.iter().map(move |pair| {
        let last = pair.end as usize;
        (pair, std::mem::replace(&mut first, last)..last)
    })
}

#[inline(always)]
fn depth(link: &Link, h: &[f64]) -> f64 {
    let [a, b] = link.cells;
    link.shares[0] * h[a as usize] + link.shares[1] * h[b as usize]
}

impl Kernel {
    pub fn new(
        mut mesh: Mesh,
        mut bed: Vec<f64>,
        manning: &[f64],
        sides: &Sides,
    ) -> Result<Self, String> {
        let (cells, faces) = (mesh.cells().len(), mesh.faces().len());
        let mut thin: Vec<f64> = mesh.duals.iter().map(|area| 1.0 / area).collect();
        let mut pull: Vec<f64> = (mesh.links.iter().zip(&thin))
            .map(|(link, thin)| GRAVITY * link.length * thin)
            .collect();
        let (mut fixed, mut entries, mut levels) = (Vec::new(), Vec::new(), Vec::new());
        let mut opposites = Vec::new();
        let sizes: Vec<[f64; 3]> = (mesh.cells().iter())
            .map(|c| {
                let [x, y] = mesh.size(c);
                [1.0 / x, 1.0 / y, 1.0 / x.min(y)]
            })
            .collect();
        let conditions = sides::of_faces(&mesh, sides);
        for (k, (at, condition)) in mesh.sides().iter().zip(&conditions).enumerate() {
            let sign = inward(at.side);
            bed.push(bed[at.cell]);
            match *condition {
                Side::Level { speed, .. } => levels.push(Level {
                    face: at.face,
                    ghost: cells + k,
                    speed,
                    size: sizes[at.cell][2],
                }),
                Side::Free => pull[at.face] = 0.0,
                Side::Wall | Side::Discharge { .. } => {
                    (thin[at.face], pull[at.face]) = (0.0, 0.0);
                    fixed.push(at.face);
                }
            }
            if let Side::Discharge { q, speed } = *condition {
                opposites.extend(opposite(&mesh, at, entries.len(), q));
                entries.push(Entry {
                    face: at.face,
                    cell: at.cell,
                    sign,
                    q,
                    speed,
                });
            }
        }
        // A face without equation has no slope of its own, though its zero speed counts in those of
        // its neighbours.
        for pair in &mut mesh.exchanges.pairs {
            for n in 0..2 {
                if fixed.binary_search(&(pair.faces[n] as usize)).is_ok() {
                    pair.behind[n] = pair.faces[n];
                }
            }
        }
        let friction = manning.iter().any(|n| *n > 0.0);
        let rough = |link: &Link| {
            // A ghost has the friction of the cell inside.
            let [a, b] = link.cells.map(|k| k as usize);
            let [a, b] = [if a < cells { a } else { b }, if b < cells { b } else { a }];
            let mean = 0.5 * (manning[a] + manning[b]);
            GRAVITY * mean * mean
        };
        let grid = mesh.grid();
        let ghosts = cells + mesh.sides().len();
        let mut kernel = Self {
            rough: if friction {
                mesh.links.iter().map(rough).collect()
            } else {
                Vec::new()
            },
            bed,
            thin,
            pull,
            fixed,
            entries,
            opposites,
            levels,
            sizes,
            wave: wave([grid.nx, grid.ny], sides),
            conditions,
            sides: sides.clone(),
            gain: vec![0.0; ghosts],
            ended: vec![0.0; ghosts],
            fastest: vec![[0.0; 2]; ghosts],
            change: vec![0.0; faces + Exchanges::beyond(&mesh)],
            mesh,
        };
        for (k, condition) in kernel.conditions.iter().enumerate() {
            if let Side::Level { eta, .. } = *condition {
                kernel.ended[cells + k] = (eta - kernel.bed[cells + k]).max(0.0);
            }
        }
        Ok(kernel)
    }

    /// State with these depths and speeds, and with what the sides impose beyond them.
    pub fn state(&self, h: &[f64], speeds: &[f64]) -> State {
        let (cells, faces) = (self.mesh.cells().len(), self.mesh.faces().len());
        let mut state = State {
            h: self.ended.clone(),
            u: vec![0.0; self.change.len()],
        };
        state.h[..cells].copy_from_slice(h);
        for (k, link) in self.mesh.links.iter().enumerate() {
            if depth(link, &state.h) > 0.0 {
                state.u[k] = speeds[k];
            }
        }
        for face in &self.fixed {
            state.u[*face] = 0.0;
        }
        for level in &self.levels {
            let k = level.ghost - cells;
            let sign = inward(self.mesh.sides()[k].side);
            state.u[faces + k] = sign * level.speed;
        }
        state
    }

    pub fn duals(&self) -> Duals {
        let faces = vec![0.0; self.mesh.faces().len()];
        Duals {
            mass: faces.clone(),
            momentum: faces.clone(),
            flux: faces,
            flows: vec![0.0; self.mesh.exchanges.pairs.len()],
        }
    }

    /// Fill the duals of a state and give the largest step that it admits.
    pub fn prepare(&mut self, x: &State, q: &mut Duals) -> Result<f64, String> {
        for (k, link) in self.mesh.links.iter().enumerate() {
            let mass = depth(link, &x.h);
            let u = x.u[k];
            q.mass[k] = mass;
            q.momentum[k] = mass * u;
            q.flux[k] = carried(&x.h, u, link.cells, link.behind) * u;
        }
        for entry in &self.entries {
            let speed = entry_speed(entry.q, entry.speed, x.h[entry.cell]);
            q.flux[entry.face] = entry.sign * entry.q;
            q.momentum[entry.face] = entry.sign * speed * q.mass[entry.face];
        }
        let exchanges = &self.mesh.exchanges;
        for ((_, range), flow) in ranges(&exchanges.pairs).zip(&mut q.flows) {
            *flow = (exchanges.terms[range].iter())
                .map(|(face, weight)| weight * q.flux[*face as usize])
                .sum();
        }
        let limit = 1.0 / self.rate(x, q);
        finite(limit > 0.0).map(|()| limit)
    }

    /// Inverse of the largest step allowed by conditions (C1), (C2) and (C3).
    fn rate(&mut self, x: &State, q: &Duals) -> f64 {
        let out = &mut self.gain;
        out.fill(0.0);
        self.fastest.fill([0.0; 2]);
        for (k, (link, face)) in self.mesh.links.iter().zip(self.mesh.faces()).enumerate() {
            let [a, b] = link.cells.map(|k| k as usize);
            let (flow, speed) = (link.length * q.flux[k], x.u[k].abs());
            out[a] += pos(flow);
            out[b] += pos(-flow);
            for cell in [a, b] {
                let fastest = &mut self.fastest[cell][face.axis];
                *fastest = larger(*fastest, speed);
            }
        }
        let mut rate = 0.0;
        for (k, size) in self.sizes.iter().enumerate() {
            let h = x.h[k];
            if h > 0.0 {
                let [u, v] = self.fastest[k];
                let speed =
                    (u * size[0] + v * size[1]) + self.wave * (GRAVITY * h).sqrt() * size[2];
                rate = larger(rate, larger(out[k] / (self.mesh.areas[k] * h), speed));
            }
        }
        let out = &mut self.change;
        out.fill(0.0);
        for (pair, flow) in self.mesh.exchanges.pairs.iter().zip(&q.flows) {
            out[pair.faces[0] as usize] += pos(*flow);
            out[pair.faces[1] as usize] += pos(-flow);
        }
        for ((out, mass), thin) in out.iter().zip(&q.mass).zip(&self.thin) {
            // An extended speed can weigh 3/2 on its own face.
            rate = larger(
                rate,
                if *mass > 0.0 {
                    1.5 * out * thin / mass
                } else {
                    0.0
                },
            );
        }
        for entry in &self.entries {
            let speed = (2.0 * libm::cbrt(GRAVITY * entry.q)).max(entry.speed.unwrap_or(0.0).abs());
            rate = larger(rate, speed * self.sizes[entry.cell][2]);
        }
        for level in &self.levels {
            let h = x.h[level.ghost];
            if h > 0.0 {
                let speed = x.u[level.face].abs().max(level.speed.abs());
                rate = larger(
                    rate,
                    (speed + self.wave * (GRAVITY * h).sqrt()) * level.size,
                );
            }
        }
        rate
    }

    /// One pass of length `dt` from `x`, whose duals are `q`, averaged with an earlier state into
    /// `y`. Returns the lowest depth computed.
    pub fn pass(
        &mut self,
        x: &State,
        q: &Duals,
        dt: f64,
        mean: Mean<'_>,
        y: &mut State,
    ) -> Result<f64, String> {
        let lowest = self.water(x, q, dt, mean, y);
        finite(lowest.is_finite())?;
        self.transport(x, q);
        let rough = !self.rough.is_empty();
        let mut all_finite = true;
        for (k, link) in self.mesh.links.iter().enumerate() {
            let end = depth(link, &self.ended);
            let mut speed = 0.0;
            if end > 0.0 {
                let [a, b] = link.cells.map(|k| k as usize);
                let (left, right) = (x.h[a], x.h[b]);
                let p = dt * self.pull[k] * ((right + self.bed[b]) - (left + self.bed[a]));
                let (high, low) = if p > 0.0 {
                    (right, left)
                } else {
                    (left, right)
                };
                // The plain mean, whatever the sizes, keeps the balance of a shock on a flat bed.
                let middle = 0.5 * (left + right);
                let r = q.momentum[k] + dt * self.thin[k] * self.change[k];
                let force = pushed(r, p, larger(middle, low), smaller(middle, high));
                let drag = if rough {
                    dt * self.drag(x, q, k, end)
                } else {
                    0.0
                };
                speed = force / (end + drag);
            }
            // The average starts from the depths kept by the pass, and drops its own afterwards.
            let [a, b] = link.cells.map(|k| k as usize);
            let (left, right) = (kept(self.ended[a]), kept(self.ended[b]));
            let ended = link.shares[0] * left + link.shares[1] * right;
            let momentum = mean.of(mean.duals.momentum[k], ended * speed);
            let left = mean.of(mean.state.h[a], left);
            let right = mean.of(mean.state.h[b], right);
            let wet = kept(left) > 0.0 || kept(right) > 0.0;
            y.u[k] = if wet {
                momentum / (link.shares[0] * left + link.shares[1] * right)
            } else {
                0.0
            };
            all_finite &= y.u[k].is_finite();
        }
        for face in &self.fixed {
            y.u[*face] = 0.0;
        }
        finite(all_finite).map(|()| lowest)
    }

    /// New depths. Returns the lowest one, before any is written as zero, or NaN.
    fn water(&mut self, x: &State, q: &Duals, dt: f64, mean: Mean<'_>, y: &mut State) -> f64 {
        self.gain.fill(0.0);
        for (link, flux) in self.mesh.links.iter().zip(&q.flux) {
            let flow = link.length * flux;
            self.gain[link.cells[0] as usize] -= flow;
            self.gain[link.cells[1] as usize] += flow;
        }
        let (mut lowest, mut sound) = (f64::INFINITY, true);
        for (k, area) in self.mesh.areas.iter().enumerate() {
            let ended = x.h[k] + dt * self.gain[k] / area;
            let h = mean.of(mean.state.h[k], kept(ended));
            lowest = smaller(lowest, smaller(ended, h));
            sound &= ended.is_finite() && h.is_finite();
            self.ended[k] = ended;
            y.h[k] = kept(h);
        }
        if sound { lowest } else { f64::NAN }
    }

    /// Momentum gained by each face from its exchanges, per unit time.
    fn transport(&mut self, x: &State, q: &Duals) {
        let pairs = &self.mesh.exchanges.pairs;
        self.change.fill(0.0);
        for (pair, flow) in pairs.iter().zip(&q.flows) {
            let moved = flow * carried(&x.u, *flow, pair.faces, pair.behind);
            self.change[pair.faces[0] as usize] -= moved;
            self.change[pair.faces[1] as usize] += moved;
        }
        // Water entering at an imposed discharge has its own speed. The loop above counted it as zero.
        for to in &self.opposites {
            let (entry, pair) = (&self.entries[to.entry], &pairs[to.pair]);
            let flow = q.flows[to.pair];
            let inner = if pair.faces[1] as usize == to.face {
                flow
            } else {
                -flow
            };
            if inner > 0.0 {
                let share = if inner > to.brought {
                    to.brought / inner
                } else {
                    1.0
                };
                let speed = entry_speed(entry.q, entry.speed, x.h[entry.cell]) * share.sqrt();
                self.change[to.face] += inner * entry.sign * speed;
            }
        }
    }

    /// Friction on a face of depth `end`, per unit time.
    #[inline(always)]
    fn drag(&self, x: &State, q: &Duals, k: usize, end: f64) -> f64 {
        let exchanges = &self.mesh.exchanges;
        let first = if k == 0 {
            0
        } else {
            exchanges.across_ends[k - 1] as usize
        };
        let (mut momentum, mut weight) = (0.0, 0.0);
        for (face, length) in &exchanges.across[first..exchanges.across_ends[k] as usize] {
            momentum += length * q.momentum[*face as usize];
            weight += length * q.mass[*face as usize];
        }
        let across = if weight > 0.0 { momentum / weight } else { 0.0 };
        let own = x.u[k];
        self.rough[k] * (own * own + across * across).sqrt() / libm::cbrt(end)
    }

    /// Discharge entering through the sides, m3/s.
    pub fn entering(&self, fluxes: &[f64]) -> f64 {
        (self.mesh.sides().iter())
            .map(|at| {
                let sign = inward(at.side);
                sign * self.mesh.links[at.face].length * fluxes[at.face]
            })
            .sum()
    }
}

/// Faces opposite to an imposed discharge `q`, the one numbered `entry`.
fn opposite(mesh: &Mesh, at: &super::SideFace, entry: usize, q: f64) -> Vec<Opposite> {
    (mesh.around(at.cell, at.side / 2).iter())
        .filter(|seen| seen.face != at.face)
        .filter_map(|seen| {
            let pair = [at.face.min(seen.face), at.face.max(seen.face)].map(|k| k as u32);
            let pairs = &mesh.exchanges.pairs;
            Some(Opposite {
                face: seen.face,
                entry,
                pair: pairs.binary_search_by_key(&pair, |p| p.faces).ok()?,
                brought: q * mesh.links[seen.face].length,
            })
        })
        .collect()
}

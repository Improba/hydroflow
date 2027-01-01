//! One explicit pass over the cells, faces and exchanges of a divided grid. All comes from the
//! start of the pass, except the water that each face moves at its end.

mod momentum;
mod sides;

use super::exchanges::{Exchanges, Link};
use super::runs::{self, Faces, Flows};
use super::{GRAVITY, Mesh, Side, Sides, finite};
use crate::base::{
    Beyond, River, half_mass, inward, kept, larger, minmod, pos, pushed, smaller, wave,
};
use sides::{Entry, Opposite, Weight};

/// Depths of the cells then of their ghosts, and speeds of the faces then of those beyond.
#[derive(Clone)]
pub(super) struct State {
    pub h: Vec<f64>,
    pub u: Vec<f64>,
}

/// Depth, momentum and unit discharge of each face of a state, and what they bring per unit time.
pub(super) struct Duals {
    pub mass: Vec<f64>,
    pub momentum: Vec<f64>,
    pub flux: Vec<f64>,
    /// Water gained by each cell.
    pub gain: Vec<f64>,
    /// Momentum gained by each face from its exchanges.
    pub change: Vec<f64>,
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

/// An imposed level: its ghost and what condition (C3) reads there.
struct Level {
    face: usize,
    ghost: usize,
    beyond: Beyond,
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
    weights: Vec<Weight>,
    rivers: Vec<River>,
    levels: Vec<Level>,
    /// Inverse sizes of each cell, and the smallest.
    sizes: Vec<[f64; 3]>,
    wave: f64,
    /// Work on cells: water going out per unit time, depths after a pass and largest speeds.
    emptied: Vec<f64>,
    ended: Vec<f64>,
    fastest: [Vec<f64>; 2],
    /// Work on faces: water going out per unit time.
    pub(super) left: Vec<f64>,
    /// Discharge of each exchange, in the order of their runs.
    pub(super) flows: Vec<f64>,
    /// Work on one run.
    work: [Vec<f64>; 2],
    pub(super) runs: (Vec<Faces>, Vec<Flows>),
}

/// Value carried by a flow between two places: that of the place where the water comes from,
/// extended towards the other by half the smaller of two differences.
#[inline(always)]
fn carried(flow: f64, [a, b]: [f64; 2], behind: [f64; 2]) -> f64 {
    // Both are computed: the processor then treats several places at once.
    let from_a = a + 0.5 * minmod(a - behind[0], b - a);
    let from_b = b + 0.5 * minmod(b - behind[1], a - b);
    if flow > 0.0 { from_a } else { from_b }
}

/// Values of a run in each of two places.
#[inline(always)]
fn both(q: &[f64], places: [usize; 2], count: usize) -> [&[f64]; 2] {
    places.map(|k| &q[k..k + count])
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
        let (mut opposites, mut weights) = (Vec::new(), Vec::new());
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
                Side::Level { .. } => levels.push(Level {
                    face: at.face,
                    ghost: cells + k,
                    beyond: Beyond::default(),
                    size: sizes[at.cell][2],
                }),
                Side::Free => pull[at.face] = 0.0,
                Side::Normal { slope } => {
                    pull[at.face] = 0.0;
                    weights.push(Weight::new(at, slope, thin[at.face]));
                }
                Side::Wall | Side::Discharge { .. } | Side::River { .. } => {
                    (thin[at.face], pull[at.face]) = (0.0, 0.0);
                    fixed.push(at.face);
                }
            }
            if let Some(water) = condition.entering(0.0) {
                opposites.extend(sides::opposite(&mesh, at, entries.len(), water.q));
                entries.push(Entry {
                    face: at.face,
                    cell: at.cell,
                    sign,
                    water,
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
        let beyond = faces + Exchanges::beyond(&mesh);
        let of_faces = runs::faces(&mesh);
        let (of_flows, places) = runs::exchanges(&mesh, beyond);
        for to in &mut opposites {
            to.pair = places[to.pair];
        }
        let longest = (of_faces.iter().map(|run| run.count))
            .chain(of_flows.iter().map(|run| run.count))
            .max()
            .unwrap_or(0);
        let rivers = sides::rivers(&mesh, &conditions, &bed, manning)?;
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
            weights,
            rivers,
            levels,
            sizes,
            wave: wave([grid.nx, grid.ny], sides),
            conditions,
            sides: sides.clone(),
            emptied: vec![0.0; ghosts],
            ended: vec![0.0; ghosts],
            fastest: [vec![0.0; ghosts], vec![0.0; ghosts]],
            left: vec![0.0; beyond],
            flows: vec![0.0; places.len()],
            work: [vec![0.0; longest], vec![0.0; longest]],
            runs: (of_faces, of_flows),
            mesh,
        };
        for (k, condition) in kernel.conditions.iter().enumerate() {
            if condition.drains() && friction {
                kernel.rough[kernel.mesh.sides()[k].face] *= half_mass();
            }
        }
        kernel.set_values(0.0)?;
        Ok(kernel)
    }

    /// State with these depths and speeds, and with what the sides impose beyond them.
    pub fn state(&self, h: &[f64], speeds: &[f64]) -> State {
        let (cells, faces) = (self.mesh.cells().len(), self.mesh.faces().len());
        let mut state = State {
            h: self.ended.clone(),
            u: vec![0.0; self.left.len()],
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
            state.u[faces + k] = sign * level.beyond.speed;
        }
        state
    }

    pub fn duals(&self) -> Duals {
        let faces = vec![0.0; self.mesh.faces().len()];
        Duals {
            mass: faces.clone(),
            momentum: faces.clone(),
            flux: faces,
            gain: vec![0.0; self.ended.len()],
            change: vec![0.0; self.left.len()],
        }
    }

    /// Fill the duals of a state and give the largest step that it admits.
    pub fn prepare(&mut self, x: &State, q: &mut Duals) -> Result<f64, String> {
        for run in &self.runs.0 {
            let own = run.first..run.first + run.count;
            let [left, right] = both(&x.h, run.cells, run.count);
            let [before, after] = both(&x.h, run.behind, run.count);
            let u = &x.u[own.clone()];
            let mass = &mut q.mass[own.clone()];
            let momentum = &mut q.momentum[own.clone()];
            let flux = &mut q.flux[own];
            for n in 0..run.count {
                mass[n] = run.shares[0] * left[n] + run.shares[1] * right[n];
                momentum[n] = mass[n] * u[n];
                flux[n] = carried(u[n], [left[n], right[n]], [before[n], after[n]]) * u[n];
            }
        }
        for entry in &self.entries {
            let speed = entry.water.speed_into(x.h[entry.cell]);
            q.flux[entry.face] = entry.sign * entry.water.q;
            q.momentum[entry.face] = entry.sign * speed * q.mass[entry.face];
        }
        self.exchange(x, q);
        let limit = 1.0 / self.rate(x, q);
        finite(limit > 0.0).map(|()| limit)
    }

    /// Inverse of the largest step allowed by conditions (C1), (C2) and (C3).
    fn rate(&mut self, x: &State, q: &mut Duals) -> f64 {
        let out = &mut self.emptied;
        out.fill(0.0);
        q.gain.fill(0.0);
        for fastest in &mut self.fastest {
            fastest.fill(0.0);
        }
        let flows = &mut self.work[0];
        for run in &self.runs.0 {
            let own = run.first..run.first + run.count;
            let flows = &mut flows[..run.count];
            for (flow, flux) in flows.iter_mut().zip(&q.flux[own.clone()]) {
                *flow = run.length * flux;
            }
            // A cell between two faces of the run is after the first of them: add in this order.
            for (cell, sign) in [(run.cells[1], 1.0), (run.cells[0], -1.0)] {
                let cells = cell..cell + run.count;
                let gain = &mut q.gain[cells.clone()];
                let out = &mut out[cells.clone()];
                let fastest = &mut self.fastest[run.axis][cells];
                let speeds = &x.u[own.clone()];
                for n in 0..run.count {
                    gain[n] += sign * flows[n];
                    out[n] += pos(-sign * flows[n]);
                    fastest[n] = larger(fastest[n], speeds[n].abs());
                }
            }
        }
        let mut rate = 0.0;
        for (k, size) in self.sizes.iter().enumerate() {
            let h = x.h[k];
            if h > 0.0 {
                let [u, v] = [self.fastest[0][k], self.fastest[1][k]];
                let speed =
                    (u * size[0] + v * size[1]) + self.wave * (GRAVITY * h).sqrt() * size[2];
                rate = larger(rate, larger(out[k] / (self.mesh.areas[k] * h), speed));
            }
        }
        for ((out, mass), thin) in self.left.iter().zip(&q.mass).zip(&self.thin) {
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
            rate = larger(rate, entry.water.rate() * self.sizes[entry.cell][2]);
        }
        for level in &self.levels {
            let h = level.beyond.most;
            if h > 0.0 {
                let speed = x.u[level.face].abs().max(level.beyond.speed.abs());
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
        let out = &mut y.u[..q.mass.len()];
        out.fill(0.0);
        if !self.rough.is_empty() {
            self.drag(x, q, dt, out);
        }
        let mut all_finite = true;
        for run in &self.runs.0 {
            let own = run.first..run.first + run.count;
            let [left, right] = both(&x.h, run.cells, run.count);
            let [left_bed, right_bed] = both(&self.bed, run.cells, run.count);
            let [left_end, right_end] = both(&self.ended, run.cells, run.count);
            let [left_earlier, right_earlier] = both(&mean.state.h, run.cells, run.count);
            let earlier = &mean.duals.momentum[own.clone()];
            let (pull, thin) = (&self.pull[own.clone()], &self.thin[own.clone()]);
            let (momentum, change) = (&q.momentum[own.clone()], &q.change[own.clone()]);
            let out = &mut out[own];
            let depth = |left: f64, right: f64| run.shares[0] * left + run.shares[1] * right;
            for n in 0..run.count {
                let p = dt * pull[n] * ((right[n] + right_bed[n]) - (left[n] + left_bed[n]));
                let (high, low) = if p > 0.0 {
                    (right[n], left[n])
                } else {
                    (left[n], right[n])
                };
                // The plain mean, whatever the sizes, keeps the balance of a shock on a flat bed.
                let middle = 0.5 * (left[n] + right[n]);
                let r = momentum[n] + dt * thin[n] * change[n];
                let force = pushed(r, p, larger(middle, low), smaller(middle, high));
                let end = depth(left_end[n], right_end[n]);
                let speed = if end > 0.0 {
                    force / (end + out[n])
                } else {
                    0.0
                };
                // The average starts from the depths kept by the pass, and drops its own afterwards.
                let (a, b) = (kept(left_end[n]), kept(right_end[n]));
                let momentum = mean.of(earlier[n], depth(a, b) * speed);
                let (a, b) = (mean.of(left_earlier[n], a), mean.of(right_earlier[n], b));
                // Depths are positive: one of them is enough.
                out[n] = if larger(kept(a), kept(b)) > 0.0 {
                    momentum / depth(a, b)
                } else {
                    0.0
                };
            }
            all_finite &= out.iter().all(|u| u.is_finite());
        }
        for face in &self.fixed {
            y.u[*face] = 0.0;
        }
        finite(all_finite).map(|()| lowest)
    }

    /// New depths. Returns the lowest one, before any is written as zero, or NaN.
    fn water(&mut self, x: &State, q: &Duals, dt: f64, mean: Mean<'_>, y: &mut State) -> f64 {
        let (mut lowest, mut sound) = (f64::INFINITY, true);
        for (k, area) in self.mesh.areas.iter().enumerate() {
            let ended = x.h[k] + dt * q.gain[k] / area;
            let h = mean.of(mean.state.h[k], kept(ended));
            lowest = smaller(lowest, smaller(ended, h));
            sound &= ended.is_finite() && h.is_finite();
            self.ended[k] = ended;
            y.h[k] = kept(h);
        }
        if sound { lowest } else { f64::NAN }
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

//! Law of the openings, and what their faces show to the ordinary scheme.
//!
//! The unknown of an opening is the speed `U` in the cell that its water leaves, positive towards
//! the increasing index. Its face has neither mass nor equation: it gives its discharge, and its
//! neighbours see it move at the speed of the jet.

use super::frame::{Duals, Frame, G, State};
use super::openings::{Gap, Openings};
use super::pass::{Faces, Mean, larger, minmod, pos, smaller};
use super::{SPEEDS, Side, slot};

/// One direction of an opening at the start of a pass. Closed by default.
#[derive(Clone, Copy, Default)]
struct Branch {
    open: bool,
    /// Work available per unit mass, m2/s2.
    drive: f64,
    /// Square of the ratio between the depth of the cell and that of the section.
    ratio: f64,
}

/// State of the openings at the start of a pass.
pub(super) struct Jets {
    /// Signed discharge of each opening per unit of projected width, m2/s.
    pub flows: Vec<f64>,
    branches: Vec<[Branch; 2]>,
    /// Sums of `|q|` times the speed of the jet, and of `|q|`, on each face.
    sums: Vec<[f64; 2]>,
}

impl Jets {
    pub fn new(openings: &Openings) -> Self {
        Self {
            flows: vec![0.0; openings.gaps.len()],
            branches: vec![Default::default(); openings.gaps.len()],
            sums: vec![[0.0; 2]; openings.faces.len()],
        }
    }
}

/// Water of a cell seen from an opening: depth, and level above the bottom of the opening.
#[derive(Clone, Copy)]
struct Water {
    h: f64,
    level: f64,
}

impl Gap {
    fn water(&self, x: &State) -> [Water; 2] {
        [0, 1].map(|n| Water {
            h: x.h[self.cells[n]],
            level: (x.h[self.cells[n]] + self.beds[n]) - self.bottom,
        })
    }

    /// Speed at which the water of cell `n` comes towards the opening.
    fn approach(&self, n: usize, h: f64, x: &State, q: &[f64], entries: &[f64; 4]) -> f64 {
        let carried = |k: usize| {
            let near = &self.near[n][k];
            let limit = near
                .entry
                .map_or(x.u[near.speed].abs(), |side| entries[side]);
            let speed = q[near.flux] / h;
            smaller(speed.abs(), limit).copysign(speed)
        };
        let mut speed = self.along * carried(0);
        if self.across != 0.0 {
            speed += self.across * (0.5 * (carried(1) + carried(2)));
        }
        pos(if n == 0 { speed } else { -speed })
    }

    /// Flow from `from`, which arrives at speed `arriving`, to a cell at level `beyond`. Gives the
    /// speed of the jet when that flow exists, at speed `u` in the cell.
    fn law(&self, from: Water, beyond: f64, work: f64, arriving: f64, u: f64) -> (Branch, f64) {
        let Water { h, level } = from;
        if !(level > 0.0 && h > 0.0) {
            return (Branch::default(), 0.0);
        }
        let head = pos(level + work / G);
        let surface = larger(beyond, smaller(2.0 / 3.0 * head, self.height));
        let depth = smaller(surface, self.height);
        if depth <= 0.0 {
            return (Branch::default(), 0.0);
        }
        let free = G * (level - surface) + work;
        let ratio = (h / depth) * (h / depth);
        let square = arriving * arriving;
        let c2 = self.coefficient * self.coefficient;
        let torrent = square > G * h && ratio * square <= 2.0 * c2 * pos(free);
        let drive = if torrent {
            smaller(free, 0.5 * ratio * square / c2)
        } else {
            free
        };
        let mut jet = 0.0;
        if u > 0.0 {
            let (depth, free) = if torrent {
                let depth = shallow_root(head, h * arriving / self.coefficient);
                (depth, G * (level - depth) + work)
            } else {
                (depth, free)
            };
            jet = smaller(u * h / depth, larger(u, (2.0 * pos(free)).sqrt()));
        }
        let open = true;
        (Branch { open, drive, ratio }, jet)
    }
}

/// Supercritical root `y` of `y + q^2 / (2 g y^2) = head`, in a form exact for thin sheets.
fn shallow_root(head: f64, q: f64) -> f64 {
    let speed = q / head;
    let x = smaller(speed * speed / (2.0 * G * head), 4.0 / 27.0);
    let angle = 2.0 / 3.0 * libm::asin(smaller((6.75 * x).sqrt(), 1.0));
    let half = libm::sin(0.5 * angle);
    head / 3.0 * (2.0 * half * half + 3.0_f64.sqrt() * libm::sin(angle))
}

impl Openings {
    /// Discharges and laws of the openings, once the ordinary duals are known. The faces of the
    /// openings then hold the speeds that the step limit must see.
    pub fn open(&self, frame: &Frame, x: &mut State, q: &mut Duals) {
        if self.gaps.is_empty() {
            return;
        }
        for flat in &self.flats {
            let u = x.u[flat.speed];
            if flat.sign * u > 0.0 {
                q.data[flat.flux] = x.h[flat.cell] * u;
            }
        }
        for face in &self.faces {
            q.data[face.mass] = 0.0;
            q.data[face.flux] = 0.0;
            x.u[face.speed] = 0.0;
        }
        // Until the laws are known, each face holds its largest section speed without approach.
        for (k, gap) in self.gaps.iter().enumerate() {
            let u = x.openings[k];
            let waters = gap.water(x);
            let (from, beyond) = if u > 0.0 {
                (waters[0], waters[1])
            } else {
                (waters[1], waters[0])
            };
            q.jets.flows[k] = 0.0;
            if u != 0.0 && from.level > 0.0 && gap.height > 0.0 {
                let face = &self.faces[gap.face];
                q.jets.flows[k] = gap.coefficient * from.h * u;
                q.data[face.flux] += gap.along * q.jets.flows[k];
                let surface = larger(beyond.level, 2.0 / 3.0 * from.level);
                let speed = u.abs() * from.h / smaller(surface, gap.height);
                x.u[face.speed] = larger(x.u[face.speed], gap.along * speed);
            }
        }
        let entries = frame.sides.map(|side| match side {
            Side::Discharge { q, speed } => speed.map_or_else(|| libm::cbrt(G * q), f64::abs),
            _ => 0.0,
        });
        q.jets.sums.fill([0.0; 2]);
        for (k, gap) in self.gaps.iter().enumerate() {
            q.jets.branches[k] = Default::default();
            let [left, right] = gap.water(x);
            if gap.height <= 0.0 || (left.level <= 0.0 && right.level <= 0.0) {
                continue;
            }
            let arriving = |n: usize, water: Water| {
                if water.level > 0.0 {
                    gap.approach(n, water.h, x, &q.data, &entries)
                } else {
                    0.0
                }
            };
            let (a, b) = (arriving(0, left), arriving(1, right));
            let work = 0.5 * (a * a - b * b);
            let u = x.openings[k];
            let (rising, ahead) = gap.law(left, right.level, work, a, u);
            let (falling, behind) = gap.law(right, left.level, -work, b, -u);
            q.jets.branches[k] = [rising, falling];
            let weight = q.jets.flows[k].abs();
            let sums = &mut q.jets.sums[gap.face];
            sums[0] += gap.along * weight * (ahead - behind);
            sums[1] += weight;
        }
        for face in &self.faces {
            x.u[face.speed] = 0.0;
        }
        for (gap, u) in self.gaps.iter().zip(&x.openings) {
            let speed = &mut x.u[self.faces[gap.face].speed];
            *speed = larger(*speed, u.abs());
        }
    }

    /// Condition (C3) in the cells where wide openings make the waves faster.
    pub fn rate(&self, frame: &Frame, x: &State, wave: f64) -> f64 {
        let mut rate = 0.0;
        for &(p, factor) in &self.wide {
            if x.h[p] > 0.0 {
                let speed = [0, 1].map(|d| {
                    let at = |p: usize| x.u[slot(frame.w, SPEEDS, d, p)].abs();
                    larger(at(p), at(p - frame.stride(d)))
                });
                let wave = wave * (G * x.h[p] * factor).sqrt();
                rate = larger(rate, speed[0] + speed[1] + wave);
            }
        }
        rate
    }

    /// Replace the speeds seen by the step limit with those of the jets.
    pub fn carry(&self, x: &mut State, q: &mut Duals) {
        for (face, [carried, weight]) in self.faces.iter().zip(&q.jets.sums) {
            x.u[face.speed] = if *weight > 0.0 { carried / weight } else { 0.0 };
        }
        for slope in &self.slopes {
            let [before, own, after] = [
                slope.speed - slope.step,
                slope.speed,
                slope.speed + slope.step,
            ]
            .map(|p| x.u[p]);
            q.data[slope.to] = slope.half * minmod(own - before, after - own);
        }
    }

    /// Speeds of the openings after a pass from `x` to `y`, `lam` being its length over the cell
    /// size. Returns whether every one is finite.
    pub fn close(&self, x: &State, q: &Duals, lam: f64, mean: Mean<'_>, y: &mut State) -> bool {
        for (k, [up, down]) in q.jets.branches.iter().enumerate() {
            let u = x.openings[k];
            let (rising, falling) = (u + lam * up.drive, u - lam * down.drive);
            let speed = if up.open && rising > 0.0 {
                braked(rising, lam * up.ratio)
            } else if down.open && falling < 0.0 {
                braked(falling, lam * down.ratio)
            } else {
                0.0
            };
            y.openings[k] = mean.of(mean.state.openings[k], speed);
        }
        y.openings.iter().all(|u| u.is_finite())
    }

    /// Kinetic energy of the columns of water that the openings move, without the `dx` factor.
    pub fn energy(&self, x: &State) -> f64 {
        let column = |(gap, u): (&Gap, &f64)| {
            let h = x.h[gap.cells[usize::from(*u <= 0.0)]];
            0.5 * gap.along * gap.coefficient * h * u * u
        };
        self.gaps.iter().zip(&x.openings).map(column).sum()
    }
}

impl Faces<'_> {
    /// Compute again the speeds beside openings whose jet is mixed. `out` holds those of the
    /// ordinary scheme.
    pub fn mend(
        &self,
        x: &State,
        q: &Duals,
        ended: &[f64],
        dt: f64,
        mean: Mean<'_>,
        out: &mut [f64],
    ) {
        let openings = &self.frame.openings;
        let Some(lines) = openings.lines.get(self.j) else {
            return;
        };
        let line = &lines[self.d];
        for beside in &openings.beside[line.beside.clone()] {
            // A jet keeps its momentum when water from elsewhere joins it in the cell.
            let share = |jet: Option<usize>, sign: f64| {
                let Some(jet) = jet else { return 1.0 };
                let cell = 0.5 * (q.data[jet] + q.data[beside.flux]);
                if sign * cell > 0.0 && q.data[jet].abs() < cell.abs() {
                    (q.data[jet] / cell).abs().sqrt()
                } else {
                    1.0
                }
            };
            let jets = [share(beside.jets[0], 1.0), share(beside.jets[1], -1.0)];
            let i = beside.column;
            if jets != [1.0; 2] && self.columns.contains(&i) {
                let columns = i..i + 1;
                let face = Faces {
                    columns,
                    jets,
                    ..*self
                };
                let speed = &mut out[i - self.columns.start..][..1];
                speed[0] = 0.0;
                face.drag(x, q, ended, dt, speed);
                face.speeds::<true>(x, q, ended, dt / self.frame.dx, mean, speed);
            }
        }
        for face in &openings.faces[line.faces.clone()] {
            if self.columns.contains(&face.column) {
                out[face.column - self.columns.start] = 0.0;
            }
        }
    }
}

/// Root of `u + ratio * u * |u| / 2 = r`.
fn braked(r: f64, ratio: f64) -> f64 {
    2.0 * r / (1.0 + (1.0 + 2.0 * ratio * r.abs()).sqrt())
}

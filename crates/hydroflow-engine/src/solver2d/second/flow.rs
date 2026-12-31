//! Second-order shallow-water balances (sheet §1): limited linear profiles,
//! hydrostatic reconstruction and HLLC fluxes with dry-front speeds. In thin
//! water the profile is flat and only the level follows a smooth bed.
//! The fourth value of a row is the vertical momentum, carried as a tracer.

use super::profile::inner;
use hydroflow_model::hydraulic::Boundary;

use super::{
    super::{
        flux::Flux,
        reconstruction::minmod,
        state::{Axis, Cell, Grid},
    },
    parallel::Team,
    spans::{Span, around, fed, join, merge, widen},
};
use crate::Real;

/// Depth, two horizontal momenta and vertical momentum, per unit area.
pub(super) type Row = [Real; 4];
/// Depth, water level, velocities east and north, mean vertical velocity.
pub(super) type Point = [Real; 5];
/// Water beside a face. With a flat profile it stands at the centre of its cell,
/// and `rise` is that of a smooth bed from there to the face.
#[derive(Clone, Copy)]
struct Side {
    at: Point,
    rise: Real,
    flat: bool,
}
/// Mass, normal momentum seen from the low and high cells, tangential
/// and vertical momentum.
type Face = [Real; 5];

const AXES: [Axis; 2] = [Axis::X, Axis::Y];

pub(super) struct Flow {
    points: Vec<Point>,
    slopes: Vec<[Option<Point>; 2]>,
    /// Half the limited bed difference across each cell, on both axes.
    rise: Vec<[Real; 2]>,
    faces: [Vec<Face>; 2],
    /// Wet columns of each row, and the columns last written to points.
    wet: Vec<Span>,
    written: Vec<Span>,
    /// Columns whose water can change.
    pub active: Vec<Span>,
    /// Columns that water can enter from a side even when all is dry.
    fed: Vec<Span>,
    /// Profiles are flat below this depth.
    thin: Real,
    seams: bool,
}

impl Flow {
    pub fn new(grid: &Grid, thin: Real) -> Self {
        let n = grid.bed.len();
        let seams = AXES
            .iter()
            .any(|&axis| matches!(grid.sides(axis)[1], Boundary::Periodic { .. }));
        Self {
            points: grid.bed.iter().map(|&b| [0.0, b, 0.0, 0.0, 0.0]).collect(),
            slopes: vec![[None; 2]; n],
            rise: (0..n)
                .map(|c| AXES.map(|axis| bed_rise(grid, c, axis)))
                .collect(),
            faces: [vec![[0.0; 5]; n + grid.ny], vec![[0.0; 5]; n + grid.nx]],
            wet: vec![0..0; grid.ny],
            written: vec![0..0; grid.ny],
            active: vec![0..0; grid.ny],
            fed: fed(grid),
            thin,
            seams,
        }
    }

    /// Velocities, then limited slopes. Must precede the open faces.
    pub fn reconstruct(&mut self, grid: &Grid, state: &[Row], held: &[Span], team: Team) {
        let (nx, ny) = (grid.nx, grid.ny);
        self.wet = team.collect(ny, |j| {
            let water = |&i: &usize| state[j * nx + i][0] > 0.0;
            match held[j].clone().find(water) {
                Some(first) => first..held[j].clone().rfind(water).unwrap_or(first) + 1,
                None => 0..0,
            }
        });
        let spans = merge(&self.wet, &self.written);
        team.chunks(&mut self.points, nx, |j, points| {
            for i in spans[j].clone() {
                let c = j * nx + i;
                let [h, qx, qy, qw] = state[c];
                points[i] = if h > grid.dry_depth {
                    [h, h + grid.bed[c], qx / h, qy / h, qw / h]
                } else {
                    [h, h + grid.bed[c], 0.0, 0.0, 0.0]
                };
            }
        });
        self.written.clone_from(&self.wet);
        self.active = (0..ny)
            .map(|j| {
                if self.seams {
                    0..nx
                } else {
                    let reach = around(&self.wet, j, widen(&self.wet[j], nx));
                    join(&reach, &self.fed[j])
                }
            })
            .collect();
        let (points, active, thin) = (&self.points, &self.active, self.thin);
        team.chunks(&mut self.slopes, nx, |j, slopes| {
            let span = around(active, j, widen(&active[j], nx));
            let mut edges = 0..0;
            if j > 0 && j + 1 < ny {
                edges = span.start.max(1)..span.end.min(nx.saturating_sub(1));
                let row = |j: usize| &points[j * nx..(j + 1) * nx];
                let (south, here, north) = (row(j - 1), row(j), row(j + 1));
                for i in edges.clone() {
                    let p = &here[i];
                    slopes[i] = if p[0] < thin {
                        [None; 2]
                    } else {
                        [
                            inner(p, &here[i - 1], &here[i + 1], thin),
                            inner(p, &south[i], &north[i], thin),
                        ]
                    };
                }
            }
            for i in span.filter(|i| !edges.contains(i)) {
                let c = j * nx + i;
                slopes[i] = if points[c][0] < thin {
                    [None; 2]
                } else {
                    AXES.map(|axis| slope(grid, points, c, axis, thin))
                };
            }
        });
    }

    /// Water beside an open face, with the rise that pushes on its cell.
    pub fn open_face(&self, grid: &Grid, i: usize, axis: Axis, high: bool) -> (Cell, Real) {
        let p = self.points[i];
        let cell = Cell {
            h: p[0],
            qx: p[0] * p[2],
            qy: p[0] * p[3],
        };
        (cell, self.edge_rise(grid, i, axis, high))
    }

    /// Rise of the water over the last half cell, no more than its bed. The
    /// face behind the cell already pushes with a part of the level difference.
    fn edge_rise(&self, grid: &Grid, i: usize, axis: Axis, high: bool) -> Real {
        let (_, len, stride) = grid.line(i, axis);
        if len == 1 {
            return 0.0;
        }
        let side = self.side(i, axis, high);
        let inward = if high { i - stride } else { i + stride };
        // A dry bank has no water level to compare with.
        if self.points[inward][0] <= grid.dry_depth {
            return 0.0;
        }
        let behind = self.side(inward, axis, high);
        let whole = side.at[1] - self.points[inward][1];
        let share = if behind.flat { 0.5 } else { 1.0 };
        let pushed = minmod(side.rise, share * (side.at[1] - behind.at[1]));
        let dz = grid.bed[inward] - grid.bed[i];
        reach(side.at[0], self.points[inward][0], dz) * minmod(side.rise, whole - pushed)
    }

    /// Vertical momentum crosses an open side with the velocity of its cell.
    pub fn store_open(&mut self, grid: &Grid, axis: Axis, face: usize, flow: Flux) {
        let nx = grid.nx;
        let cell = match axis {
            Axis::X => face / (nx + 1) * nx + (face % (nx + 1)).min(nx - 1),
            Axis::Y => (face / nx).min(grid.ny - 1) * nx + face % nx,
        };
        let vertical = flow.mass * self.points[cell][4];
        // The pressure of the face profile, turned to the cell's own depth.
        self.faces[axis as usize][face] = [
            flow.mass,
            flow.normal_left,
            flow.normal_right,
            flow.tangent,
            vertical,
        ];
    }

    #[inline(always)]
    fn side(&self, i: usize, axis: Axis, high: bool) -> Side {
        let mut at = self.points[i];
        let sign = if high { 1.0 } else { -1.0 };
        match &self.slopes[i][axis as usize] {
            Some(s) => {
                for k in 0..5 {
                    at[k] += 0.5 * sign * s[k];
                }
                Side {
                    at,
                    rise: 0.0,
                    flat: false,
                }
            }
            None => Side {
                at,
                rise: sign * self.rise[i][axis as usize],
                flat: true,
            },
        }
    }

    /// Fluxes at all other faces. Returns the fastest signals on each axis.
    pub fn sweep(&mut self, grid: &Grid, team: Team) -> Result<[Real; 2], String> {
        let mut faces = std::mem::take(&mut self.faces);
        let mut top = [0.0 as Real; 2];
        for axis in AXES {
            let width = grid.nx + usize::from(axis == Axis::X);
            // The last value of each row carries its fastest signal out.
            let field = &mut faces[axis as usize];
            let rows = field.len() / width;
            let mut speeds = vec![0.0 as Real; rows];
            let visit = |j: usize, row: &mut [Face], fastest: &mut Real| {
                self.sweep_row(grid, axis, j, row, fastest);
            };
            if team.0 {
                use rayon::prelude::*;
                field
                    .par_chunks_mut(width)
                    .zip(&mut speeds)
                    .with_min_len(3)
                    .enumerate()
                    .for_each(|(j, (row, fastest))| visit(j, row, fastest));
            } else {
                for (j, (row, fastest)) in field.chunks_mut(width).zip(&mut speeds).enumerate() {
                    visit(j, row, fastest);
                }
            }
            for (j, &speed) in speeds.iter().enumerate() {
                if !speed.is_finite() {
                    self.faces = faces;
                    return Err(format!("nonfinite flux on {axis:?} face row {j}"));
                }
                top[axis as usize] = top[axis as usize].max(speed);
            }
        }
        self.faces = faces;
        Ok(top)
    }

    fn sweep_row(&self, grid: &Grid, axis: Axis, j: usize, row: &mut [Face], fastest: &mut Real) {
        let nx = grid.nx;
        let (columns, len) = match axis {
            Axis::X => (self.active[j].clone(), nx),
            Axis::Y if j == 0 => (self.active[0].clone(), grid.ny),
            Axis::Y if j == grid.ny => (self.active[j - 1].clone(), grid.ny),
            Axis::Y => (join(&self.active[j - 1], &self.active[j]), grid.ny),
        };
        if columns.is_empty() {
            return;
        }
        let end = columns.end + usize::from(axis == Axis::X);
        for (f, out) in (columns.start..).zip(&mut row[columns.start..end]) {
            // Position of the face along its axis, and the cell above it.
            let (at, cell) = match axis {
                Axis::X => (f, j * nx + f),
                Axis::Y => (j, j * nx + f),
            };
            let stride = if axis == Axis::X { 1 } else { nx };
            let a = axis as usize;
            let mut push = 0.0;
            let (low, high) = if at > 0 && at < len {
                (
                    self.side(cell - stride, axis, true),
                    self.side(cell, axis, false),
                )
            } else {
                let upper = at == len;
                let inside = if upper { cell - stride } else { cell };
                match grid.boundary(axis, upper, inside) {
                    Boundary::Wall => {
                        let mut p = self.side(inside, axis, upper);
                        let h = p.at[0];
                        if p.flat {
                            push = grid.gravity * h * self.edge_rise(grid, inside, axis, upper);
                            p.rise = 0.0;
                        }
                        let mut mirror = p;
                        mirror.at[2 + a] = -mirror.at[2 + a];
                        if upper { (p, mirror) } else { (mirror, p) }
                    }
                    Boundary::Periodic { .. } => {
                        let first = if upper { cell - len * stride } else { cell };
                        let last = first + (len - 1) * stride;
                        let shift = seam(grid, axis);
                        let mut low = self.side(last, axis, true);
                        let mut high = self.side(first, axis, false);
                        if upper {
                            high.at[1] += shift;
                        } else {
                            low.at[1] -= shift;
                        }
                        (low, high)
                    }
                    // Physical open fluxes are already in place.
                    _ => continue,
                }
            };
            *out = flux(grid, &low, &high, a, fastest);
            out[1] += push;
            out[2] += push;
        }
    }

    /// Rate of change of each active cell, clearing those of the last call.
    pub fn rates(&self, grid: &Grid, last: &[Span], team: Team, out: &mut [Row]) {
        let nx = grid.nx;
        let g = grid.gravity;
        let (rx, ry) = (1.0 / grid.dx, 1.0 / grid.dy);
        let [east, north] = &self.faces;
        team.chunks(out, nx, |j, out| {
            out[last[j].clone()].fill([0.0; 4]);
            for i in self.active[j].clone() {
                let c = j * nx + i;
                let (w, e) = (&east[c + j], &east[c + j + 1]);
                let (s, n) = (&north[c], &north[c + nx]);
                let h = self.points[c][0];
                // The bed inside the cell. With a flat profile the faces carry it.
                let [bx, by] = self.slopes[c].map(|s| s.map_or(0.0, |s| g * h * (s[1] - s[0])));
                out[i] = [
                    -rx * (e[0] - w[0]) - ry * (n[0] - s[0]),
                    -rx * ((e[1] - w[2]) + bx) - ry * (n[3] - s[3]),
                    -ry * ((n[1] - s[2]) + by) - rx * (e[3] - w[3]),
                    -rx * (e[4] - w[4]) - ry * (n[4] - s[4]),
                ];
            }
        });
    }
}

fn seam(grid: &Grid, axis: Axis) -> Real {
    match grid.sides(axis)[1] {
        Boundary::Periodic { bed_offset_m } => *bed_offset_m,
        _ => 0.0,
    }
}

fn slope(grid: &Grid, points: &[Point], c: usize, axis: Axis, thin: Real) -> Option<Point> {
    let p = points[c];
    let (pos, len, stride) = grid.line(c, axis);
    let a = axis as usize;
    let mut open = false;
    let mut side = |high: bool| -> Point {
        if (high && pos + 1 < len) || (!high && pos > 0) {
            return points[if high { c + stride } else { c - stride }];
        }
        match grid.boundary(axis, high, c) {
            Boundary::Wall => {
                let mut mirror = p;
                mirror[2 + a] = -p[2 + a];
                mirror
            }
            Boundary::Periodic { .. } => {
                let shift = seam(grid, axis);
                let mut q = points[if high {
                    c - pos * stride
                } else {
                    c + (len - 1) * stride
                }];
                q[1] += if high { shift } else { -shift };
                q
            }
            _ => {
                open = true;
                p
            }
        }
    };
    let (low, high) = (side(false), side(true));
    // Prescribed values hold at the centre of the cell beside an open side.
    if open {
        return None;
    }
    inner(&p, &low, &high, thin)
}

fn bed_rise(grid: &Grid, c: usize, axis: Axis) -> Real {
    let (pos, len, stride) = grid.line(c, axis);
    let (z, shift) = (grid.bed, seam(grid, axis));
    let around = matches!(grid.sides(axis)[1], Boundary::Periodic { .. });
    let low = if pos > 0 {
        Some(z[c] - z[c - stride])
    } else {
        around.then(|| z[c] - z[c + (len - 1) * stride] + shift)
    };
    let high = if pos + 1 < len {
        Some(z[c + stride] - z[c])
    } else {
        around.then(|| z[c - pos * stride] - z[c] + shift)
    };
    // Beside a side, the only difference counts for both.
    match (low, high) {
        (Some(a), Some(b)) => 0.5 * minmod(a, b),
        (a, b) => 0.5 * a.or(b).unwrap_or(0.0),
    }
}

/// Share of a level difference that water on ground higher by `dz` can pass on.
/// Above the water, a film must not push like a full depth.
#[inline(always)]
fn reach(h: Real, other: Real, dz: Real) -> Real {
    if dz >= h && other < h { other / h } else { 1.0 }
}

/// The two acoustic waves carry mass and normal momentum. The contact carries the rest.
#[inline(always)]
fn flux(grid: &Grid, left: &Side, right: &Side, a: usize, fastest: &mut Real) -> Face {
    let (l, r) = (&left.at, &right.at);
    let g = grid.gravity;
    if l[0] <= 0.0 && r[0] <= 0.0 {
        return [0.0; 5];
    }
    let dz = (r[1] - r[0]) - (l[1] - l[0]);
    // Dry ground above the water acts as a wall.
    if (r[0] == 0.0 && dz >= l[0]) || (l[0] == 0.0 && -dz >= r[0]) {
        let still = |h: Real| 0.5 * g * h * h;
        for p in [l, r] {
            if p[0] > 0.0 {
                *fastest = fastest.max(p[2 + a].abs() + (g * p[0]).sqrt());
            }
        }
        return [0.0, still(l[0]), still(r[0]), 0.0, 0.0];
    }
    // Move the water of a flat profile along its bed to the face, as far as the
    // levels ask for it. Two flat sides share the difference.
    let delta = (r[0] - l[0]) + dz;
    let share = if left.flat && right.flat { 0.5 } else { 1.0 };
    let ahead = reach(l[0], r[0], dz) * minmod(left.rise, share * delta);
    let back = reach(r[0], l[0], -dz) * minmod(right.rise, -share * delta);
    // What remains is a step, which cuts the water below it.
    let step = (dz - ahead) + back;
    let (hl, hr) = (
        (l[0] - step.max(0.0)).max(0.0),
        (r[0] - (-step).max(0.0)).max(0.0),
    );
    let pl = 0.5 * g * (l[0] - hl) * (l[0] + hl) + g * l[0] * ahead;
    let pr = 0.5 * g * (r[0] - hr) * (r[0] + hr) + g * r[0] * back;
    let (ul, ur) = (l[2 + a], r[2 + a]);
    let (cl, cr) = ((g * hl).sqrt(), (g * hr).sqrt());
    let mut sl = (ul - cl).min(ur - cr).min(0.0);
    let mut sr = (ul + cl).max(ur + cr).max(0.0);
    let (dry_l, dry_r) = (hl <= grid.dry_depth, hr <= grid.dry_depth);
    if dry_l != dry_r {
        // A front on dry ground runs at u + 2c, not u + c (Toro 2001).
        if dry_r {
            (sl, sr) = ((ul - cl).min(0.0), (ul + 2.0 * cl).max(0.0));
        } else {
            (sl, sr) = ((ur - 2.0 * cr).min(0.0), (ur + cr).max(0.0));
        }
    }
    let spread = sr - sl;
    if spread <= 0.0 {
        return [0.0, pl, pr, 0.0, 0.0];
    }
    let (ql, qr) = (hl * ul, hr * ur);
    let mass = (sr * ql - sl * qr + sl * sr * (hr - hl)) / spread;
    let normal = (sr * (ql * ul + 0.5 * g * hl * hl) - sl * (qr * ur + 0.5 * g * hr * hr)
        + sl * sr * (qr - ql))
        / spread;
    let up = if mass >= 0.0 { l } else { r };
    // A NaN would vanish in a maximum. Turn it into an infinite speed.
    let speed = sr.max(-sl);
    let sound = (mass + normal).is_finite();
    *fastest = fastest.max(if sound { speed } else { Real::INFINITY });
    [
        mass,
        normal + pl,
        normal + pr,
        mass * up[3 - a],
        mass * up[4],
    ]
}

//! Second-order shallow-water balances (sheet §1): limited linear profiles and
//! hydrostatic reconstruction. In thin water the profile is flat and only the
//! level follows a smooth bed.
//! The fourth value of a row is the vertical momentum, carried as a tracer.

use std::ops::Range;

use hydroflow_model::hydraulic::Boundary;

use super::{
    super::{
        boundary::calm,
        flux::Flux,
        reconstruction::minmod,
        state::{Axis, Cell, Grid},
    },
    edges::{bed_rise, seam, slope},
    face::{Face, Side, flux, reach},
    fed::fed,
    mask::{Mask, runs},
    parallel::{Team, split},
    profile::{Profile, inner},
    region::Water,
    shut::{Place, Shut, place},
};
use crate::Real;

/// Depth, two horizontal momenta and vertical momentum, per unit area.
pub(super) type Row = [Real; 4];
/// Depth, water level, velocities east and north, mean vertical velocity.
pub(super) type Point = [Real; 5];

/// Fewest cells worth a worker of their own.
const GRAIN: usize = 250;
const AXES: [Axis; 2] = [Axis::X, Axis::Y];

pub(super) struct Flow {
    pub points: Vec<Point>,
    /// Where the points hold water.
    pub written: Mask,
    /// Cells whose water can change: wet ones and their neighbours.
    pub active: Mask,
    /// Cells that water can enter from a side even when all is dry.
    fed: Mask,
    /// Half the limited bed difference across each cell, on both axes.
    rise: Vec<[Real; 2]>,
    /// Fluxes at the west, east, south and north sides where these are open.
    sides: [Vec<Face>; 4],
    /// River sides that are walls for now.
    shut: Shut,
    /// Profiles are flat below this depth.
    thin: Real,
    seams: bool,
}

/// Faces and slopes around the row at work. A sweep needs no others.
#[derive(Default)]
pub(super) struct Scratch {
    east: Vec<Face>,
    south: Vec<Face>,
    north: Vec<Face>,
    /// Slopes along the row, then across it for this row and the next.
    along: Vec<Profile>,
    here: Vec<Profile>,
    next: Vec<Profile>,
}

impl Scratch {
    fn resize(&mut self, nx: usize) {
        self.east.resize(nx + 1, [0.0; 5]);
        for faces in [&mut self.south, &mut self.north] {
            faces.resize(nx, [0.0; 5]);
        }
        for slopes in [&mut self.along, &mut self.here, &mut self.next] {
            slopes.resize(nx, Profile::FLAT);
        }
    }
}

/// Fastest signals along both axes, and the first face row without a finite one.
#[derive(Clone, Copy, Default)]
pub(super) struct Speeds {
    top: [Real; 2],
    wrong: [Option<usize>; 2],
}

impl Speeds {
    fn note(&mut self, axis: Axis, j: usize, speed: Real) {
        let a = axis as usize;
        if !speed.is_finite() {
            self.wrong[a].get_or_insert(j);
        }
        self.top[a] = self.top[a].max(speed);
    }

    /// Join the results of all bands, given from south to north.
    pub fn join(bands: impl IntoIterator<Item = Self>) -> Result<[Real; 2], String> {
        let all = bands.into_iter().fold(Self::default(), |a, b| Self {
            top: [a.top[0].max(b.top[0]), a.top[1].max(b.top[1])],
            wrong: [a.wrong[0].or(b.wrong[0]), a.wrong[1].or(b.wrong[1])],
        });
        for axis in AXES {
            if let Some(j) = all.wrong[axis as usize] {
                return Err(format!("nonfinite flux on {axis:?} face row {j}"));
            }
        }
        Ok(all.top)
    }
}

impl Flow {
    pub fn new(grid: &Grid, thin: Real) -> Self {
        let seams = AXES
            .iter()
            .any(|&axis| matches!(grid.sides(axis)[1], Boundary::Periodic { .. }));
        Self {
            points: grid.bed.iter().map(|&b| [0.0, b, 0.0, 0.0, 0.0]).collect(),
            written: Mask::new(grid.nx, grid.ny),
            active: Mask::new(grid.nx, grid.ny),
            fed: fed(grid),
            rise: (0..grid.bed.len())
                .map(|c| AXES.map(|axis| bed_rise(grid, c, axis)))
                .collect(),
            sides: [grid.ny, grid.ny, grid.nx, grid.nx].map(|n| vec![[0.0; 5]; n]),
            shut: Shut::new(grid),
            thin,
            seams,
        }
    }

    /// Set the points of these cells and dry those that held water before.
    pub fn load(&mut self, grid: &Grid, water: &Water, team: Team) {
        let (nx, written) = (grid.nx, &self.written);
        let bands = team.bands(grid.ny, 2 * GRAIN, |j| water.wet.load(j));
        let tasks = bands
            .iter()
            .cloned()
            .zip(split(&mut self.points, nx, &bands));
        team.run(tasks.collect(), |(band, points)| {
            for (j, points) in band.zip(points.chunks_mut(nx)) {
                let (row, wet) = (j * nx..(j + 1) * nx, water.wet.row(j));
                let (rows, bed) = (&water.rows[row.clone()], &grid.bed[row]);
                load_row(grid, bed, rows, [wet, written.row(j)], points);
            }
        });
        self.written.clone_from(&water.wet);
    }

    /// Rates of change of the loaded water, with the fastest signals. Clears those
    /// of the cells that changed before and no longer do.
    pub fn rates(
        &self,
        grid: &Grid,
        rates: &mut [Row],
        changing: &mut Mask,
        scratch: &mut Vec<Scratch>,
        team: Team,
    ) -> Result<[Real; 2], String> {
        let nx = grid.nx;
        let bands = self.bands(grid, scratch, team);
        let tasks = bands
            .iter()
            .cloned()
            .zip(scratch)
            .zip(split(rates, nx, &bands));
        let speeds = team.run(tasks.collect(), |((band, scratch), rates)| {
            let first = band.start * nx;
            for (j, rates) in band.clone().zip(rates.chunks_mut(nx)) {
                let (old, new) = (changing.row(j), self.active.row(j));
                for run in runs(old.len(), |w| old[w] & !new[w]) {
                    rates[run].fill([0.0; 4]);
                }
            }
            let give = |j: usize, i: usize, rate| rates[j * nx + i - first] = rate;
            self.sweep(grid, band, scratch, give)
        });
        changing.clone_from(&self.active);
        Speeds::join(speeds)
    }

    /// Bands of rows to sweep, with a scratch for each.
    pub fn bands(&self, grid: &Grid, scratch: &mut Vec<Scratch>, team: Team) -> Vec<Range<usize>> {
        let bands = team.bands(grid.ny, GRAIN, |j| self.active.load(j));
        if scratch.len() < bands.len() {
            scratch.resize_with(bands.len(), Scratch::default);
        }
        bands
    }

    /// Choose the cells whose water can change from those that hold some.
    pub fn follow(&mut self, wet: &Mask) {
        if self.seams {
            self.active.fill(|_| |_| u64::MAX);
        } else {
            self.active.spread(wet);
            for (word, fed) in self.active.words.iter_mut().zip(&self.fed.words) {
                *word |= fed;
            }
        }
    }

    /// Turn these faces into walls, with their mirrored bed, until the next call.
    pub fn shut(&mut self, grid: &Grid, faces: impl Iterator<Item = Place>) {
        for (axis, _, cell) in self.shut.drain(grid) {
            self.rise[cell][axis as usize] = bed_rise(grid, cell, axis);
        }
        for (axis, high, cell) in faces {
            self.shut.add(grid, (axis, high, cell));
            self.rise[cell][axis as usize] = 0.0;
        }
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

    /// Rise of the water over the last half cell, no more than its bed. The face
    /// behind the cell already pushes with a part of the level difference.
    fn edge_rise(&self, grid: &Grid, i: usize, axis: Axis, high: bool) -> Real {
        let (_, len, stride) = grid.line(i, axis);
        if len == 1 {
            return 0.0;
        }
        let inward = if high { i - stride } else { i + stride };
        let side = self.edge(grid, i, axis, high);
        // Ground that falls towards a free side goes on falling past it. A push
        // bounded by the level would let uniform flow drift to another depth.
        let boundary = self.shut.boundary(grid, (axis, high, i));
        if matches!(boundary, Boundary::Outflow | Boundary::NormalDepth { .. }) && side.rise < 0.0 {
            return side.rise;
        }
        let behind = self.edge(grid, inward, axis, high);
        let ahead = self.edge(grid, i, axis, !high);
        let whole = self.points[i][1] - self.points[inward][1];
        let pushed = minmod(
            side.rise,
            ahead.part(&behind) * (ahead.at[1] - behind.at[1]),
        );
        let dz = grid.bed[inward] - grid.bed[i];
        let push = reach(self.points[i][0], self.points[inward][0], dz)
            * minmod(side.rise, whole - pushed);
        if matches!(boundary, Boundary::RiverLevel { .. }) {
            return calm(push, side.rise);
        }
        push
    }

    /// Vertical momentum crosses an open side with the velocity of its cell.
    pub fn store_open(&mut self, grid: &Grid, axis: Axis, face: usize, flow: Flux) {
        let nx = grid.nx;
        let (side, along, cell) = match axis {
            Axis::X => {
                let (j, i) = (face / (nx + 1), face % (nx + 1));
                (usize::from(i > 0), j, j * nx + i.min(nx - 1))
            }
            Axis::Y => {
                let (j, i) = (face / nx, face % nx);
                (2 + usize::from(j > 0), i, j.min(grid.ny - 1) * nx + i)
            }
        };
        let vertical = flow.mass * self.points[cell][4];
        self.sides[side][along] = [
            flow.mass,
            flow.normal_left,
            flow.normal_right,
            flow.tangent,
            vertical,
        ];
    }

    /// Water of any cell at one of its sides.
    fn edge(&self, grid: &Grid, c: usize, axis: Axis, high: bool) -> Side {
        let rise = self.rise[c][axis as usize];
        let slope = self.slope(grid, c, axis);
        Side::new(&self.points[c], &slope, rise, high)
    }

    /// Flux through a side of the domain, beside the given cell.
    fn outer(&self, grid: &Grid, axis: Axis, c: usize, upper: bool, fastest: &mut Real) -> Face {
        let a = axis as usize;
        let mut push = 0.0;
        let (low, high) = match self.shut.boundary(grid, (axis, upper, c)) {
            Boundary::Wall => {
                let mut p = self.edge(grid, c, axis, upper);
                let h = p.at[0];
                if p.rest > 0.0 {
                    push = grid.gravity * h * self.edge_rise(grid, c, axis, upper);
                    p.rise = 0.0;
                }
                let mut mirror = p;
                mirror.at[2 + a] = -mirror.at[2 + a];
                if upper { (p, mirror) } else { (mirror, p) }
            }
            Boundary::Periodic { .. } => {
                let (pos, len, stride) = grid.line(c, axis);
                let first = c - pos * stride;
                let last = first + (len - 1) * stride;
                let shift = seam(grid, axis);
                // Both ends of the seam must find the same flux to the last bit.
                let low = self.edge(grid, last, axis, true);
                let mut high = self.edge(grid, first, axis, false);
                high.at[1] += shift;
                (low, high)
            }
            // Physical open fluxes are known before the sweep.
            _ => {
                let (side, along) = place(grid, (axis, upper, c));
                return self.sides[side][along];
            }
        };
        let mut out = flux(grid, &low, &high, a, fastest);
        out[1] += push;
        out[2] += push;
        out
    }

    /// Slopes of cells of one row along an axis.
    fn slopes(&self, grid: &Grid, axis: Axis, j: usize, cells: Range<usize>, out: &mut [Profile]) {
        let (nx, thin, stride) = (
            grid.nx,
            self.thin,
            if axis == Axis::X { 1 } else { grid.nx },
        );
        // Cells with a neighbour on both sides.
        let inside = match axis {
            Axis::X => cells.start.max(1)..cells.end.min(nx - 1),
            Axis::Y if j == 0 || j + 1 == grid.ny => cells.end..cells.end,
            Axis::Y => cells.clone(),
        };
        let first = j * nx + inside.start;
        let row = |start: usize| &self.points[start..start + inside.len()];
        if !inside.is_empty() {
            let (low, here, high) = (row(first - stride), row(first), row(first + stride));
            for (at, out) in out[inside.clone()].iter_mut().enumerate() {
                let p = &here[at];
                *out = inner(p, &low[at], &high[at], thin);
            }
        }
        for i in
            (cells.start..inside.start.min(cells.end)).chain(inside.end.max(cells.start)..cells.end)
        {
            out[i] = self.slope(grid, j * nx + i, axis);
        }
    }

    /// Slope of any cell, beside a side or not.
    fn slope(&self, grid: &Grid, c: usize, axis: Axis) -> Profile {
        slope(grid, &self.points, c, axis, self.thin, |high| {
            self.shut.boundary(grid, (axis, high, c))
        })
    }

    /// Slopes across a row, for all cells beside an active one.
    fn slopes_across(&self, grid: &Grid, j: usize, out: &mut [Profile]) {
        let row = |j: usize| self.active.row(j);
        let (south, here, north) = (row(j.max(1) - 1), row(j), row((j + 1).min(grid.ny - 1)));
        for run in runs(here.len(), |w| south[w] | here[w] | north[w]) {
            self.slopes(grid, Axis::Y, j, run, out);
        }
    }

    /// Rates of change of all active cells in a band of rows, from south to north.
    /// Gives each to the caller with its row and column.
    #[inline(always)]
    pub fn sweep(
        &self,
        grid: &Grid,
        band: Range<usize>,
        work: &mut Scratch,
        mut give: impl FnMut(usize, usize, Row),
    ) -> Speeds {
        let (nx, g) = (grid.nx, grid.gravity);
        let (rx, ry) = (1.0 / grid.dx, 1.0 / grid.dy);
        work.resize(nx);
        let mut speeds = Speeds::default();
        if band.start > 0 {
            // Another band owns the row below. Only its slopes are needed.
            self.slopes_across(grid, band.start - 1, &mut work.here);
        }
        self.slopes_across(grid, band.start, &mut work.next);
        self.sweep_north(grid, band.start, work, &mut speeds);
        for j in band {
            // The north side of a row is the south side of the next.
            std::mem::swap(&mut work.south, &mut work.north);
            std::mem::swap(&mut work.here, &mut work.next);
            self.sweep_east(grid, j, work, &mut speeds);
            if j + 1 < grid.ny {
                self.slopes_across(grid, j + 1, &mut work.next);
            }
            self.sweep_north(grid, j + 1, work, &mut speeds);
            for run in self.active.runs(j) {
                let east = &work.east[run.start..run.end + 1];
                let (south, north) = (&work.south[run.clone()], &work.north[run.clone()]);
                let (along, across) = (&work.along[run.clone()], &work.here[run.clone()]);
                let points = &self.points[j * nx + run.start..j * nx + run.end];
                for (at, i) in run.enumerate() {
                    let (w, e) = (&east[at], &east[at + 1]);
                    let (s, n) = (&south[at], &north[at]);
                    let h = points[at][0];
                    // The bed inside the cell. The faces carry what the profile leaves out.
                    let [bx, by] =
                        [&along[at], &across[at]].map(|s| 2.0 * g * h * (s.half[1] - s.half[0]));
                    let rates = [
                        -rx * (e[0] - w[0]) - ry * (n[0] - s[0]),
                        -rx * ((e[1] - w[2]) + bx) - ry * (n[3] - s[3]),
                        -ry * ((n[1] - s[2]) + by) - rx * (e[3] - w[3]),
                        -rx * (e[4] - w[4]) - ry * (n[4] - s[4]),
                    ];
                    give(j, i, rates);
                }
            }
        }
        speeds
    }

    /// Fluxes along a row, at both sides of its active cells.
    fn sweep_east(&self, grid: &Grid, j: usize, work: &mut Scratch, speeds: &mut Speeds) {
        let (nx, base) = (grid.nx, j * grid.nx);
        let mut fastest = 0.0;
        for run in self.active.runs(j) {
            let cells = run.start.max(1) - 1..(run.end + 1).min(nx);
            self.slopes(grid, Axis::X, j, cells.clone(), &mut work.along);
            if run.start == 0 {
                work.east[0] = self.outer(grid, Axis::X, base, false, &mut fastest);
            }
            if run.end == nx {
                work.east[nx] = self.outer(grid, Axis::X, base + nx - 1, true, &mut fastest);
            }
            let (points, rise) = (
                &self.points[base + cells.start..base + cells.end],
                &self.rise[base + cells.start..base + cells.end],
            );
            let slopes = &work.along[cells.clone()];
            let faces = &mut work.east[cells.start + 1..cells.end];
            for (at, out) in faces.iter_mut().enumerate() {
                let low = Side::new(&points[at], &slopes[at], rise[at][0], true);
                let high = Side::new(&points[at + 1], &slopes[at + 1], rise[at + 1][0], false);
                *out = flux(grid, &low, &high, 0, &mut fastest);
            }
        }
        speeds.note(Axis::X, j, fastest);
    }

    /// Fluxes at the south side of a row, from the slopes of both rows beside it.
    fn sweep_north(&self, grid: &Grid, j: usize, work: &mut Scratch, speeds: &mut Speeds) {
        let (nx, ny, base) = (grid.nx, grid.ny, j * grid.nx);
        let mut fastest = 0.0;
        // Rows outside the grid count as their neighbour.
        let (below, above) = (
            self.active.row(j.max(1) - 1),
            self.active.row(j.min(ny - 1)),
        );
        for run in runs(above.len(), |w| below[w] | above[w]) {
            let faces = &mut work.north[run.clone()];
            if j == 0 || j == ny {
                for (i, out) in run.zip(faces) {
                    let c = if j == 0 { i } else { base - nx + i };
                    *out = self.outer(grid, Axis::Y, c, j == ny, &mut fastest);
                }
                continue;
            }
            let cells = |j: usize| j * nx + run.start..j * nx + run.end;
            let (south, north) = (&self.points[cells(j - 1)], &self.points[cells(j)]);
            let (rise_s, rise_n) = (&self.rise[cells(j - 1)], &self.rise[cells(j)]);
            let (slope_s, slope_n) = (&work.here[run.clone()], &work.next[run.clone()]);
            for (at, out) in faces.iter_mut().enumerate() {
                let low = Side::new(&south[at], &slope_s[at], rise_s[at][1], true);
                let high = Side::new(&north[at], &slope_n[at], rise_n[at][1], false);
                *out = flux(grid, &low, &high, 1, &mut fastest);
            }
        }
        speeds.note(Axis::Y, j, fastest);
    }
}

/// Set the points of a row from its water, in the union of two sets of cells.
pub(super) fn load_row(
    grid: &Grid,
    bed: &[Real],
    rows: &[Row],
    [wet, written]: [&[u64]; 2],
    points: &mut [Point],
) {
    for i in runs(wet.len(), |w| wet[w] | written[w]).flatten() {
        let [h, qx, qy, qw] = rows[i];
        points[i] = if h > grid.dry_depth {
            [h, h + bed[i], qx / h, qy / h, qw / h]
        } else {
            [h, h + bed[i], 0.0, 0.0, 0.0]
        };
    }
}

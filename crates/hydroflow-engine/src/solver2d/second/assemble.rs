//! Equations of the pressure step (sheet §2), assembled from the terms of each
//! enriched cell.
//!
//! Fields by corner, and forces by cell, lie on the padded grid of `geometry`.

use std::ops::Range;

use super::{
    super::state::Grid,
    flow::Row,
    geometry::width,
    mask::{Mask, runs},
    parallel::{Team, cut, split},
    pressure::{INERTIA, Impulse},
    region::Region,
    solve::{Chunk, LANES, Link, pieces},
};
use crate::Real;

/// No active corner here.
const NONE: u32 = u32::MAX;

/// Forces of the four corner pressures on a cell, along both axes.
pub(super) struct Push {
    pub x: [Real; 4],
    pub y: [Real; 4],
}

/// Constants of the grid.
#[derive(Clone, Copy)]
pub(super) struct Scale {
    /// A quarter of the inverse cell size, or zero along a single row.
    x: Real,
    y: Real,
    /// The mean gradient cannot see a checkerboard. This penalty of order dx² can.
    checker: Real,
}

impl Scale {
    pub fn new(grid: &Grid) -> Self {
        let x = if grid.nx > 1 { 0.25 / grid.dx } else { 0.0 };
        let y = if grid.ny > 1 { 0.25 / grid.dy } else { 0.0 };
        let checker = if grid.nx > 1 && grid.ny > 1 {
            0.25 * (0.5 * x * x + 0.5 * y * y)
        } else {
            0.0
        };
        Self { x, y, checker }
    }

    /// Forces per unit pressure from the depths at the corners.
    #[inline(always)]
    pub fn push(self, slopes: [Real; 2], depth: [Real; 4]) -> Push {
        let (bx, by) = (0.25 * slopes[0], 0.25 * slopes[1]);
        let (rx, ry) = (self.x, self.y);
        let [a, b, c, d] = depth;
        Push {
            x: [-rx * a + bx, rx * b + bx, -rx * c + bx, rx * d + bx],
            y: [-ry * a + by, -ry * b + by, ry * c + by, ry * d + by],
        }
    }
}

/// Mean depth of the cells around a corner.
#[inline(always)]
pub(super) fn corner_depth(grid: &Grid, rows: &[Row], i: usize, j: usize) -> Real {
    let (nx, ny) = (grid.nx, grid.ny);
    if i > 0 && j > 0 && i < nx && j < ny {
        let c = j * nx + i;
        let south = rows[c - nx - 1][0] + rows[c - nx][0];
        return 0.25 * (south + rows[c - 1][0] + rows[c][0]);
    }
    let (mut sum, mut count) = (0.0, 0.0);
    for jj in j.saturating_sub(1)..=j.min(ny - 1) {
        for ii in i.saturating_sub(1)..=i.min(nx - 1) {
            sum += rows[jj * nx + ii][0];
            count += 1.0;
        }
    }
    sum / count
}

/// Values at the four corners of a cell on the padded grid.
#[inline(always)]
pub(super) fn corners(field: &[Real], k: usize, width: usize) -> [Real; 4] {
    [
        field[k],
        field[k + 1],
        field[k + width],
        field[k + width + 1],
    ]
}

/// Corners in a row of the enriched cells on both sides of it. Rows outside the
/// grid count as their neighbour.
pub(super) fn touched(cells: &Mask, j: usize) -> impl Iterator<Item = Range<usize>> {
    let last = cells.rows() - 1;
    let (south, north) = (cells.row((j.max(1) - 1).min(last)), cells.row(j.min(last)));
    runs(cells.width, move |w| south[w] | north[w]).map(|run| run.start..run.end + 1)
}

/// Terms of one cell in the equations of its corners, which are south-west,
/// south-east, north-west and north-east.
#[derive(Clone, Copy, Default)]
struct Cell {
    /// Weight of each corner on itself.
    own: [Real; 4],
    /// Weights shared by south corners, north corners, west corners, east
    /// corners, and those across from south-west and from south-east.
    pairs: [Real; 6],
    right: [Real; 4],
}

impl Cell {
    /// Weights and right side of a cell with this water and force.
    #[inline(always)]
    fn new(&[h, qx, qy, qw]: &Row, Push { x, y }: &Push, checker: Real, dt: Real) -> Self {
        let light = 1.0 / h;
        let checker = checker * h;
        let weight = |p: usize, o: usize, sign: Real| {
            light * (x[p] * x[o] + y[p] * y[o] + 0.0625 / INERTIA) + sign * checker
        };
        Self {
            own: std::array::from_fn(|p| weight(p, p, 1.0)),
            pairs: [
                weight(0, 1, -1.0),
                weight(2, 3, -1.0),
                weight(0, 2, -1.0),
                weight(1, 3, -1.0),
                weight(0, 3, 1.0),
                weight(1, 2, 1.0),
            ],
            right: std::array::from_fn(|p| (x[p] * qx + y[p] * qy - 0.25 * qw) * light / dt),
        }
    }
}

/// Rows kept while a band is assembled: terms of the cells on both sides of a
/// row of corners, and depths at the corners on both sides of a row of cells.
/// Only corners of enriched cells are up to date. Places outside the grid keep
/// their first value.
#[derive(Default)]
pub(super) struct Scratch {
    cells: [Vec<Cell>; 2],
    depth: [Vec<Real>; 2],
    /// Numbers of the corners of the last row, this one and the next.
    numbers: [Vec<u32>; 3],
    /// Pressures over the step at the corners on both sides of a row of cells.
    pub impulses: [Vec<Impulse>; 2],
}

impl Scratch {
    fn resize(&mut self, wide: usize) {
        for cells in &mut self.cells {
            cells.resize(wide, Cell::default());
        }
        for depth in &mut self.depth {
            depth.resize(wide, 0.0);
        }
        for numbers in &mut self.numbers {
            numbers.resize(wide, NONE);
        }
        for impulses in &mut self.impulses {
            impulses.resize(wide, Impulse::default());
        }
    }

    /// Set the weights of a corner on its neighbours and count these. Returns its
    /// own weight and its right side.
    #[inline(always)]
    fn equation(
        &self,
        i: usize,
        lane: usize,
        chunk: &mut Chunk,
        link: &mut Link,
        around: &mut usize,
    ) -> (Real, Real) {
        let ([sw, se], [nw, ne]) = (
            [&self.cells[0][i], &self.cells[0][i + 1]],
            [&self.cells[1][i], &self.cells[1][i + 1]],
        );
        let own = ne.own[0] + nw.own[1] + se.own[2] + sw.own[3];
        let weights = [
            sw.pairs[4],
            se.pairs[2] + sw.pairs[3],
            se.pairs[5],
            nw.pairs[0] + sw.pairs[1],
            own,
            ne.pairs[0] + se.pairs[1],
            nw.pairs[5],
            ne.pairs[2] + nw.pairs[3],
            ne.pairs[4],
        ];
        let here = self.numbers[1][i + 1];
        for (row, numbers) in self.numbers.iter().enumerate() {
            for (side, &n) in numbers[i..i + 3].iter().enumerate() {
                let (place, on) = (3 * row + side, n != NONE);
                link.at[place][lane] = if on { n } else { here };
                chunk.weight[place][lane] = if on { weights[place] } else { 0.0 };
                *around += usize::from(on);
            }
        }
        let right = ne.right[0] + nw.right[1] + se.right[2] + sw.right[3];
        (own, right)
    }
}

impl Region {
    /// Set the equations and the first guess of all active corners.
    pub fn assemble(
        &mut self,
        grid: &Grid,
        rows: &[Row],
        dt: Real,
        end: bool,
        bands: &[Range<usize>],
        team: Team,
    ) {
        let (nx, ny, wide, scale) = (grid.nx, grid.ny, width(grid), Scale::new(grid));
        let mut scratch = std::mem::take(&mut self.pressure.scratch);
        let mut depth = std::mem::take(&mut self.pressure.depth);
        let mut free = std::mem::take(&mut self.pressure.free);
        let mut work = std::mem::take(&mut self.pressure.work);
        let (this, p) = (&*self, &self.pressure);
        scratch.resize_with(bands.len(), Scratch::default);
        for scratch in &mut scratch {
            scratch.resize(wide);
        }
        // Where each band ends among the active corners and their chunks.
        let ends = |rows: &[usize]| bands.iter().map(|band| rows[band.end]).collect::<Vec<_>>();
        let (starts, firsts) = (&work.corners, &work.pieces);
        let (corners, chunks) = (ends(starts), ends(firsts));
        let tasks = bands
            .iter()
            .cloned()
            .zip(&mut scratch)
            .zip(split(&mut depth[wide..], wide, bands))
            .zip(split(&mut free, nx, bands))
            .zip(cut(&mut work.pressure, &corners))
            .zip(cut(&mut work.inverse, &corners).zip(cut(&mut work.right, &corners)))
            .zip(cut(&mut work.chunks, &chunks).zip(cut(&mut work.links, &chunks)))
            .collect::<Vec<_>>();
        let measure = |j: usize, out: &mut [Real]| {
            for i in touched(&this.cells, j).flatten() {
                out[i + 1] = corner_depth(grid, rows, i, j);
            }
        };
        let terms = |j: usize, [low, high]: &[Vec<Real>; 2], out: &mut [Cell]| {
            for i in this.cells.runs(j).flatten() {
                let (c, k) = (j * nx + i, i + 1);
                let force = scale.push(this.slopes[c], [low[k], low[k + 1], high[k], high[k + 1]]);
                out[k] = Cell::new(&rows[c], &force, scale.checker, dt);
            }
        };
        // Rows outside the grid have no cells and no corners.
        let nothing = |j: usize, cells: &mut [Cell]| {
            for run in touched(&this.cells, j) {
                cells[run.start..run.end + 1].fill(Cell::default());
            }
        };
        let number = |j: usize, numbers: &mut [u32]| {
            for run in touched(&this.cells, j) {
                numbers[run.start + 1..run.end + 1].fill(NONE);
            }
            if j <= ny {
                for (n, i) in (starts[j] as u32..).zip(this.corners.runs(j).flatten()) {
                    numbers[i + 1] = n;
                }
            }
        };
        team.run(
            tasks,
            |((((((band, work), depth), free), guess), sides), equations)| {
                let ((inverse, right), (chunks, links)) = (sides, equations);
                measure(band.start, &mut work.depth[1]);
                number(band.start, &mut work.numbers[2]);
                if band.start > 0 {
                    measure(band.start - 1, &mut work.depth[0]);
                    terms(band.start - 1, &work.depth, &mut work.cells[1]);
                    number(band.start - 1, &mut work.numbers[1]);
                } else {
                    nothing(0, &mut work.cells[1]);
                    for run in touched(&this.cells, 0) {
                        work.numbers[1][run.start + 1..run.end + 1].fill(NONE);
                    }
                }
                let mut chunks = chunks.iter_mut().zip(links);
                let first = starts[band.start];
                for (at, (j, depth)) in band.zip(depth.chunks_mut(wide)).enumerate() {
                    work.cells.swap(0, 1);
                    work.depth.swap(0, 1);
                    work.numbers.rotate_left(1);
                    number(j + 1, &mut work.numbers[2]);
                    for run in touched(&this.cells, j) {
                        let run = run.start + 1..run.end + 1;
                        depth[run.clone()].copy_from_slice(&work.depth[0][run]);
                    }
                    if j < ny {
                        measure(j + 1, &mut work.depth[1]);
                        terms(j, &work.depth, &mut work.cells[1]);
                        this.release(grid, rows, j, &mut free[at * nx..(at + 1) * nx]);
                    } else {
                        nothing(j, &mut work.cells[1]);
                    }
                    let base = (j + 1) * wide + 1;
                    let mut columns = this.corners.runs(j).flatten();
                    for piece in pieces(starts[j]..starts[j + 1]) {
                        let (chunk, link) = chunks.next().expect("a chunk for each piece");
                        (link.start, link.len) = (piece.start as u32, piece.len() as u32);
                        let mut around = 0;
                        for (lane, (n, i)) in piece.zip(&mut columns).enumerate() {
                            let k = base + i;
                            let share = if end { p.share(i, j, k) } else { 1.0 };
                            guess[n - first] = p.guess[k] * share;
                            let (own, side) = work.equation(i, lane, chunk, link, &mut around);
                            // Fading adds a positive diagonal: the pressure shrinks and
                            // energy only falls.
                            let own = own / p.fade[k];
                            chunk.weight[4][lane] = own;
                            inverse[n - first] = 1.0 / own;
                            right[n - first] = side;
                        }
                        link.whole = around == 9 * LANES;
                    }
                }
            },
        );
        let p = &mut self.pressure;
        (p.scratch, p.depth, p.free, p.work) = (scratch, depth, free, work);
    }
}

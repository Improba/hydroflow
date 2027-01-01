//! Cells and faces of a regular grid whose starting cells are divided by powers of two.
//!
//! Places are whole numbers of the smallest division, so every comparison is exact. A cell has one
//! or two faces on each side, shared with its neighbours. Each side face of the domain has a ghost
//! cell as large as the cell inside.

use super::exchanges::{Exchanges, Link};
use crate::base::Grid;

/// Finest level accepted for a starting cell.
const DEEPEST: u32 = 12;

/// A cell, in numbers of the smallest division along each axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub corner: [usize; 2],
    pub size: [usize; 2],
}

/// A face normal to `axis`. `cells` are those before and after it, ghosts included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Face {
    pub axis: usize,
    pub cells: [usize; 2],
    /// Centre, in half divisions.
    pub centre: [usize; 2],
    /// Length, in divisions.
    pub length: usize,
}

/// A face on a side of the domain: west, east, south, north.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SideFace {
    pub side: usize,
    pub face: usize,
    /// Cell inside.
    pub cell: usize,
}

/// A face seen from one of its two cells.
#[derive(Clone, Copy, Debug)]
pub(super) struct Seen {
    pub face: usize,
    /// Share of the water of the cell.
    pub share: f64,
    /// 1 where the axis leaves the cell, -1 where it enters.
    pub sign: f64,
}

/// Cells, faces and everything that the scheme reads from them, in flat arrays.
pub struct Mesh {
    grid: Grid,
    periodic: [bool; 2],
    /// Smallest division along each axis, m.
    unit: [f64; 2],
    /// Divisions along each axis.
    extent: [usize; 2],
    cells: Vec<Cell>,
    faces: Vec<Face>,
    sides: Vec<SideFace>,
    /// Faces of cell `k` normal to `d`, from `starts[2 * k + d]`: lower side first, then along it.
    seen: Vec<Seen>,
    starts: Vec<usize>,
    pub(super) links: Vec<Link>,
    /// Area of the cells, m2.
    pub(super) areas: Vec<f64>,
    /// Volume of water held by each face for one metre of depth, m2.
    pub(super) duals: Vec<f64>,
    pub(super) exchanges: Exchanges,
}

/// Cells of a grid with the level of each starting cell, from south to north, then west to east.
struct Map<'a> {
    nx: usize,
    levels: &'a [u32],
    /// Divisions of a starting cell along each axis.
    span: [usize; 2],
    cells: Vec<Cell>,
}

impl Map<'_> {
    fn size(&self, level: u32) -> [usize; 2] {
        self.span.map(|span| (span >> level).max(1))
    }

    fn find(&self, corner: [usize; 2]) -> Option<usize> {
        let key = |c: &Cell| (c.corner[1], c.corner[0]);
        (self
            .cells
            .binary_search_by_key(&(corner[1], corner[0]), key))
        .ok()
    }

    /// Cell that holds a division.
    fn holding(&self, at: [usize; 2]) -> usize {
        let start = at[1] / self.span[1] * self.nx + at[0] / self.span[0];
        let size = self.size(self.levels[start]);
        self.find([0, 1].map(|d| at[d] - at[d] % size[d]))
            .expect("the cells cover the domain")
    }
}

impl Mesh {
    /// Divide each starting cell of `grid` in four, `levels` times. A grid of one row or one column
    /// is divided along it only. A periodic axis has no sides.
    pub fn new(grid: Grid, levels: &[u32], periodic: [bool; 2]) -> Result<Self, String> {
        let Grid { nx, ny, dx } = grid;
        let count = [nx, ny];
        if nx == 0 || ny == 0 || !(dx > 0.0 && dx.is_finite()) {
            return Err("the grid needs cells and a positive finite spacing".into());
        }
        if nx.checked_mul(ny) != Some(levels.len()) || levels.iter().any(|l| *l > DEEPEST) {
            return Err(format!("levels needs one value up to {DEEPEST} per cell"));
        }
        if (0..2).any(|d| periodic[d] && count[d] < 3) {
            return Err("a periodic axis needs at least three cells".into());
        }
        check_neighbours(levels, count, periodic)?;
        let axes = u32::from(nx > 1) + u32::from(ny > 1);
        let cells = levels.iter().map(|l| 1_u64 << (axes * l)).sum::<u64>();
        // Faces and exchanges are numbered on 32 bits, and a cell has up to a few dozen terms.
        if cells > u64::from(u32::MAX) / 64 {
            return Err(format!("{cells} cells are too many"));
        }
        let deepest = levels.iter().max().map_or(0, |l| *l);
        if deepest > 0 && nx * ny == 1 {
            return Err("a single cell cannot be divided".into());
        }
        let span = count.map(|n| if n == 1 { 1 } else { 1 << deepest });
        let mut map = Map {
            nx,
            levels,
            span,
            cells: Vec::new(),
        };
        for (k, level) in levels.iter().enumerate() {
            let (size, start) = (map.size(*level), [k % nx * span[0], k / nx * span[1]]);
            for y in (0..span[1]).step_by(size[1]) {
                for x in (0..span[0]).step_by(size[0]) {
                    let corner = [start[0] + x, start[1] + y];
                    map.cells.push(Cell { corner, size });
                }
            }
        }
        map.cells.sort_by_key(|c| (c.corner[1], c.corner[0]));
        let extent = [nx * span[0], ny * span[1]];
        let (faces, sides) = faces(&map, extent, periodic);
        let (starts, seen) = seen(&map.cells, &faces);
        let unit = span.map(|span| dx / span as f64);
        let mut mesh = Self {
            grid,
            periodic,
            unit,
            extent,
            areas: Vec::new(),
            duals: Vec::new(),
            cells: map.cells,
            faces,
            sides,
            seen,
            starts,
            links: Vec::new(),
            exchanges: Exchanges::default(),
        };
        mesh.areas = (mesh.cells.iter())
            .map(|c| (c.size[0] as f64 * unit[0]) * (c.size[1] as f64 * unit[1]))
            .collect();
        mesh.link();
        mesh.exchanges = Exchanges::new(&mesh);
        Ok(mesh)
    }

    /// Water shared between the two cells of each face, and the cells behind them.
    fn link(&mut self) {
        let mut volumes = vec![[0.0; 2]; self.faces.len()];
        for k in 0..self.cells.len() {
            for seen in (0..2).flat_map(|d| self.around(k, d)) {
                let side = usize::from(seen.sign < 0.0);
                volumes[seen.face][side] = seen.share * self.areas[k];
            }
        }
        for s in &self.sides {
            // The ghost is as large as the cell inside.
            volumes[s.face][s.side % 2] = 0.5 * self.areas[s.cell];
        }
        self.duals = volumes.iter().map(|v| v[0] + v[1]).collect();
        self.links = (self.faces.iter().zip(&volumes))
            .map(|(face, v)| {
                let [a, b] = face.cells;
                let behind = self.cells_behind(a, b).map(|k| k as u32);
                Link {
                    cells: [a as u32, b as u32],
                    behind,
                    shares: v.map(|part| part / (v[0] + v[1])),
                    length: self.length(face),
                }
            })
            .collect();
    }

    /// Cells at the same distance behind `a` and behind `b`, when the three are aligned and of the
    /// same size. The cell itself otherwise, which gives no slope.
    fn cells_behind(&self, a: usize, b: usize) -> [usize; 2] {
        let n = self.cells.len();
        if a >= n || b >= n || self.cells[a].size != self.cells[b].size {
            return [a, b];
        }
        let size = self.cells[a].size;
        let centre = |k: usize| [0, 1].map(|d| 2 * self.cells[k].corner[d] + size[d]);
        let look = |p, q, own| {
            let at = self.mirrored(p, q);
            let corner = at.and_then(|at| {
                let c: [Option<usize>; 2] = [0, 1].map(|d| at[d].checked_sub(size[d]));
                Some([c[0]? / 2, c[1]? / 2])
            });
            let key = |c: &Cell| (c.corner[1], c.corner[0]);
            corner
                .and_then(|c| self.cells.binary_search_by_key(&(c[1], c[0]), key).ok())
                .filter(|k| self.cells[*k].size == size && Some(centre(*k)) == at)
                .unwrap_or(own)
        };
        [look(centre(a), centre(b), a), look(centre(b), centre(a), b)]
    }

    /// Faces at the same distance behind `i` and behind `j`, under the same conditions.
    pub(super) fn faces_behind(&self, i: usize, j: usize) -> [usize; 2] {
        let (a, b) = (&self.faces[i], &self.faces[j]);
        if a.length != b.length {
            return [i, j];
        }
        let look = |p: &Face, q: &Face, own| {
            let key = |f: &Face| (f.axis, f.centre[1], f.centre[0]);
            self.mirrored(p.centre, q.centre)
                .and_then(|c| (self.faces.binary_search_by_key(&(p.axis, c[1], c[0]), key)).ok())
                .filter(|k| self.faces[*k].length == p.length)
                .unwrap_or(own)
        };
        [look(a, b, i), look(b, a, j)]
    }

    /// Place symmetric to `q` with respect to `p`, in half divisions, if they share a line.
    fn mirrored(&self, p: [usize; 2], q: [usize; 2]) -> Option<[usize; 2]> {
        let mut at = [0; 2];
        let mut moved = 0;
        for d in 0..2 {
            let turn = 2 * self.extent[d] as isize;
            let mut gap = q[d] as isize - p[d] as isize;
            if self.periodic[d] {
                gap = (gap + turn / 2).rem_euclid(turn) - turn / 2;
            }
            moved += usize::from(gap != 0);
            let mut place = p[d] as isize - gap;
            if self.periodic[d] {
                place = place.rem_euclid(turn);
            }
            at[d] = usize::try_from(place).ok()?;
        }
        (moved == 1).then_some(at)
    }

    /// Faces of cell `k` normal to `d`, ordered by coordinates: along `d`, then across.
    pub(super) fn around(&self, k: usize, d: usize) -> &[Seen] {
        &self.seen[self.starts[2 * k + d]..self.starts[2 * k + d + 1]]
    }

    /// Column and row of the starting cell that holds cell `k`.
    pub fn start(&self, k: usize) -> [usize; 2] {
        let count = [self.grid.nx, self.grid.ny];
        [0, 1].map(|d| self.cells[k].corner[d] / (self.extent[d] / count[d]))
    }

    /// Grid of the starting cells.
    pub fn grid(&self) -> Grid {
        self.grid
    }

    /// Cells from south to north, then from west to east, by their lower corner.
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    /// Faces normal to the first axis, then to the second. Each group goes from south to north,
    /// then from west to east, by their centre.
    pub fn faces(&self) -> &[Face] {
        &self.faces
    }

    /// Faces on the sides of the domain. The ghost of entry `k` is cell `cells().len() + k`.
    pub fn sides(&self) -> &[SideFace] {
        &self.sides
    }

    /// Area of each cell, m2.
    pub fn areas(&self) -> &[f64] {
        &self.areas
    }

    /// Area whose water each face carries, m2.
    pub fn face_areas(&self) -> &[f64] {
        &self.duals
    }

    /// Sides of a cell, m.
    pub fn size(&self, cell: &Cell) -> [f64; 2] {
        [0, 1].map(|d| cell.size[d] as f64 * self.unit[d])
    }

    /// Centre of a cell, m.
    pub fn centre(&self, cell: &Cell) -> [f64; 2] {
        [0, 1].map(|d| (cell.corner[d] as f64 + 0.5 * cell.size[d] as f64) * self.unit[d])
    }

    /// Length of a face, m.
    pub fn length(&self, face: &Face) -> f64 {
        face.length as f64 * self.unit[1 - face.axis]
    }
}

fn check_neighbours(levels: &[u32], count: [usize; 2], periodic: [bool; 2]) -> Result<(), String> {
    for k in 0..levels.len() {
        let at = [k % count[0], k / count[0]];
        for d in 0..2 {
            let mut next = at;
            next[d] += 1;
            if next[d] == count[d] {
                if !periodic[d] {
                    continue;
                }
                next[d] = 0;
            }
            if levels[k].abs_diff(levels[next[1] * count[0] + next[0]]) > 1 {
                let ([i, j], [p, q]) = (at, next);
                return Err(format!(
                    "the levels of cells ({i}, {j}) and ({p}, {q}) differ by more than one"
                ));
            }
        }
    }
    Ok(())
}

/// Faces in order, then those on the sides, whose ghosts are numbered after the cells.
fn faces(map: &Map<'_>, extent: [usize; 2], periodic: [bool; 2]) -> (Vec<Face>, Vec<SideFace>) {
    const OUTSIDE: usize = usize::MAX;
    let mut faces = Vec::new();
    for (k, cell) in map.cells.iter().enumerate() {
        for axis in 0..2 {
            let across = 1 - axis;
            let mut add = |along: usize, from: usize, length: usize, cells: [usize; 2]| {
                let mut centre = [0; 2];
                centre[axis] = 2 * along;
                centre[across] = 2 * from + length;
                faces.push(Face {
                    axis,
                    cells,
                    centre,
                    length,
                });
            };
            let (first, size) = (cell.corner[across], cell.size[across]);
            if cell.corner[axis] == 0 && !periodic[axis] {
                add(0, first, size, [OUTSIDE, k]);
            }
            let end = cell.corner[axis] + cell.size[axis];
            if end == extent[axis] && !periodic[axis] {
                add(end, first, size, [k, OUTSIDE]);
                continue;
            }
            let along = end % extent[axis];
            let mut from = first;
            while from < first + size {
                let mut at = [0; 2];
                at[axis] = along;
                at[across] = from;
                let next = map.holding(at);
                let length = size.min(map.cells[next].size[across]);
                add(along, from, length, [k, next]);
                from += length;
            }
        }
    }
    faces.sort_by_key(|f| (f.axis, f.centre[1], f.centre[0]));
    let mut sides = Vec::new();
    for (k, face) in faces.iter_mut().enumerate() {
        if let Some(high) = face.cells.iter().position(|cell| *cell == OUTSIDE) {
            sides.push(SideFace {
                side: 2 * face.axis + high,
                face: k,
                cell: face.cells[1 - high],
            });
            face.cells[high] = map.cells.len() + sides.len() - 1;
        }
    }
    (faces, sides)
}

/// Faces around each cell and along each axis, with the starts of these lists.
fn seen(cells: &[Cell], faces: &[Face]) -> (Vec<usize>, Vec<Seen>) {
    let mut lists = Vec::with_capacity(2 * faces.len());
    for (k, face) in faces.iter().enumerate() {
        for (side, cell) in face.cells.into_iter().enumerate() {
            if cell < cells.len() {
                let across = 1 - face.axis;
                let seen = Seen {
                    face: k,
                    share: face.length as f64 / (2 * cells[cell].size[across]) as f64,
                    sign: if side == 0 { 1.0 } else { -1.0 },
                };
                // A face after the cell is on its upper side.
                lists.push((2 * cell + face.axis, side == 0, face.centre[across], seen));
            }
        }
    }
    lists.sort_by_key(|(list, upper, across, _)| (*list, *upper, *across));
    let mut starts = vec![0; 2 * cells.len() + 1];
    for (list, ..) in &lists {
        starts[list + 1] += 1;
    }
    for k in 1..starts.len() {
        starts[k] += starts[k - 1];
    }
    (starts, lists.into_iter().map(|l| l.3).collect())
}

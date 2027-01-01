//! Padded grid, buffers and the part of each row that can hold water.
//!
//! Two rings of ghosts surround the domain, so cell `(i, j)` sits at column `i + 2`, row `j + 2`.
//! A cell owns its east face (direction 0) and its north face (direction 1). Every buffer keeps
//! the fields of one row side by side: a parallel task writes one contiguous block.

use std::collections::BTreeSet;

use super::jets::Jets;
use super::openings::Openings;
use super::rivers::{Entering, Inlet, River};
use super::sides::{Beyond, braked, check, half_mass, inward, wave};
use super::{Setup, Side};

pub(crate) const G: f64 = 9.81;

/// Half-open column range. The empty range is `(usize::MAX, 0)`.
pub(super) type Span = (usize, usize);
pub(super) const EMPTY: Span = (usize::MAX, 0);

pub(super) fn union(a: Span, b: Span) -> Span {
    (a.0.min(b.0), a.1.max(b.1))
}

/// Common columns, always a valid slice range.
pub(super) fn common(a: Span, b: Span) -> std::ops::Range<usize> {
    let low = a.0.max(b.0).min(b.1);
    low..a.1.min(b.1).max(low)
}

/// Fields of [`State::u`]: the speed of direction `d`.
pub(super) const SPEEDS: usize = 2;
/// Fields of [`Duals::data`], each followed by the same field of direction 1.
pub(super) const MASS: usize = 0;
pub(super) const MOMENTUM: usize = 2;
pub(super) const FLUX: usize = 4;
/// Half slope of the speed along `axis`: field `SLOPE + 2 * axis + d`.
pub(super) const SLOPE: usize = 6;
pub(super) const DUALS: usize = 10;

/// Depths and speeds, all zero outside `reach`.
pub(super) struct State {
    pub h: Vec<f64>,
    /// Depths at the end of the pass, before the average that gives `h`.
    pub ended: Vec<f64>,
    pub u: Vec<f64>,
    /// Speeds of the openings, each in the cell that its water leaves.
    pub openings: Vec<f64>,
    /// Wet cells of each row, in `h` or in `ended`.
    pub span: Vec<Span>,
    /// Columns that this state can influence within one pass.
    pub reach: Vec<Span>,
    /// Columns to clear before the buffer is written again.
    pub stale: Vec<Span>,
}

/// Face depth, momentum, discharge and speed slopes of a state. Zero outside `reach`.
pub(super) struct Duals {
    pub data: Vec<f64>,
    pub jets: Jets,
    pub reach: Vec<Span>,
}

pub(super) struct Frame {
    pub nx: usize,
    pub ny: usize,
    /// Padded row length.
    pub w: usize,
    pub rows: usize,
    pub dx: f64,
    pub bed: Vec<f64>,
    /// `g n^2` on both faces of each cell, laid out as [`State::u`]; empty without friction.
    pub rough: Vec<f64>,
    /// Faces of the sides: west, east, south, then north.
    pub bounds: Vec<Bound>,
    pub rivers: Vec<River>,
    /// Wave speed counted by condition (C3), over `sqrt(g h)`.
    pub wave: f64,
    pub openings: Openings,
    /// Ghost columns of the side faces that can bring water.
    fixed: Vec<Span>,
    /// Faces with an equation, by direction then row.
    moving: [Vec<Vec<Span>>; 2],
    halves: Halves,
}

/// Slope weights along a row: 1/2 where both neighbours exist, 0 elsewhere.
struct Halves {
    none: Vec<f64>,
    all: Vec<f64>,
    cells: Vec<f64>,
    faces: Vec<f64>,
}

impl Frame {
    pub fn new(setup: Setup) -> Result<Self, String> {
        let Setup {
            grid,
            bed,
            manning,
            sides,
        } = setup;
        let (nx, ny) = (grid.nx, grid.ny);
        if nx == 0 || ny == 0 || !(grid.dx > 0.0 && grid.dx.is_finite()) {
            return Err("the grid needs cells and a positive finite spacing".into());
        }
        if nx.checked_mul(ny) != Some(bed.len()) || bed.iter().any(|b| !b.is_finite()) {
            return Err("bed needs one finite value per cell".into());
        }
        if manning.len() != bed.len() || manning.iter().any(|n| !(*n >= 0.0 && n.is_finite())) {
            return Err("manning needs one finite value >= 0 per cell".into());
        }
        check([nx, ny], &sides)?;
        let (w, rows) = (nx + 4, ny + 4);
        let half = |first: usize, last: usize| -> Vec<f64> {
            let weight = |i| {
                if (first..=last).contains(&i) {
                    0.5
                } else {
                    0.0
                }
            };
            (0..w).map(weight).collect()
        };
        let mut frame = Self {
            nx,
            ny,
            w,
            rows,
            dx: grid.dx,
            bed: vec![0.0; w * rows],
            rough: Vec::new(),
            bounds: Vec::new(),
            rivers: Vec::new(),
            wave: wave([nx, ny], &sides),
            openings: Openings::default(),
            fixed: vec![EMPTY; rows],
            moving: [Vec::new(), Vec::new()],
            halves: Halves {
                none: vec![0.0; w],
                all: vec![0.5; w],
                cells: half(3, nx),
                faces: half(2, nx),
            },
        };
        let mut n = vec![0.0; w * rows];
        for j in 0..ny {
            let p = frame.cell(0, j);
            frame.bed[p..p + nx].copy_from_slice(&bed[j * nx..][..nx]);
            n[p..p + nx].copy_from_slice(&manning[j * nx..][..nx]);
        }
        let mut still = BTreeSet::new();
        for (side, conditions) in sides.iter().enumerate() {
            for (edge, condition) in frame.edges(side).zip(conditions) {
                frame.bed[edge.ghost] = frame.bed[edge.inside];
                n[edge.ghost] = n[edge.inside];
                if condition.entering(0.0).is_some() || matches!(condition, Side::Level { .. }) {
                    let (i, j) = (edge.ghost % w, edge.ghost / w);
                    frame.fixed[j] = union(frame.fixed[j], (i, i + 1));
                }
                if !condition.moves() {
                    still.insert((side / 2, edge.face));
                }
                frame.bounds.push(Bound {
                    side,
                    condition: *condition,
                    entering: None,
                    beyond: None,
                    edge,
                });
            }
        }
        let beside = (frame.bounds.iter()).map(|bound| {
            let inlet = Inlet {
                bed: frame.bed[bound.edge.inside],
                manning: n[bound.edge.inside],
                length: grid.dx,
            };
            (&bound.condition, inlet)
        });
        braked(beside.clone())?;
        frame.rivers = River::all(beside)?;
        frame.set_values(0.0)?;
        frame.moving = [0, 1].map(|d| {
            let row = |j| {
                split(
                    frame.faces(d, j),
                    still.range((d, j * w)..(d, (j + 1) * w)),
                    w,
                )
            };
            (0..rows).map(row).collect()
        });
        if manning.iter().any(|n| *n > 0.0) {
            frame.rough = vec![0.0; SPEEDS * w * rows];
            for p in 0..w * (rows - 1) {
                for (d, next) in [(0, p + 1), (1, p + w)] {
                    let mean = 0.5 * (n[p] + n[next]);
                    frame.rough[slot(w, SPEEDS, d, p)] = G * mean * mean;
                }
            }
            for bound in &frame.bounds {
                if bound.condition.drains() {
                    frame.rough[slot(w, SPEEDS, bound.axis(), bound.edge.face)] *= half_mass();
                }
            }
        }
        Ok(frame)
    }

    pub fn state(&self) -> State {
        State {
            h: vec![0.0; self.w * self.rows],
            ended: vec![0.0; self.w * self.rows],
            u: vec![0.0; SPEEDS * self.w * self.rows],
            openings: vec![0.0; self.openings.gaps.len()],
            span: vec![EMPTY; self.rows],
            reach: vec![EMPTY; self.rows],
            stale: vec![EMPTY; self.rows],
        }
    }

    pub fn duals(&self) -> Duals {
        Duals {
            data: vec![0.0; DUALS * self.w * self.rows],
            jets: Jets::new(&self.openings),
            reach: vec![EMPTY; self.rows],
        }
    }

    /// Weights along `axis` of the slopes of cells, or of faces across their own direction.
    pub fn cell_halves(&self, axis: usize, j: usize) -> &[f64] {
        match axis {
            0 => &self.halves.cells,
            _ if (3..=self.ny).contains(&j) => &self.halves.all,
            _ => &self.halves.none,
        }
    }

    /// Weights of the slopes of faces along their own direction, sides counting as neighbours.
    pub fn face_halves(&self, axis: usize, j: usize) -> &[f64] {
        match axis {
            0 => &self.halves.faces,
            _ if (2..=self.ny).contains(&j) => &self.halves.all,
            _ => &self.halves.none,
        }
    }

    pub fn cell(&self, i: usize, j: usize) -> usize {
        (j + 2) * self.w + i + 2
    }

    pub fn stride(&self, d: usize) -> usize {
        if d == 0 { 1 } else { self.w }
    }

    /// Columns of the cells in a padded row.
    pub fn cells(&self, j: usize) -> Span {
        if (2..self.ny + 2).contains(&j) {
            (2, self.nx + 2)
        } else {
            EMPTY
        }
    }

    /// Columns of the faces of direction `d` in a padded row, sides included.
    pub fn faces(&self, d: usize, j: usize) -> Span {
        if (2 - d..self.ny + 2).contains(&j) {
            (1 + d, self.nx + 2)
        } else {
            EMPTY
        }
    }

    /// As [`Self::faces`], without the walls and the imposed discharges, whose speed is zero:
    /// the runs of columns between these.
    pub fn moving(&self, d: usize, j: usize) -> &[Span] {
        &self.moving[d][j]
    }

    /// The same in both directions, each run with its own.
    pub fn runs(&self, j: usize) -> impl Iterator<Item = (usize, Span)> {
        (0..2).flat_map(move |d| self.moving[d][j].iter().map(move |run| (d, *run)))
    }

    /// Set `reach` from `span`: one cell further in every direction.
    pub fn spread(&self, x: &mut State) {
        for j in 0..self.rows {
            let mut near = EMPTY;
            for k in j.saturating_sub(1)..(j + 2).min(self.rows) {
                near = union(near, union(x.span[k], self.fixed[k]));
            }
            x.reach[j] = match near {
                EMPTY => EMPTY,
                (first, last) => (first - 1, last + 1),
            };
        }
    }

    /// Cells and faces met along a side: west, east, south, north.
    pub fn edges(&self, side: usize) -> impl Iterator<Item = Edge> + use<> {
        let (w, d, high) = (self.w, side / 2, side % 2 == 1);
        let (across, along) = if d == 0 { (1, w) } else { (w, 1) };
        let (across_count, along_count) = if d == 0 {
            (self.nx, self.ny)
        } else {
            (self.ny, self.nx)
        };
        (2..along_count + 2).map(move |k| {
            let line = k * along;
            if high {
                let inside = line + (across_count + 1) * across;
                Edge {
                    ghost: inside + across,
                    inside,
                    outer: inside + across,
                    face: inside,
                    inner: inside - across,
                }
            } else {
                let ghost = line + across;
                Edge {
                    ghost,
                    inside: ghost + across,
                    outer: ghost - across,
                    face: ghost,
                    inner: ghost + across,
                }
            }
        })
    }
}

/// A face of a side of the domain, with its condition.
pub(super) struct Bound {
    /// West, east, south or north.
    pub side: usize,
    pub condition: Side,
    /// Discharge imposed on the face, if any.
    pub entering: Option<Entering>,
    /// Water beyond an imposed level, if any.
    pub beyond: Option<Beyond>,
    pub edge: Edge,
}

impl Bound {
    /// Direction of the side.
    pub fn axis(&self) -> usize {
        self.side / 2
    }

    /// Sign of the inward normal.
    pub fn inward(&self) -> f64 {
        inward(self.side)
    }
}

/// Runs of the columns of `faces` between those of the faces `still`, in order.
fn split<'a>(
    (first, last): Span,
    still: impl Iterator<Item = &'a (usize, usize)>,
    w: usize,
) -> Vec<Span> {
    if first >= last {
        return Vec::new();
    }
    let mut runs = Vec::new();
    let mut from = first;
    for stop in still.map(|(_, face)| face % w).chain([last]) {
        if from < stop {
            runs.push((from, stop));
        }
        from = stop + 1;
    }
    runs
}

/// Padded indices around one side face. Faces carry the index of the cell that owns them.
pub(super) struct Edge {
    pub ghost: usize,
    pub inside: usize,
    /// Outer face of the ghost cell.
    pub outer: usize,
    pub face: usize,
    /// Face of the inside cell opposite to the side.
    pub inner: usize,
}

/// Index of field `f` of cell `p` in a buffer holding `n` fields per row.
pub(super) fn slot(w: usize, n: usize, f: usize, p: usize) -> usize {
    (p / w * n + f) * w + p % w
}

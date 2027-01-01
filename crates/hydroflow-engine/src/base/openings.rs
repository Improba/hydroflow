//! Declared structures: steps, weirs, dykes, gates and bridges.
//!
//! An opening conserves energy up to its narrowest section, where an ordinary face conserves
//! momentum. This file checks the data and finds every index once, so the loops over the grid
//! never ask whether a face carries a structure. The law itself is in `jets`.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::frame::{DUALS, FLUX, Frame, MASS, SLOPE, SPEEDS, slot};
use super::{Grid, Side};

/// Opening on one face. Several may share it, one above the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opening {
    /// 0: face between `(i - 1, j)` and `(i, j)`. 1: between `(i, j - 1)` and `(i, j)`.
    pub axis: usize,
    /// `(i, j)`, the cell after the face.
    pub cell: [usize; 2],
    /// Lowest elevation, m. The higher bed replaces it when it lies above.
    pub bottom: f64,
    /// Given bottom plus useful height, m. Infinite without ceiling. Not above the raised
    /// bottom: closed.
    pub top: f64,
    /// Share of free width times discharge coefficient, in `(0, 1.5]`.
    pub coefficient: f64,
    /// Unit direction of the jet.
    pub direction: [f64; 2],
}

impl Opening {
    fn check(&self, grid: Grid) -> Result<(), &'static str> {
        let Self {
            axis, cell: [i, j], ..
        } = *self;
        if axis > 1 {
            return Err("the axis must be 0 or 1");
        }
        if i >= grid.nx || j >= grid.ny || self.cell[axis] == 0 {
            return Err("the face must lie between two cells of the domain");
        }
        if !self.bottom.is_finite() || self.top.is_nan() || self.top == f64::NEG_INFINITY {
            return Err("the bottom must be finite, and the top finite or infinite upwards");
        }
        if !(self.coefficient > 0.0 && self.coefficient <= 1.5) {
            return Err("the coefficient must be in (0, 1.5]");
        }
        let [x, y] = self.direction;
        // Only what rounding leaves on a vector normalised in double precision.
        let gap = (x * x + y * y - 1.0).abs();
        if gap.is_nan() || gap > 1e-12 {
            return Err("the direction must be a unit vector");
        }
        Ok(())
    }
}

/// One opening, oriented towards the increasing index.
pub(super) struct Gap {
    pub face: usize,
    /// Cells before and after the face.
    pub cells: [usize; 2],
    /// Height of the bottom above each bed. Adding the bed to the depth first would round a thin
    /// overflow away at high altitude.
    pub sills: [f64; 2],
    /// Useful height, zero when nothing can pass.
    pub height: f64,
    pub coefficient: f64,
    /// Components of the direction along the axis, positive, and across it.
    pub along: f64,
    pub across: f64,
    /// For each cell, its face opposite to the opening, then its two faces across.
    pub near: [[Near; 3]; 2],
}

/// Face whose water reaches an opening.
pub(super) struct Near {
    pub flux: usize,
    pub speed: usize,
    /// Index in [`Frame::bounds`], when the face imposes its discharge.
    pub entry: Option<usize>,
}

/// Buffer positions of a face that carries openings.
pub(super) struct Face {
    pub speed: usize,
    pub flux: usize,
    pub mass: usize,
    pub column: usize,
}

/// Discharge of an ordinary face that leaves a cell beside an opening, whose depth has no slope.
pub(super) struct Flat {
    pub flux: usize,
    pub speed: usize,
    pub cell: usize,
    /// Sign of the speed that leaves the cell.
    pub sign: f64,
}

/// Speed slope that reads an opening.
pub(super) struct Slope {
    pub to: usize,
    pub speed: usize,
    pub step: usize,
    pub half: f64,
}

/// Ordinary face next to an opening in its own direction.
pub(super) struct Beside {
    pub column: usize,
    pub flux: usize,
    /// Discharge of the opening before this face, and of the one after it.
    pub jets: [Option<usize>; 2],
}

/// Ranges of [`Openings::faces`] and [`Openings::beside`] in one row, for one direction.
pub(super) struct Line {
    pub faces: Range<usize>,
    pub beside: Range<usize>,
}

#[derive(Default)]
pub(super) struct Openings {
    pub gaps: Vec<Gap>,
    pub faces: Vec<Face>,
    pub flats: Vec<Flat>,
    pub slopes: Vec<Slope>,
    pub beside: Vec<Beside>,
    /// By row and direction. Empty without openings.
    pub lines: Vec<[Line; 2]>,
    /// Cells whose waves are faster, with the factor of `g h`.
    pub wide: Vec<(usize, f64)>,
}

impl Openings {
    pub fn new(frame: &Frame, list: &[Opening]) -> Result<Self, String> {
        let grid = Grid {
            nx: frame.nx,
            ny: frame.ny,
            dx: frame.dx,
        };
        // Faces by axis and owner, the cell before them.
        let mut faces: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
        for (k, opening) in list.iter().enumerate() {
            let fail = |reason| format!("opening {k}: {reason}");
            opening.check(grid).map_err(fail)?;
            let after = frame.cell(opening.cell[0], opening.cell[1]);
            let owner = after - frame.stride(opening.axis);
            faces.entry((opening.axis, owner)).or_default().push(k);
        }
        let mut all = Self::default();
        let indices: BTreeMap<_, _> = faces.keys().zip(0..).map(|(key, n)| (*key, n)).collect();
        for opening in list {
            all.gaps.push(gap(frame, opening, &indices));
        }
        let strong = |key: &(usize, usize)| {
            faces
                .get(key)
                .is_some_and(|on| on.iter().any(|k| list[*k].coefficient > 1.0))
        };
        for (key, on) in &faces {
            for (n, a) in on.iter().enumerate() {
                for b in &on[..n] {
                    let low = raised(frame, &list[*a]).max(raised(frame, &list[*b]));
                    if low < list[*a].top.min(list[*b].top) {
                        return Err(format!("openings {b} and {a} overlap on their face"));
                    }
                }
            }
            if strong(key) && strong(&(key.0, key.1 + frame.stride(key.0))) {
                return Err(format!(
                    "opening {}: two successive faces cannot both have a coefficient above 1",
                    on[0]
                ));
            }
        }
        if !list.is_empty() {
            all.link(frame, &indices);
        }
        Ok(all)
    }

    /// Find what the faces of the openings change around them.
    fn link(&mut self, frame: &Frame, indices: &BTreeMap<(usize, usize), usize>) {
        let w = frame.w;
        let mut slopes = BTreeSet::new();
        let mut beside: BTreeMap<(usize, usize), [Option<usize>; 2]> = BTreeMap::new();
        for &(d, p) in indices.keys() {
            let (s, t) = (frame.stride(d), frame.stride(1 - d));
            let flux = slot(w, DUALS, FLUX + d, p);
            self.faces.push(Face {
                speed: slot(w, SPEEDS, d, p),
                flux,
                mass: slot(w, DUALS, MASS + d, p),
                column: p % w,
            });
            slopes.extend([p - s, p, p + s].map(|p| (d, d, p)));
            slopes.extend([p - t, p, p + t].map(|p| (d, 1 - d, p)));
            for (owner, cell, sign, place) in [(p - s, p, -1.0, 1), (p + s, p + s, 1.0, 0)] {
                if indices.contains_key(&(d, owner)) {
                    continue;
                }
                beside.entry((d, owner)).or_default()[place] = Some(flux);
                // The cells along a side never have a slope towards it.
                if side(frame, d, owner).is_none() {
                    self.flats.push(Flat {
                        flux: slot(w, DUALS, FLUX + d, owner),
                        speed: slot(w, SPEEDS, d, owner),
                        cell,
                        sign,
                    });
                }
            }
        }
        for (d, axis, p) in slopes {
            let (i, j) = (p % w, p / w);
            let half = match axis == d {
                true if indices.contains_key(&(d, p)) => 0.0,
                true => frame.face_halves(axis, j)[i],
                false => frame.cell_halves(axis, j)[i],
            };
            self.slopes.push(Slope {
                to: slot(w, DUALS, SLOPE + 2 * axis + d, p),
                speed: slot(w, SPEEDS, d, p),
                step: if axis == 0 { 1 } else { SPEEDS * w },
                half,
            });
        }
        // Maps are sorted by direction, then by row: each row has its faces side by side.
        let (owners, others): (Vec<_>, Vec<_>) = (
            indices.keys().copied().collect(),
            beside.keys().copied().collect(),
        );
        let range = |keys: &[(usize, usize)], d: usize, j: usize| {
            keys.partition_point(|key| *key < (d, j * w))
                ..keys.partition_point(|key| *key < (d, (j + 1) * w))
        };
        let line = |d, j| Line {
            faces: range(&owners, d, j),
            beside: range(&others, d, j),
        };
        self.lines = (0..frame.rows)
            .map(|j| [0, 1].map(|d| line(d, j)))
            .collect();
        for ((d, cell), jets) in beside {
            self.beside.push(Beside {
                column: cell % w,
                flux: slot(w, DUALS, FLUX + d, cell),
                jets,
            });
        }
        let mut widths = vec![0.0; self.faces.len()];
        for gap in self.gaps.iter().filter(|gap| gap.height > 0.0) {
            widths[gap.face] += gap.along * gap.coefficient;
        }
        let mut wide = BTreeMap::new();
        for gap in self.gaps.iter().filter(|gap| widths[gap.face] > 1.0) {
            for cell in gap.cells {
                let factor: &mut f64 = wide.entry(cell).or_default();
                *factor = factor.max(widths[gap.face]);
            }
        }
        self.wide = wide.into_iter().collect();
    }
}

/// Side of the domain that carries the face of direction `d` owned by cell `p`.
fn side(frame: &Frame, d: usize, p: usize) -> Option<usize> {
    let (k, count) = if d == 0 {
        (p % frame.w, frame.nx)
    } else {
        (p / frame.w, frame.ny)
    };
    match k {
        1 => Some(2 * d),
        _ if k == count + 1 => Some(2 * d + 1),
        _ => None,
    }
}

/// Bottom of an opening, not below the higher bed.
fn raised(frame: &Frame, opening: &Opening) -> f64 {
    let after = frame.cell(opening.cell[0], opening.cell[1]);
    let before = after - frame.stride(opening.axis);
    (opening.bottom)
        .max(frame.bed[before])
        .max(frame.bed[after])
}

fn gap(frame: &Frame, opening: &Opening, indices: &BTreeMap<(usize, usize), usize>) -> Gap {
    let d = opening.axis;
    let (s, t) = (frame.stride(d), frame.stride(1 - d));
    let after = frame.cell(opening.cell[0], opening.cell[1]);
    let before = after - s;
    let bottom = raised(frame, opening);
    let along = opening.direction[d];
    let near = |d: usize, p: usize| Near {
        flux: slot(frame.w, DUALS, FLUX + d, p),
        speed: slot(frame.w, SPEEDS, d, p),
        entry: side(frame, d, p).and_then(|side| {
            (frame.bounds.iter()).position(|bound| {
                let imposed = matches!(bound.condition, Side::Discharge { .. });
                imposed && bound.side == side && bound.edge.face == p
            })
        }),
    };
    let around = |cell, opposite| [near(d, opposite), near(1 - d, cell - t), near(1 - d, cell)];
    Gap {
        face: indices[&(d, before)],
        cells: [before, after],
        sills: [before, after].map(|cell| bottom - frame.bed[cell]),
        height: if along == 0.0 {
            0.0
        } else {
            (opening.top - bottom).max(0.0)
        },
        coefficient: opening.coefficient,
        along: along.abs(),
        across: opening.direction[1 - d] * if along < 0.0 { -1.0 } else { 1.0 },
        near: [around(before, before - s), around(after, after)],
    }
}

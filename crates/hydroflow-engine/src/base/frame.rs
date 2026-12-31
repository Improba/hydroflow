//! Padded grid, side conditions and the set of blocks that can move during a step.
//!
//! Arrays carry one ring of ghost cells. Block `p` groups the depth of cell `p`, the velocity
//! of its east face (direction 0) and the velocity of its north face (direction 1).

use super::{EPS, Setup, Side};

pub(super) const G: f64 = 9.81;
pub(super) const NONE: u32 = u32::MAX;
/// Fewest grid rows given to one parallel task.
pub(super) const ROWS: usize = 4;

/// Neighbour offsets `(di, dj)` that one block row can reach, in increasing index order.
pub(super) const OFFSETS: [(isize, isize); 10] = [
    (0, -1),
    (1, -1),
    (-1, 0),
    (0, 0),
    (1, 0),
    (2, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
    (0, 2),
];
/// Slot of the block itself in [`OFFSETS`].
pub(super) const DIAGONAL: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// No velocity unknown: wall or outside of the domain.
    Closed,
    /// No velocity unknown: imposed discharge.
    Inlet(bool),
    Inner,
    /// Side face carrying equation (B); `true` when the side lies at the high index.
    Level(bool),
    Free(bool),
}

impl Kind {
    /// The face carries a velocity unknown and equation (B).
    pub fn moves(self) -> bool {
        !matches!(self, Self::Closed | Self::Inlet(_))
    }

    pub fn high(self) -> bool {
        matches!(
            self,
            Self::Inlet(true) | Self::Level(true) | Self::Free(true)
        )
    }
}

pub(super) struct Frame {
    pub nx: usize,
    pub ny: usize,
    /// Padded row length.
    pub w: usize,
    pub dx: f64,
    pub bed: Vec<f64>,
    /// `g n^2` on the faces of each block.
    pub rough: Vec<[f64; 2]>,
    pub kind: Vec<[Kind; 2]>,
    pub sides: [Side; 4],
    pub sigma: [f64; 2],
}

impl Frame {
    pub fn new(setup: Setup) -> Result<Self, String> {
        let Setup {
            grid,
            bed,
            manning,
            sides,
            sigma,
        } = setup;
        let (nx, ny, w) = (grid.nx, grid.ny, grid.nx + 2);
        if nx == 0 || ny == 0 || !(grid.dx > 0.0 && grid.dx.is_finite()) {
            return Err("the grid needs cells and a positive finite spacing".into());
        }
        if (nx + 2).saturating_mul(ny + 2) >= NONE as usize {
            return Err("the grid has too many cells".into());
        }
        if bed.len() != nx * ny || bed.iter().any(|b| !b.is_finite()) {
            return Err("bed needs one finite value per cell".into());
        }
        if manning.len() != nx * ny || manning.iter().any(|n| !(*n >= 0.0 && n.is_finite())) {
            return Err("manning needs one finite value >= 0 per cell".into());
        }
        if !(sigma[0] < sigma[1] && sigma.iter().all(|s| s.is_finite())) {
            return Err("sigma needs two finite increasing bounds".into());
        }
        for side in &sides {
            let valid = match *side {
                Side::Wall | Side::Free => true,
                Side::Discharge { q, speed } => {
                    q >= 0.0 && q.is_finite() && speed.is_none_or(f64::is_finite)
                }
                Side::Level { eta, speed } => eta.is_finite() && speed.is_finite(),
            };
            if !valid {
                return Err("a side needs finite values, and a discharge must enter".into());
            }
        }
        let mut frame = Self {
            nx,
            ny,
            w,
            dx: grid.dx,
            bed: vec![0.0; w * (ny + 2)],
            rough: vec![[0.0; 2]; w * (ny + 2)],
            kind: vec![[Kind::Closed; 2]; w * (ny + 2)],
            sides,
            sigma,
        };
        let mut n = vec![0.0; w * (ny + 2)];
        for j in 0..ny {
            for i in 0..nx {
                let p = frame.cell(i, j);
                (frame.bed[p], n[p]) = (bed[j * nx + i], manning[j * nx + i]);
            }
        }
        for side in 0..4 {
            for (ghost, inside) in frame.side_cells(side) {
                (frame.bed[ghost], n[ghost]) = (frame.bed[inside], n[inside]);
            }
        }
        for p in 0..n.len() {
            for (d, s) in [(0, 1), (1, w)] {
                if p + s < n.len() {
                    frame.rough[p][d] = G * (0.5 * (n[p] + n[p + s])).powi(2);
                }
            }
        }
        for j in 0..ny {
            for i in 0..nx {
                let p = frame.cell(i, j);
                if i + 1 < nx {
                    frame.kind[p][0] = Kind::Inner;
                }
                if j + 1 < ny {
                    frame.kind[p][1] = Kind::Inner;
                }
            }
        }
        for side in 0..4 {
            let high = side % 2 == 1;
            let kind = match frame.sides[side] {
                Side::Wall => Kind::Closed,
                Side::Discharge { .. } => Kind::Inlet(high),
                Side::Level { .. } => Kind::Level(high),
                Side::Free => Kind::Free(high),
            };
            for (ghost, inside) in frame.side_cells(side) {
                frame.kind[ghost.min(inside)][side / 2] = kind;
            }
        }
        Ok(frame)
    }

    pub fn cell(&self, i: usize, j: usize) -> usize {
        (j + 1) * self.w + i + 1
    }

    pub fn len(&self) -> usize {
        self.bed.len()
    }

    pub fn stride(&self, d: usize) -> usize {
        if d == 0 { 1 } else { self.w }
    }

    pub fn inside(&self, p: usize) -> bool {
        let (i, j) = (p % self.w, p / self.w);
        (1..=self.nx).contains(&i) && (1..=self.ny).contains(&j)
    }

    /// `(ghost, inside)` cells along a side: west, east, south, north.
    pub fn side_cells(&self, side: usize) -> impl Iterator<Item = (usize, usize)> + use<> {
        let (w, nx, ny) = (self.w, self.nx, self.ny);
        let count = if side < 2 { ny } else { nx };
        (1..=count).map(move |k| match side {
            0 => (k * w, k * w + 1),
            1 => (k * w + nx + 1, k * w + nx),
            2 => (k, w + k),
            _ => ((ny + 1) * w + k, ny * w + k),
        })
    }

    /// Depth of the ghost cell facing an inside cell: only an imposed level has one.
    pub fn outside_depth(&self, side: usize, inside: usize) -> f64 {
        match self.sides[side] {
            Side::Level { eta, .. } => (eta - self.bed[inside]).max(0.0),
            _ => 0.0,
        }
    }
}

/// Blocks holding every unknown that can change while `open` cells alone may give water.
/// All other cells keep their depth and all other faces stay at rest.
#[derive(Default)]
pub(super) struct Active {
    /// Padded index of each block, increasing.
    pub cells: Vec<u32>,
    /// Range of `cells` in each padded grid row.
    pub rows: Vec<usize>,
    /// Compact index of the blocks at [`OFFSETS`], or [`NONE`].
    pub near: Vec<[u32; 10]>,
}

impl Active {
    pub fn new(frame: &Frame, open: &[bool], u: &[[f64; 2]]) -> Self {
        let (w, len) = (frame.w, frame.len());
        let mut mark = vec![false; len];
        for p in (0..len).filter(|&p| open[p]) {
            // The fifth neighbour owns faces at rest beside moving ones: the balance needs them.
            let corner = p.wrapping_sub(w + 1);
            for q in [
                corner,
                p.wrapping_sub(w),
                p.wrapping_sub(1),
                p,
                p + 1,
                p + w,
            ] {
                if q < len {
                    mark[q] = true;
                }
            }
        }
        // Water that moved before this step comes to rest where both cells are now closed.
        for (p, u) in u.iter().enumerate() {
            for d in (0..2).filter(|&d| u[d] != 0.0) {
                (mark[p], mark[p + frame.stride(d)]) = (true, true);
            }
        }
        for side in 0..4 {
            if matches!(frame.sides[side], Side::Discharge { .. }) {
                for (ghost, inside) in frame.side_cells(side) {
                    (mark[ghost], mark[inside]) = (true, true);
                }
            }
        }
        let mut position = vec![NONE; len];
        let (mut cells, mut rows) = (Vec::new(), vec![0]);
        for j in 0..frame.ny + 2 {
            for p in j * w..(j + 1) * w {
                if mark[p] {
                    position[p] = cells.len() as u32;
                    cells.push(p as u32);
                }
            }
            rows.push(cells.len());
        }
        let near = cells
            .iter()
            .map(|&p| {
                let (i, j) = ((p as usize % w) as isize, (p as usize / w) as isize);
                OFFSETS.map(|(di, dj)| {
                    let (i, j) = (i + di, j + dj);
                    if i < 0 || j < 0 || i >= w as isize || j >= (frame.ny + 2) as isize {
                        NONE
                    } else {
                        position[j as usize * w + i as usize]
                    }
                })
            })
            .collect();
        Self { cells, rows, near }
    }
}

/// A cell gives water during a step only if it held at least the start threshold.
pub(super) fn open_cells(h: &[f64]) -> Vec<bool> {
    h.iter().map(|&h| h >= EPS).collect()
}

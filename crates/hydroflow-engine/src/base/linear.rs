//! Linear solver: restarted GMRES, preconditioned by an incomplete block LU without fill.
//!
//! The matrix is sparse, nonsymmetric and has no useful sign. A direct factorisation costs
//! `O(n^1.5)` with 3 x 3 blocks: by operation count, minutes per Newton iteration at 1e6 cells.
//! During one step information crosses a number of cells set by the Courant number, not by the
//! size of the grid, so a local preconditioner is enough. This one is exact on a single row of
//! cells. GMRES never increases the residual. If it fails, the step is halved.
//!
//! The factorisation works on bands of rows cut from the system alone, and sums add fixed chunks in order, so
//! the result does not depend on the number of threads.

use rayon::prelude::*;

use super::{
    frame::{Active, DIAGONAL, NONE, OFFSETS},
    jacobian::{Block, System, Vector},
};

const RESTART: usize = 40;
const LIMIT: usize = 400;
const CHUNK: usize = 512;
/// Below this number of blocks, vector sums are not worth sharing between threads.
const SMALL: usize = 16 * CHUNK;
/// Bands of whole grid rows are factorised separately: at most `BANDS`, of at least `CHUNK`
/// blocks. They depend on the system alone.
const BANDS: usize = 32;

/// Slot reached by going through a lower slot, then through any slot of that block.
const FILL: [[usize; 10]; DIAGONAL] = fill_table();

const fn fill_table() -> [[usize; 10]; DIAGONAL] {
    let mut table = [[usize::MAX; 10]; DIAGONAL];
    let mut l = 0;
    while l < DIAGONAL {
        let mut s = 0;
        while s < 10 {
            let (i, j) = (OFFSETS[l].0 + OFFSETS[s].0, OFFSETS[l].1 + OFFSETS[s].1);
            let mut t = 0;
            while t < 10 {
                if OFFSETS[t].0 == i && OFFSETS[t].1 == j {
                    table[l][s] = t;
                }
                t += 1;
            }
            s += 1;
        }
        l += 1;
    }
    table
}

#[derive(Default)]
pub(super) struct Solver {
    factor: Vec<[Block; 10]>,
    basis: Vec<Vector>,
    cuts: Vec<usize>,
}

fn multiply(a: &Block, b: &Block) -> Block {
    let mut c = [0.0; 9];
    for i in 0..3 {
        for j in 0..3 {
            c[3 * i + j] = a[3 * i] * b[j] + a[3 * i + 1] * b[3 + j] + a[3 * i + 2] * b[6 + j];
        }
    }
    c
}

fn apply(a: &Block, x: &[f64; 3], y: &mut [f64; 3], sign: f64) {
    for i in 0..3 {
        y[i] += sign * (a[3 * i] * x[0] + a[3 * i + 1] * x[1] + a[3 * i + 2] * x[2]);
    }
}

/// Inverse by elimination with row pivoting. Far ahead of a wave speeds decay to 1e-200, and so
/// do the pivots: products of two of them would vanish. A singular block gives non finite
/// values, seen by the caller.
fn invert(a: &Block) -> Block {
    let mut rows = [0, 1, 2].map(|i| {
        let mut row = [a[3 * i], a[3 * i + 1], a[3 * i + 2], 0.0, 0.0, 0.0];
        row[3 + i] = 1.0;
        row
    });
    for k in 0..3 {
        for i in k + 1..3 {
            if rows[i][k].abs() > rows[k][k].abs() {
                rows.swap(i, k);
            }
        }
        let scale = 1.0 / rows[k][k];
        let pivot = rows[k].map(|v| v * scale);
        for (i, row) in rows.iter_mut().enumerate() {
            let factor = row[k];
            if i == k {
                *row = pivot;
            } else if factor != 0.0 {
                for (v, p) in row.iter_mut().zip(pivot) {
                    *v -= factor * p;
                }
            }
        }
    }
    let [a, b, c] = rows;
    [a[3], a[4], a[5], b[3], b[4], b[5], c[3], c[4], c[5]]
}

fn dot(a: &Vector, b: &Vector) -> f64 {
    let part = |(a, b): (&[[f64; 3]], &[[f64; 3]])| {
        a.iter()
            .zip(b)
            .map(|(a, b)| a[0] * b[0] + a[1] * b[1] + a[2] * b[2])
            .sum::<f64>()
    };
    if a.len() <= SMALL {
        return a.chunks(CHUNK).zip(b.chunks(CHUNK)).map(part).sum();
    }
    let parts: Vec<f64> = a
        .par_chunks(CHUNK)
        .zip(b.par_chunks(CHUNK))
        .map(part)
        .collect();
    parts.iter().sum()
}

fn add(y: &mut Vector, scale: f64, x: &Vector) {
    y.par_iter_mut()
        .zip(x)
        .with_min_len(SMALL / 2)
        .for_each(|(y, x)| {
            for i in 0..3 {
                y[i] += scale * x[i];
            }
        });
}

fn product(system: &System, active: &Active, x: &Vector, y: &mut Vector) {
    y.par_iter_mut()
        .zip(&system.blocks)
        .zip(&active.near)
        .with_min_len(CHUNK)
        .for_each(|((y, blocks), near)| {
            *y = [0.0; 3];
            for (block, &k) in blocks.iter().zip(near) {
                if k != NONE {
                    apply(block, &x[k as usize], y, 1.0);
                }
            }
        });
}

/// First block of each band, then the number of blocks.
fn cut(active: &Active) -> Vec<usize> {
    let total = active.cells.len();
    let least = CHUNK.max(total.div_ceil(BANDS));
    let mut cuts = vec![0];
    for &end in &active.rows {
        if end - cuts[cuts.len() - 1] >= least {
            cuts.push(end);
        }
    }
    if cuts[cuts.len() - 1] < total {
        cuts.push(total);
    }
    cuts
}

/// Split `values` into the bands, each with its first block index.
fn bands<'a, T>(cuts: &[usize], mut values: &'a mut [T]) -> Vec<(usize, &'a mut [T])> {
    cuts.windows(2)
        .map(|range| {
            let (band, rest) = std::mem::take(&mut values).split_at_mut(range[1] - range[0]);
            values = rest;
            (range[0], band)
        })
        .collect()
}

/// Correction of the unknowns from the scaled one.
fn scaled(mut y: Vector, system: &System) -> Vector {
    for (y, col) in y.iter_mut().zip(&system.col) {
        for i in 0..3 {
            y[i] *= col[i];
        }
    }
    y
}

impl Solver {
    fn factorise(&mut self, system: &System, active: &Active) {
        self.factor.resize(system.blocks.len(), [[0.0; 9]; 10]);
        self.cuts = cut(active);
        bands(&self.cuts, &mut self.factor)
            .into_par_iter()
            .for_each(|(from, factor)| {
                for k in 0..factor.len() {
                    let (done, rest) = factor.split_at_mut(k);
                    let (row, near) = (&mut rest[0], &active.near[from + k]);
                    *row = system.blocks[from + k];
                    for l in 0..DIAGONAL {
                        if near[l] == NONE || (near[l] as usize) < from {
                            continue;
                        }
                        let above = &done[near[l] as usize - from];
                        let ratio = multiply(&row[l], &above[DIAGONAL]);
                        for s in DIAGONAL + 1..10 {
                            if FILL[l][s] != usize::MAX {
                                let change = multiply(&ratio, &above[s]);
                                for (v, c) in row[FILL[l][s]].iter_mut().zip(change) {
                                    *v -= c;
                                }
                            }
                        }
                        row[l] = ratio;
                    }
                    row[DIAGONAL] = invert(&row[DIAGONAL]);
                }
            });
    }

    /// Solve `L U z = r` in place, band by band.
    fn precondition(&self, active: &Active, z: &mut Vector) {
        bands(&self.cuts, z).into_par_iter().for_each(|(from, z)| {
            for k in 0..z.len() {
                let (near, row) = (&active.near[from + k], &self.factor[from + k]);
                let mut value = z[k];
                for l in 0..DIAGONAL {
                    if near[l] != NONE && near[l] as usize >= from {
                        apply(&row[l], &z[near[l] as usize - from], &mut value, -1.0);
                    }
                }
                z[k] = value;
            }
            for k in (0..z.len()).rev() {
                let (near, row) = (&active.near[from + k], &self.factor[from + k]);
                let mut value = z[k];
                for s in DIAGONAL + 1..10 {
                    if near[s] != NONE && ((near[s] as usize) - from) < z.len() {
                        apply(&row[s], &z[near[s] as usize - from], &mut value, -1.0);
                    }
                }
                z[k] = [0.0; 3];
                apply(&row[DIAGONAL], &value, &mut z[k], 1.0);
            }
        });
    }

    /// Correction of the unknowns, with the residual reduced by `tolerance`, and the number of
    /// iterations; `None` when the iteration does not get there.
    pub fn solve(
        &mut self,
        system: &System,
        active: &Active,
        tolerance: f64,
    ) -> (Option<Vector>, usize) {
        self.factorise(system, active);
        let n = system.rhs.len();
        let mut y = system.start.clone();
        let (mut r, mut z) = (vec![[0.0; 3]; n], vec![[0.0; 3]; n]);
        let target = tolerance * dot(&system.rhs, &system.rhs).sqrt();
        let mut count = 0;
        loop {
            product(system, active, &y, &mut r);
            r.iter_mut().zip(&system.rhs).for_each(|(r, b)| {
                for i in 0..3 {
                    r[i] = b[i] - r[i];
                }
            });
            let norm = dot(&r, &r).sqrt();
            if norm <= target {
                return (Some(scaled(y, system)), count);
            }
            if count >= LIMIT || !norm.is_finite() {
                return (None, count);
            }
            // Hessenberg matrix kept triangular by Givens rotations.
            let (mut h, mut turns) = (Vec::<Vec<f64>>::new(), Vec::<(f64, f64)>::new());
            let mut g = vec![norm];
            self.keep(0, &r, 1.0 / norm);
            while h.len() < RESTART && count < LIMIT && g[h.len()].abs() > 0.5 * target {
                let m = h.len();
                z.copy_from_slice(&self.basis[m]);
                self.precondition(active, &mut z);
                product(system, active, &z, &mut r);
                count += 1;
                let mut column = Vec::with_capacity(m + 2);
                for v in &self.basis[..=m] {
                    let c = dot(v, &r);
                    add(&mut r, -c, v);
                    column.push(c);
                }
                let next = dot(&r, &r).sqrt();
                if !next.is_finite() {
                    return (None, count);
                }
                for (i, &(c, s)) in turns.iter().enumerate() {
                    let (a, b) = (column[i], column[i + 1]);
                    (column[i], column[i + 1]) = (c * a + s * b, c * b - s * a);
                }
                let size = (column[m] * column[m] + next * next).sqrt();
                if size == 0.0 {
                    return (None, count);
                }
                let (c, s) = (column[m] / size, next / size);
                column[m] = size;
                turns.push((c, s));
                g.push(-s * g[m]);
                g[m] *= c;
                h.push(column);
                if next == 0.0 {
                    break;
                }
                self.keep(m + 1, &r, 1.0 / next);
            }
            let (m, last) = (h.len(), g[h.len()]);
            for i in (0..m).rev() {
                let known: f64 = (i + 1..m).map(|k| h[k][i] * g[k]).sum();
                g[i] = (g[i] - known) / h[i][i];
            }
            z.fill([0.0; 3]);
            for (v, &c) in self.basis.iter().zip(&g[..m]) {
                add(&mut z, c, v);
            }
            self.precondition(active, &mut z);
            add(&mut y, 1.0, &z);
            // The recurrence gives the residual norm. Newton checks the true one.
            if last.abs() <= 0.5 * target {
                return (Some(scaled(y, system)), count);
            }
        }
    }

    fn keep(&mut self, m: usize, r: &Vector, scale: f64) {
        if self.basis.len() == m {
            self.basis.push(Vector::new());
        }
        self.basis[m].clear();
        self.basis[m].extend(r.iter().map(|r| r.map(|v| v * scale)));
    }
}

//! Conjugate gradients on the corners that carry pressure. The operator
//! behaves like 1 - (h/2)² times the Laplacian, so the iteration count depends
//! on depth over cell size and never on the length of the domain.
//!
//! Active corners are numbered from south to north, then from west to east.

use std::ops::Range;

use super::{
    mask::Mask,
    parallel::{Team, cut},
};
use crate::Real;

/// Corners in a block of the scalar products, and of the size of the right side.
/// Sums over fixed blocks do not depend on the number of workers.
const BLOCK: usize = 2048;
const HALF: usize = BLOCK / 2;
/// Fewer corners than this are quicker on one worker.
const ALONE: usize = 6000;
/// Corners whose equations are stored side by side. Sums, which run in order,
/// then overlap with the wide operations around them.
pub(super) const LANES: usize = 8;

/// Equations of consecutive corners of one row. The first index is the place of
/// a neighbour, from south-west to north-east, with the corner itself at 4.
#[derive(Clone, Copy, Default)]
pub(super) struct Chunk {
    pub weight: [[Real; LANES]; 9],
}

/// Corners of a chunk and their neighbours. An absent one has a zero weight and
/// the number of the corner itself.
#[derive(Clone, Copy, Default)]
pub(super) struct Link {
    pub start: u32,
    pub len: u32,
    /// All neighbours exist. The first of each row is then enough.
    pub whole: bool,
    pub at: [[u32; LANES]; 9],
}

#[derive(Default)]
pub(super) struct Work {
    /// First corner and first chunk of each row, then the totals.
    pub corners: Vec<usize>,
    pub pieces: Vec<usize>,
    pub chunks: Vec<Chunk>,
    pub links: Vec<Link>,
    /// Inverse of each corner's own weight.
    pub inverse: Vec<Real>,
    pub right: Vec<Real>,
    pub pressure: Vec<Real>,
    residual: Vec<Real>,
    scaled: Vec<Real>,
    image: Vec<Real>,
    /// First chunk of each block, then their total.
    blocks: Vec<usize>,
    parts: Vec<Part>,
}

/// Consecutive blocks for one worker, with a copy of the search direction that
/// covers the rows beside them.
#[derive(Default)]
struct Part {
    blocks: Range<usize>,
    reach: Range<usize>,
    search: Vec<Real>,
}

/// Chunks that hold the given corners of a row, whose bounds are multiples of
/// the lanes inside the row.
pub(super) fn pieces(row: Range<usize>) -> impl Iterator<Item = Range<usize>> {
    let chunks = if row.is_empty() {
        0..0
    } else {
        row.start / LANES..row.end.div_ceil(LANES)
    };
    chunks.map(move |at| row.start.max(at * LANES)..row.end.min((at + 1) * LANES))
}

/// Product of consecutive chunks with a search whose first value has the given
/// number. Returns the scalar product of both.
fn multiply(
    chunks: &[Chunk],
    links: &[Link],
    search: &[Real],
    first: usize,
    out: &mut [Real],
) -> Real {
    let mut sum = 0.0;
    let mut done = 0;
    for (Chunk { weight }, link) in chunks.iter().zip(links) {
        let own = &search[link.start as usize - first..][..link.len as usize];
        let mut image = [0.0; LANES];
        if link.whole {
            for row in 0..3 {
                let start = link.at[3 * row][0] as usize - first;
                let q = &search[start..start + LANES + 2];
                for side in 0..3 {
                    let (weight, q) = (&weight[3 * row + side], &q[side..side + LANES]);
                    for i in 0..LANES {
                        image[i] += weight[i] * q[i];
                    }
                }
            }
        } else {
            for (i, image) in image[..own.len()].iter_mut().enumerate() {
                for (weight, at) in weight.iter().zip(&link.at) {
                    *image += weight[i] * search[at[i] as usize - first];
                }
            }
        }
        let out = &mut out[done..done + own.len()];
        for ((out, image), own) in out.iter_mut().zip(image).zip(own) {
            *out = image;
            sum += own * image;
        }
        done += own.len();
    }
    sum
}

impl Work {
    /// Number the active corners. Returns how many there are.
    pub fn number(&mut self, corners: &Mask, team: Team) -> usize {
        let (mut count, mut chunks) = (0, 0);
        self.corners.clear();
        self.pieces.clear();
        for j in 0..corners.rows() {
            self.corners.push(count);
            self.pieces.push(chunks);
            let row = count..count + corners.load(j);
            count = row.end;
            chunks += pieces(row).count();
        }
        self.corners.push(count);
        self.pieces.push(chunks);
        self.chunks.resize(chunks, Chunk::default());
        self.links.resize(chunks, Link::default());
        for field in [
            &mut self.inverse,
            &mut self.right,
            &mut self.pressure,
            &mut self.residual,
            &mut self.scaled,
            &mut self.image,
        ] {
            field.resize(count, 0.0);
        }
        self.divide(count, team);
        count
    }

    /// Share the blocks out.
    fn divide(&mut self, count: usize, team: Team) {
        let blocks = count.div_ceil(BLOCK);
        let parts = if team.0 == 1 || count < ALONE {
            blocks.min(1)
        } else {
            blocks.min(3 * team.0)
        };
        let rows = self.corners.len() - 1;
        // The row of a corner is the last one that starts no later.
        let row = |n: usize| self.corners[..rows].partition_point(|&start| start <= n) - 1;
        self.blocks.clear();
        for n in (0..count).step_by(BLOCK) {
            let j = row(n);
            let place = n / LANES - self.corners[j] / LANES;
            self.blocks.push(self.pieces[j] + place);
        }
        self.blocks.push(self.pieces[rows]);
        self.parts.resize_with(parts, Part::default);
        for (at, part) in self.parts.iter_mut().enumerate() {
            part.blocks = at * blocks / parts..(at + 1) * blocks / parts;
            let last = (part.blocks.end * BLOCK).min(count) - 1;
            let (south, north) = (row(part.blocks.start * BLOCK), row(last));
            part.reach = self.corners[south.max(1) - 1]..self.corners[(north + 2).min(rows)];
            part.search.clear();
            part.search.resize(part.reach.len(), 0.0);
        }
    }

    /// Solve from the given pressure. Returns the number of iterations.
    pub fn solve(&mut self, team: Team) -> Result<usize, String> {
        let count = self.pressure.len();
        let (inverse, right) = (&self.inverse, &self.right);
        let parts = &mut self.parts;
        let ends: Vec<usize> = parts
            .iter()
            .map(|part| (part.blocks.end * BLOCK).min(count))
            .collect();
        let corners = |block: usize| block * BLOCK..((block + 1) * BLOCK).min(count);
        // Product over a block, with a search that starts at the given corner.
        let multiply = |block: usize, search: &[Real], first: usize, image: &mut [Real]| {
            let own = self.blocks[block]..self.blocks[block + 1];
            multiply(
                &self.chunks[own.clone()],
                &self.links[own],
                search,
                first,
                image,
            )
        };
        let guess = &self.pressure;
        let tasks = parts
            .iter()
            .zip(cut(&mut self.image, &ends))
            .zip(cut(&mut self.residual, &ends))
            .zip(cut(&mut self.scaled, &ends))
            .collect();
        let starts = team.run(tasks, |(((part, image), r), z)| {
            let first = part.blocks.start * BLOCK;
            let start = part.blocks.clone().map(|block| {
                let own = corners(block);
                multiply(block, guess, 0, &mut image[own.start - first..]);
                let (mut sizes, mut power) = ([0.0; 2], 0.0);
                for n in own {
                    let i = n - first;
                    sizes[n % BLOCK / HALF] += right[n] * right[n] * inverse[n];
                    r[i] = right[n] - image[i];
                    z[i] = r[i] * inverse[n];
                    power += r[i] * z[i];
                }
                (sizes, power)
            });
            start.collect::<Vec<_>>()
        });
        let starts = || starts.iter().flatten();
        let size: Real = starts().flat_map(|(sizes, _)| sizes).sum();
        let mut power: Real = starts().map(|(_, power)| power).sum();
        // Squared norms: the relative residual falls to 1e-6.
        // The floor is about 1e-9 m²/s² of pressure.
        let goal = size * 1e-12 + 1e-20 * count as Real;
        let mut keep = 0.0;
        for turn in 0..2000 {
            if !power.is_finite() {
                break;
            }
            if power <= goal {
                return Ok(turn);
            }
            let scaled = &self.scaled;
            let tasks = parts.iter_mut().zip(cut(&mut self.image, &ends)).collect();
            let curves = team.run(tasks, |(part, image)| {
                let (first, from) = (part.blocks.start * BLOCK, part.reach.start);
                for (p, z) in part.search.iter_mut().zip(&scaled[part.reach.clone()]) {
                    *p = z + keep * *p;
                }
                let curve = part.blocks.clone().map(|block| {
                    multiply(
                        block,
                        &part.search,
                        from,
                        &mut image[block * BLOCK - first..],
                    )
                });
                curve.collect::<Vec<_>>()
            });
            let curve: Real = curves.iter().flatten().sum();
            let step = power / curve;
            let image = &self.image;
            let tasks = parts
                .iter()
                .zip(cut(&mut self.pressure, &ends))
                .zip(cut(&mut self.residual, &ends))
                .zip(cut(&mut self.scaled, &ends))
                .collect();
            let powers = team.run(tasks, |(((part, q), r), z)| {
                let (first, from) = (part.blocks.start * BLOCK, part.reach.start);
                let power = part.blocks.clone().map(|block| {
                    let own = corners(block);
                    let here = own.start - first..own.end - first;
                    let search = &part.search[own.start - from..own.end - from];
                    let mut sum = 0.0;
                    let new = q[here.clone()].iter_mut().zip(&mut r[here.clone()]);
                    let old = search.iter().zip(&image[own.clone()]).zip(&inverse[own]);
                    for (((q, r), z), ((p, a), inverse)) in new.zip(&mut z[here]).zip(old) {
                        *q += step * p;
                        *r -= step * a;
                        *z = *r * inverse;
                        sum += *r * *z;
                    }
                    sum
                });
                power.collect::<Vec<_>>()
            });
            let next: Real = powers.iter().flatten().sum();
            keep = next / power;
            power = next;
        }
        Err(format!(
            "the pressure solve on {count} corners did not converge"
        ))
    }
}

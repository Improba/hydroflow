//! Exact support of the parallel stencil. No wetting threshold applies here.
//!
//! Two zero depths always take the emergent-step branch (the precomputed
//! bed differences are finite). Its four outputs are +0. With four such
//! faces and finite positive step ratios, a +0 cell keeps h = +0, passes
//! the outflow check and projects to (+0,+0) discharge. Process -0 depth
//! normally, along with every positive film. Always visit the perimeter:
//! open faces have their own fluxes and periodic seams may bring in water.
//!
//! Before each sweep the alternate state holds the preceding step's input
//! and the face arrays hold its fluxes. Include the preceding support too:
//! any retired entries get overwritten once before we skip them. At startup
//! (also on leaving repeated-line reuse), refresh the whole grid once.

use super::state::Grid;
use crate::Real;

pub(super) const WIDTH: usize = u64::BITS as usize;
pub(super) const WORDS: usize = Grid::BLOCK / WIDTH;
const _: () = assert!(Grid::BLOCK.is_multiple_of(WIDTH));

#[derive(Clone, Copy)]
pub(super) struct Word {
    current: u64,
    touched: u64,
}

impl Word {
    pub fn refresh(&mut self, depths: &[Real]) -> u64 {
        if depths.iter().fold(0_u64, |bits, h| bits | h.to_bits()) == 0 {
            self.touched = self.current;
            self.current = 0;
            return 0;
        }
        let mut bits = 0;
        for (i, h) in depths.iter().enumerate() {
            bits |= u64::from(h.to_bits() != 0) << i;
        }
        self.touched = self.current | bits;
        self.current = bits;
        bits
    }
}

pub(super) struct Active {
    pub words: Vec<Word>,
    pub maxima: Vec<[Real; 2]>,
}

impl Active {
    pub fn new(cells: usize) -> Self {
        let full = Word {
            current: !0,
            touched: !0,
        };
        Self {
            words: vec![full; cells.div_ceil(WIDTH)],
            maxima: vec![[0.0; 2]; cells.div_ceil(Grid::BLOCK)],
        }
    }

    /// The low bit refers to cell i, even for an unaligned row start.
    fn window(&self, i: usize) -> u64 {
        let j = i / WIDTH;
        let shift = i % WIDTH;
        let bits = self.words[j].touched >> shift;
        if shift == 0 || j + 1 == self.words.len() {
            bits
        } else {
            bits | (self.words[j + 1].touched << (WIDTH - shift))
        }
    }

    pub fn faces(&self, start: usize, len: usize, stride: usize) -> impl Iterator<Item = usize> {
        indices(len, move |j| {
            self.window(start + j) | self.window(start + j + stride)
        })
    }

    pub fn cells(&self, row: usize, grid: &Grid) -> impl Iterator<Item = usize> {
        let nx = grid.nx;
        indices(nx, move |j| {
            if row == 0 || row + 1 == grid.ny {
                return !0;
            }
            let i = row * nx + j;
            // Windows can cross a row edge only at a perimeter cell,
            // which must be processed in any case.
            let mut bits = self.window(i)
                | self.window(i - 1)
                | self.window(i + 1)
                | self.window(i - nx)
                | self.window(i + nx);
            if j == 0 {
                bits |= 1;
            }
            if nx - j <= WIDTH {
                bits |= 1 << (nx - j - 1);
            }
            bits
        })
    }
}

/// Iterate the set bits in increasing order, including a partial final word.
fn indices(len: usize, mask: impl Fn(usize) -> u64) -> impl Iterator<Item = usize> {
    (0..len).step_by(WIDTH).flat_map(move |j| {
        let bits = mask(j) & (u64::MAX >> WIDTH.saturating_sub(len - j));
        offsets(bits).map(move |bit| j + bit)
    })
}

pub(super) fn offsets(mut bits: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if bits == 0 {
            return None;
        }
        let i = bits.trailing_zeros() as usize;
        bits &= bits - 1;
        Some(i)
    })
}

//! Sets of cells or corners, one bit each. Every row starts on a new word, and
//! bits past its end stay clear.

use std::ops::Range;

const WIDTH: usize = u64::BITS as usize;

#[derive(Clone, Default, PartialEq)]
pub(super) struct Mask {
    len: usize,
    /// Words in a row.
    pub width: usize,
    pub words: Vec<u64>,
}

impl Mask {
    pub fn new(len: usize, rows: usize) -> Self {
        let width = len.div_ceil(WIDTH);
        Self {
            len,
            width,
            words: vec![0; width * rows],
        }
    }

    pub fn from_fn(len: usize, rows: usize, on: impl Fn(usize) -> bool) -> Self {
        let mut mask = Self::new(len, rows);
        for at in (0..len * rows).filter(|&at| on(at)) {
            set(&mut mask.words[at / len * mask.width..], at % len);
        }
        mask
    }

    pub fn rows(&self) -> usize {
        self.words.len() / self.width
    }

    pub fn row(&self, j: usize) -> &[u64] {
        &self.words[j * self.width..(j + 1) * self.width]
    }

    pub fn has(&self, i: usize, j: usize) -> bool {
        has(self.row(j), i)
    }

    /// One flag for each member of the grid, in order.
    pub fn flags(&self) -> impl Iterator<Item = bool> + '_ {
        (0..self.rows()).flat_map(move |j| (0..self.len).map(move |i| self.has(i, j)))
    }

    pub fn count(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }

    pub fn load(&self, j: usize) -> usize {
        self.row(j).iter().map(|w| w.count_ones() as usize).sum()
    }

    /// Replace each row by the words that a function gives for it.
    pub fn fill<F: Fn(usize) -> u64>(&mut self, words: impl Fn(usize) -> F) {
        let last = u64::MAX >> (WIDTH * self.width - self.len);
        for (j, row) in self.words.chunks_exact_mut(self.width).enumerate() {
            let word = words(j);
            for (w, out) in row.iter_mut().enumerate() {
                *out = word(w);
            }
            row[self.width - 1] &= last;
        }
    }

    /// Become the other set with the four neighbours of each member.
    pub fn spread(&mut self, from: &Self) {
        let last = from.rows() - 1;
        self.fill(|j| {
            // Rows outside the grid count as their neighbour.
            let (south, north) = (from.row(j.max(1) - 1), from.row((j + 1).min(last)));
            let row = from.row(j);
            move |w| row[w] | south[w] | north[w] | up(row, w) | down(row, w)
        });
    }

    pub fn runs(&self, j: usize) -> Runs<impl Fn(usize) -> u64> {
        let row = self.row(j);
        runs(row.len(), move |w| row[w])
    }
}

pub(super) fn set(row: &mut [u64], i: usize) {
    row[i / WIDTH] |= 1 << (i % WIDTH);
}

pub(super) fn has(row: &[u64], i: usize) -> bool {
    row[i / WIDTH] >> (i % WIDTH) & 1 != 0
}

/// Word of a row moved by one place towards higher columns.
pub(super) fn up(row: &[u64], w: usize) -> u64 {
    row[w] << 1 | if w > 0 { row[w - 1] >> (WIDTH - 1) } else { 0 }
}

/// Word of a row moved by one place towards lower columns.
pub(super) fn down(row: &[u64], w: usize) -> u64 {
    row[w] >> 1 | row.get(w + 1).map_or(0, |next| next << (WIDTH - 1))
}

/// Consecutive columns of a row given word by word, in increasing order.
pub(super) fn runs<F: Fn(usize) -> u64>(width: usize, word: F) -> Runs<F> {
    let bits = if width > 0 { word(0) } else { 0 };
    Runs {
        word,
        width,
        at: 0,
        bits,
    }
}

pub(super) struct Runs<F> {
    word: F,
    width: usize,
    at: usize,
    /// What is left of the current word.
    bits: u64,
}

impl<F: Fn(usize) -> u64> Iterator for Runs<F> {
    type Item = Range<usize>;

    #[inline]
    fn next(&mut self) -> Option<Range<usize>> {
        while self.bits == 0 {
            self.at += 1;
            if self.at >= self.width {
                return None;
            }
            self.bits = (self.word)(self.at);
        }
        let start = self.at * WIDTH + self.bits.trailing_zeros() as usize;
        loop {
            // Filling the bits below the run leaves its end as the first zero.
            let end = (!(self.bits | (self.bits - 1))).trailing_zeros() as usize;
            if end < WIDTH {
                self.bits &= u64::MAX << end;
                return Some(start..self.at * WIDTH + end);
            }
            self.at += 1;
            self.bits = if self.at < self.width {
                (self.word)(self.at)
            } else {
                0
            };
            if self.bits & 1 == 0 {
                return Some(start..self.at * WIDTH);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Mask;

    #[test]
    fn runs_and_neighbours_match_a_plain_scan() {
        for len in [1, 5, 63, 64, 65, 130, 192] {
            for density in [1, 3, 7, 8] {
                let mut seed = len as u32 + density;
                let cells: Vec<bool> = (0..3 * len)
                    .map(|_| {
                        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        seed >> 29 < density
                    })
                    .collect();
                let mask = Mask::from_fn(len, 3, |at| cells[at]);
                assert!(mask.flags().eq(cells.iter().copied()));
                assert_eq!(mask.count(), cells.iter().filter(|&&on| on).count());
                let mut wide = Mask::new(len, 3);
                wide.spread(&mask);
                for j in 0..3 {
                    let runs: Vec<_> = mask.runs(j).collect();
                    assert!(runs.windows(2).all(|r| r[0].end < r[1].start));
                    let found: Vec<usize> = runs.into_iter().flatten().collect();
                    let plain = (0..len).filter(|i| cells[j * len + i]);
                    assert!(plain.eq(found));
                    for i in 0..len {
                        let near = |x: usize, y: usize| x < len && y < 3 && cells[y * len + x];
                        let any = near(i, j)
                            || near(i.wrapping_sub(1), j)
                            || near(i + 1, j)
                            || near(i, j.wrapping_sub(1))
                            || near(i, j + 1);
                        assert_eq!(wide.has(i, j), any);
                    }
                }
            }
        }
    }
}

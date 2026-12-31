//! Work shared between the workers of one integration. Each result depends on
//! its own inputs only, never on how the rows were divided.

use std::ops::Range;

use rayon::prelude::*;

/// Number of workers. One worker stays on the caller's thread.
#[derive(Clone, Copy)]
pub(super) struct Team(pub usize);

impl Team {
    /// Divide all rows into consecutive bands of similar load, none much lighter
    /// than the grain. Several per worker even out cores of different speeds.
    pub fn bands(
        self,
        rows: usize,
        grain: usize,
        load: impl Fn(usize) -> usize,
    ) -> Vec<Range<usize>> {
        if self.0 == 1 {
            return std::iter::once(0..rows).collect();
        }
        let loads: Vec<usize> = (0..rows).map(load).collect();
        let total: usize = loads.iter().sum();
        let count = (total / grain).clamp(1, SHARES * self.0);
        let mut bands = Vec::with_capacity(count);
        let (mut start, mut sum) = (0, 0);
        for (j, load) in loads.into_iter().enumerate() {
            // Close a band where its end comes nearest to an equal share.
            let goal = (bands.len() + 1) * total;
            if j > start && bands.len() + 1 < count && (2 * sum + load) * count > 2 * goal {
                bands.push(start..j);
                start = j;
            }
            sum += load;
        }
        bands.push(start..rows);
        bands
    }

    /// Run each task once and return the results in order.
    pub fn run<T: Send, R: Send>(
        self,
        tasks: Vec<T>,
        visit: impl Fn(T) -> R + Send + Sync,
    ) -> Vec<R> {
        if self.0 == 1 || tasks.len() < 2 {
            tasks.into_iter().map(visit).collect()
        } else {
            tasks.into_par_iter().with_max_len(1).map(visit).collect()
        }
    }
}

/// Bands per worker.
const SHARES: usize = 3;

/// The rows of each band, from an array with that many values per row. It may
/// lack the last row.
pub(super) fn split<'a, T>(
    data: &'a mut [T],
    width: usize,
    bands: &[Range<usize>],
) -> impl Iterator<Item = &'a mut [T]> {
    let len = data.len();
    slices(
        data,
        bands.iter().map(move |band| (band.end * width).min(len)),
    )
}

/// Consecutive slices of an array with the given ends.
pub(super) fn cut<'a, T>(data: &'a mut [T], ends: &[usize]) -> impl Iterator<Item = &'a mut [T]> {
    slices(data, ends.iter().copied())
}

fn slices<T>(
    mut data: &mut [T],
    ends: impl Iterator<Item = usize>,
) -> impl Iterator<Item = &mut [T]> {
    let mut start = 0;
    ends.map(move |end| {
        let size = end - std::mem::replace(&mut start, end);
        let (head, tail) = std::mem::take(&mut data).split_at_mut(size);
        data = tail;
        head
    })
}

#[cfg(test)]
mod tests {
    use super::Team;

    #[test]
    fn bands_cover_all_rows_once_with_similar_loads() {
        for (workers, rows, grain) in [(1, 9, 1), (4, 1, 10), (4, 100, 10), (8, 5, 1), (3, 40, 1)] {
            let load = |j: usize| (j * 7919) % 13;
            let bands = Team(workers).bands(rows, grain, load);
            assert_eq!((bands[0].start, bands.last().unwrap().end), (0, rows));
            assert!(bands.windows(2).all(|b| b[0].end == b[1].start));
            assert!(bands.iter().all(|b| !b.is_empty()));
            let total: usize = (0..rows).map(load).sum();
            for band in &bands {
                let sum: usize = band.clone().map(load).sum();
                assert!(sum <= total / bands.len() + 26);
            }
        }
        assert_eq!(Team(4).bands(20, 100, |_| 0).len(), 1);
    }
}

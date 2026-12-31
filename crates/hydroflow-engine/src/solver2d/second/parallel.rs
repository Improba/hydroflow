//! Block operations with the same arithmetic on one worker or several.

use crate::Real;
use rayon::prelude::*;

/// Fixed block for sums, so that they never depend on the number of workers.
const BLOCK: usize = 2048;

/// Whether this integration owns a pool. One worker stays on the caller's thread.
#[derive(Clone, Copy)]
pub(super) struct Team(pub bool);

impl Team {
    /// Visit consecutive chunks, each owned by one worker.
    pub fn chunks<T: Send>(
        self,
        data: &mut [T],
        size: usize,
        visit: impl Fn(usize, &mut [T]) + Send + Sync,
    ) {
        if self.0 {
            data.par_chunks_mut(size)
                .with_min_len(3)
                .enumerate()
                .for_each(|(i, chunk)| visit(i, chunk));
        } else {
            for (i, chunk) in data.chunks_mut(size).enumerate() {
                visit(i, chunk);
            }
        }
    }

    /// Visit fixed blocks and give the start of each.
    pub fn blocks<T: Send>(self, data: &mut [T], visit: impl Fn(usize, &mut [T]) + Send + Sync) {
        self.chunks(data, BLOCK, |i, chunk| visit(i * BLOCK, chunk));
    }

    /// Results of each index, in order.
    pub fn collect<R: Send>(
        self,
        count: usize,
        visit: impl Fn(usize) -> R + Send + Sync,
    ) -> Vec<R> {
        if self.0 {
            (0..count)
                .into_par_iter()
                .with_min_len(3)
                .map(visit)
                .collect()
        } else {
            (0..count).map(visit).collect()
        }
    }

    /// Visit the same fixed block of several fields and sum the results in order.
    pub fn sweep<const N: usize>(
        self,
        fields: [&mut [Real]; N],
        visit: impl Fn(usize, [&mut [Real]; N]) -> Real + Send + Sync,
    ) -> Real {
        let count = fields[0].len().div_ceil(BLOCK);
        let mut parts = fields.map(|field| field.chunks_mut(BLOCK));
        let blocks: Vec<_> = (0..count)
            .map(|i| {
                let part = parts.each_mut().map(|p| p.next().expect("equal lengths"));
                (i * BLOCK, part)
            })
            .collect();
        let sums: Vec<Real> = if self.0 {
            blocks
                .into_par_iter()
                .map(|(start, part)| visit(start, part))
                .collect()
        } else {
            blocks
                .into_iter()
                .map(|(start, part)| visit(start, part))
                .collect()
        };
        sums.into_iter().sum()
    }

    pub fn dot(self, a: &[Real], b: &[Real]) -> Real {
        self.collect(a.len().div_ceil(BLOCK), |i| {
            let span = i * BLOCK..((i + 1) * BLOCK).min(a.len());
            a[span.clone()]
                .iter()
                .zip(&b[span])
                .map(|(x, y)| x * y)
                .sum::<Real>()
        })
        .into_iter()
        .sum()
    }
}

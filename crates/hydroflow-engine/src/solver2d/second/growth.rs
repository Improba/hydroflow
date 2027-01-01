//! Growth of the enriched region around the cells that ask for it.

use super::{
    super::state::Grid,
    mask::{Mask, down, runs, set, up},
};
use crate::Real;

/// Spread each reach to all cells within that distance along both axes, and add
/// these to the found cells. All others hold a reach of minus one.
pub(super) fn grow(reach: &mut [Real], found: &mut Mask, grid: &Grid) {
    let (nx, ny, words) = (grid.nx, grid.ny, found.width);
    // A tiny slack keeps whole numbers of cells whole.
    let [dx, dy, diagonal] =
        [grid.dx, grid.dy, grid.dx.max(grid.dy)].map(|cost| cost * (1.0 - 1e-9));
    let less = |reach: Real, cost: Real| {
        let left = reach - cost;
        if left >= 0.0 { left } else { -1.0 }
    };
    // One pass to the north-east, then one back.
    for forward in [true, false] {
        for step in 0..ny {
            let turn = |at: usize, len: usize| if forward { at } else { len - 1 - at };
            let j = turn(step, ny);
            let last = (step > 0).then(|| turn(step - 1, ny));
            // Only covered cells and those beside the last row can change, then
            // those that follow them in this row.
            let row = found.row(j);
            let word = |w: usize| {
                let beside = |last| {
                    let last = found.row(last);
                    last[w] | up(last, w) | down(last, w)
                };
                row[w] | last.map_or(0, beside)
            };
            let mut spans: Vec<_> = runs(words, word)
                .map(|run| run.start..run.end.min(nx))
                .filter(|run| !run.is_empty())
                .collect();
            if !forward {
                spans.reverse();
                for span in &mut spans {
                    *span = nx - span.end..nx - span.start;
                }
            }
            let mut at = 0;
            for span in spans {
                at = at.max(span.start);
                let mut covered = false;
                while at < nx && (at < span.end || covered) {
                    let i = turn(at, nx);
                    let mut best = reach[j * nx + i];
                    if at > 0 {
                        best = best.max(less(reach[j * nx + turn(at - 1, nx)], dx));
                    }
                    if let Some(last) = last {
                        best = best.max(less(reach[last * nx + i], dy));
                        for i in i.saturating_sub(1)..(i + 2).min(nx) {
                            best = best.max(less(reach[last * nx + i], diagonal));
                        }
                    }
                    reach[j * nx + i] = best;
                    covered = best >= 0.0;
                    if covered {
                        set(&mut found.words[j * words..], i);
                    }
                    at += 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hydroflow_model::hydraulic::{HydraulicStudy, Stop};

    /// The same two passes over every cell.
    fn plain(reach: &mut [Real], nx: usize, ny: usize, [dx, dy]: [Real; 2]) {
        let steps = [
            (1, 0, dx),
            (0, 1, dy),
            (1, 1, dx.max(dy)),
            (-1, 1, dx.max(dy)),
        ];
        for sign in [1, -1] {
            for at in 0..nx * ny {
                let c = if sign > 0 { at } else { nx * ny - 1 - at };
                let (i, j) = ((c % nx) as isize, (c / nx) as isize);
                for (di, dj, cost) in steps {
                    let (x, y) = (i - sign * di, j - sign * dj);
                    if (0..nx as isize).contains(&x) && (0..ny as isize).contains(&y) {
                        let left = reach[y as usize * nx + x as usize] - cost * (1.0 - 1e-9);
                        reach[c] = reach[c].max(if left >= 0.0 { left } else { -1.0 });
                    }
                }
            }
        }
    }

    #[test]
    fn growth_matches_a_visit_of_every_cell() {
        let mut seed = 11_u32;
        let mut next = |n: u32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) % n
        };
        for (nx, ny) in [(1, 9), (70, 1), (70, 40), (64, 20)] {
            let zero = vec![0.0; nx * ny];
            let study = HydraulicStudy {
                schema_version: 1,
                nx,
                ny,
                dx: 2.0,
                dy: 3.0,
                gravity: 9.81,
                cfl: 0.9,
                dry_depth: 1e-6,
                bed: zero.clone(),
                h: zero.clone(),
                qx: zero.clone(),
                qy: zero,
                manning: None,
                scheme: None,
                boundaries: None,
                structures: vec![],
                division: None,
                stop: Stop::Steps(1),
            };
            for rare in [3, 40, 400] {
                let mut reach: Vec<Real> = (0..nx * ny)
                    .map(|_| {
                        if next(rare) == 0 {
                            Real::from(next(25))
                        } else {
                            -1.0
                        }
                    })
                    .collect();
                let mut found = Mask::from_fn(nx, ny, |c| reach[c] >= 0.0);
                let mut expected = reach.clone();
                plain(&mut expected, nx, ny, [2.0, 3.0]);
                grow(&mut reach, &mut found, &Grid::new(&study));
                assert_eq!(reach, expected);
                assert!(found.flags().eq(expected.iter().map(|&r| r >= 0.0)));
            }
        }
    }
}

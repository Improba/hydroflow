use std::collections::BTreeSet;

use super::*;

const SIZE: f64 = 0.5;

fn chain(line: &[[f64; 2]], count: [usize; 2]) -> Vec<Link> {
    trace(line, count, SIZE).unwrap()
}

fn places(chain: &[Link]) -> Vec<(usize, [usize; 2], f64)> {
    chain.iter().map(|l| (l.axis, l.cell, l.sign)).collect()
}

/// Cells reached from the first one without crossing the chain.
fn flood(chain: &[Link], [nx, ny]: [usize; 2], start: [usize; 2]) -> BTreeSet<[usize; 2]> {
    let closed: BTreeSet<_> = chain.iter().map(|l| (l.axis, l.cell)).collect();
    let mut reached = BTreeSet::from([start]);
    let mut next = vec![start];
    while let Some([i, j]) = next.pop() {
        let mut go = |cell: [usize; 2], face| {
            if !closed.contains(&face) && reached.insert(cell) {
                next.push(cell);
            }
        };
        if i > 0 {
            go([i - 1, j], (0, [i, j]));
        }
        if i + 1 < nx {
            go([i + 1, j], (0, [i + 1, j]));
        }
        if j > 0 {
            go([i, j - 1], (1, [i, j]));
        }
        if j + 1 < ny {
            go([i, j + 1], (1, [i, j + 1]));
        }
    }
    reached
}

/// Sum over the faces of their width seen along the normal of the segment.
fn projected(chain: &[Link], [x, y]: [f64; 2]) -> f64 {
    let length = x.hypot(y);
    chain
        .iter()
        .map(|l| SIZE * if l.axis == 0 { y.abs() } else { x.abs() } / length)
        .sum()
}

#[test]
fn a_line_along_an_axis_uses_the_sides_beneath_it() {
    let found = chain(&[[0.1, 1.05], [2.0, 0.9]], [6, 5]);
    let expected: Vec<_> = (0..4).map(|i| (1, [i, 2], -1.0)).collect();
    assert_eq!(places(&found), expected);
    let shares: Vec<_> = found.iter().map(|l| l.share).collect();
    assert_eq!(shares, [0.125, 0.375, 0.625, 0.875]);
    // Walking back, the left side changes.
    let mut back: Vec<_> = (0..4).map(|i| (1, [i, 2], 1.0)).collect();
    back.reverse();
    assert_eq!(places(&chain(&[[2.0, 0.9], [0.1, 1.05]], [6, 5])), back);
    let north = chain(&[[1.0, 0.0], [1.0, 1.0]], [6, 5]);
    assert_eq!(places(&north), [(0, [2, 0], 1.0), (0, [2, 1], 1.0)]);
}

#[test]
fn oblique_lines_are_watertight_and_keep_their_length() {
    // 45 and 27 degrees, steep and gentle, then a slope of 2 in 7. All end on sides.
    for (count, from, to) in [
        ([44, 40], [2, 0], [42, 40]),
        ([44, 40], [7, 0], [27, 40]),
        ([40, 30], [0, 5], [40, 25]),
        ([44, 10], [3, 0], [38, 10]),
    ] {
        let found = chain(&[from, to].map(|p| p.map(|n| n as f64 * SIZE)), count);
        let [m, n] = [0, 1].map(|d| (to[d] - from[d]) as f64);
        assert_eq!(found.len() as f64, m + n);
        assert!((projected(&found, [m, n]) / (SIZE * m.hypot(n)) - 1.0).abs() < 1e-12);
        let (left, right) = ([0, count[1] - 1], [count[0] - 1, 0]);
        let reached = flood(&found, count, right);
        assert!(!reached.contains(&left));
        // Both sides together hold every cell.
        let both = reached.len() + flood(&found, count, left).len();
        assert_eq!(both, count[0] * count[1]);
        for l in &found {
            // No node further than one cell side from the segment.
            let [x, y] = [0, 1].map(|d| l.cell[d] as f64 - from[d] as f64);
            assert!((x * n - y * m).abs() <= m.hypot(n), "{l:?}");
            // Every face crosses from left to right in the same sense.
            assert_eq!(l.sign, if l.axis == 0 { 1.0 } else { -1.0 });
        }
    }
}

#[test]
fn a_closed_ring_keeps_its_inside_apart() {
    let ring = [[5.0, 2.0], [8.0, 5.1], [4.9, 8.0], [2.0, 4.8], [5.0, 2.0]];
    let count = [20, 20];
    let found = chain(&ring, count);
    let inside = flood(&found, count, [10, 10]);
    assert!(!inside.contains(&[0, 0]) && inside.len() > 40);
    assert_eq!(inside.len() + flood(&found, count, [0, 0]).len(), 400);
}

#[test]
fn mirrored_lines_have_mirrored_faces() {
    let count = [13, 9];
    // Halfway points, exact diagonals and an arbitrary slope.
    let line = [[0.25, 0.75], [2.0, 2.5], [3.0, 1.5], [5.8, 3.1]];
    let found = chain(&line, count);
    for d in 0..2 {
        let extent = count[d] as f64 * SIZE;
        let image = line.map(|mut p| {
            p[d] = extent - p[d];
            p
        });
        let expected: Vec<_> = found
            .iter()
            .map(|l| {
                let mut cell = l.cell;
                cell[d] = count[d] - usize::from(l.axis != d) - cell[d];
                // A mirror along the axis of the face turns it and swaps left and right.
                let sign = if l.axis == d { l.sign } else { -l.sign };
                (l.axis, cell, sign)
            })
            .collect();
        assert_eq!(places(&chain(&image, count)), expected);
    }
}

#[test]
fn a_survey_finer_than_the_grid_leaves_no_spur() {
    let line = [
        [1.26, 0.0],
        [1.24, 0.4],
        [1.27, 0.6],
        [1.22, 1.1],
        [1.26, 2.0],
    ];
    let found = chain(&line, [8, 4]);
    let faces: BTreeSet<_> = found.iter().map(|l| (l.axis, l.cell)).collect();
    assert_eq!(faces.len(), found.len());
    assert!(!flood(&found, [8, 4], [0, 0]).contains(&[7, 0]));
}

#[test]
fn unusable_lines_are_refused() {
    let refuse = |line: &[[f64; 2]], part: &str| {
        let error = trace(line, [6, 5], SIZE).unwrap_err();
        assert!(error.contains(part), "{error}");
    };
    refuse(&[[1.0, 1.0], [1.1, 1.2]], "shorter than one cell side");
    refuse(&[[1.0, 1.0], [2.0, 1.0], [1.0, 1.0]], "shorter than one");
    refuse(&[[1.0, 1.0], [3.5, 1.0]], "line[1] lies outside");
    refuse(&[[0.0, 1.0], [0.0, 2.0]], "side of the domain");
    refuse(&[[1.0, 2.5], [2.0, 2.5]], "side of the domain");
    // Into a corner, the last face lies on one of its sides.
    refuse(&[[1.0, 1.0], [0.0, 0.0]], "side of the domain");
    let eight = [
        [1.0, 1.0],
        [2.0, 1.0],
        [2.0, 1.5],
        [1.0, 1.5],
        [1.0, 1.0],
        [1.5, 1.0],
    ];
    refuse(&eight, "twice");
}

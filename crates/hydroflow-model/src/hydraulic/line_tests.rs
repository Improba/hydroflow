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
    let shares: Vec<_> = found.iter().map(|l| l.weights[1]).collect();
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
    // Equilateral, so with corners sharper than a right angle.
    let found = chain(&[[2.0, 2.0], [8.0, 2.0], [5.0, 7.2], [2.0, 2.0]], count);
    assert!(!flood(&found, count, [10, 7]).contains(&[0, 0]));
}

/// Faces of a chain seen in a mirror across the axis `d`.
fn mirrored(chain: &[Link], count: [usize; 2], d: usize) -> Vec<(usize, [usize; 2], f64)> {
    chain
        .iter()
        .map(|l| {
            let mut cell = l.cell;
            cell[d] = count[d] - usize::from(l.axis != d) - cell[d];
            // A mirror along the axis of the face turns it and swaps left and right.
            let sign = if l.axis == d { l.sign } else { -l.sign };
            (l.axis, cell, sign)
        })
        .collect()
}

fn image<const N: usize>(line: [[f64; 2]; N], count: [usize; 2], d: usize) -> [[f64; 2]; N] {
    line.map(|mut p| {
        p[d] = count[d] as f64 * SIZE - p[d];
        p
    })
}

/// Every straight line between two nodes of a grid that can carry a structure.
fn segments(count: [usize; 2]) -> Vec<[[f64; 2]; 2]> {
    let nodes: Vec<_> = (0..=count[1])
        .flat_map(|j| (0..=count[0]).map(move |i| [i, j].map(|n| n as f64 * SIZE)))
        .collect();
    let pairs = nodes
        .iter()
        .flat_map(|&a| nodes.iter().map(move |&b| [a, b]));
    pairs
        .filter(|line| trace(line, count, SIZE).is_ok())
        .collect()
}

#[test]
fn mirrored_lines_have_mirrored_faces() {
    let count = [13, 9];
    // Halfway points, exact diagonals and an arbitrary slope.
    let line = [[0.25, 0.75], [2.0, 2.5], [3.0, 1.5], [5.8, 3.1]];
    let found = chain(&line, count);
    for d in 0..2 {
        let faces = places(&chain(&image(line, count, d), count));
        assert_eq!(faces, mirrored(&found, count, d));
    }
    // No rule can hold over the middle cell of an odd grid: half a turn keeps a diagonal and
    // swaps both ways around the cell.
    for (count, exact) in [([8, 8], true), ([7, 7], false), ([7, 4], true)] {
        for line in segments(count) {
            let [[x, y], [u, v]] = line;
            let [a, b] = count.map(|n| 0.5 * n as f64 * SIZE);
            let through_middle = ((a - x) * (v - y) - (b - y) * (u - x)).abs() < 1e-12;
            if exact || !through_middle {
                for d in 0..2 {
                    let faces = places(&chain(&image(line, count, d), count));
                    assert_eq!(faces, mirrored(&chain(&line, count), count, d), "{line:?}");
                }
            }
        }
    }
}

/// A chain walked from its end.
fn turned(mut chain: Vec<Link>) -> Vec<Link> {
    chain.reverse();
    for l in &mut chain {
        l.sign = -l.sign;
        l.weights.reverse();
    }
    chain
}

#[test]
fn a_reversed_line_keeps_its_faces() {
    for count in [[8, 8], [7, 7], [9, 4]] {
        let all = segments(count);
        assert!(all.len() > 1000);
        for [a, b] in all {
            let back = turned(trace(&[b, a], count, SIZE).unwrap());
            assert_eq!(chain(&[a, b], count), back, "{a:?} {b:?}");
        }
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

/// Twenty steps of a tenth to one cell, in directions within `spread` radians.
fn survey(random: &mut impl FnMut() -> f64, spread: f64) -> Vec<[f64; 2]> {
    let middle = std::f64::consts::TAU * random();
    let mut line = vec![[8.0 + 4.0 * random(), 8.0 + 4.0 * random()]];
    for _ in 0..20 {
        let (angle, step) = (middle + spread * (random() - 0.5), 0.05 + 0.4 * random());
        let [x, y] = line[line.len() - 1];
        line.push([x + step * angle.cos(), y + step * angle.sin()]);
    }
    line
}

#[test]
fn fine_surveys_are_the_same_in_both_directions() {
    let mut seed = 7_u64;
    let mut random = || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005) + 1;
        (seed >> 40) as f64 / (1_u64 << 24) as f64
    };
    // Within a right angle every line is kept. Wilder ones may be refused, both ways.
    for (spread, kept) in [(1.57, 2000), (4.0, 200), (6.0, 20)] {
        let mut accepted = 0;
        for _ in 0..2000 {
            let mut line = survey(&mut random, spread);
            let found = trace(&line, [40, 40], SIZE).ok();
            line.reverse();
            let back = trace(&line, [40, 40], SIZE).ok().map(turned);
            // Segments count from the other end.
            let back = back.map(|mut back| {
                back.iter_mut().for_each(|l| l.segment = 19 - l.segment);
                back
            });
            assert_eq!(found, back, "{line:?}");
            accepted += usize::from(found.is_some());
        }
        assert!(accepted >= kept, "{spread}: {accepted}");
    }
}

#[test]
fn unusable_lines_are_refused() {
    let refuse = |line: &[[f64; 2]], part: &str| {
        let error = trace(line, [6, 5], SIZE).unwrap_err();
        assert!(error.contains(part), "{error}");
    };
    refuse(&[[1.0, 1.0], [1.1, 1.2]], "shorter than one cell side");
    refuse(&[[1.0, 1.0], [3.5, 1.0]], "line[1] lies outside");
    // Less than half a cell out, then beyond the rounding of projected coordinates.
    refuse(&[[-0.2, 1.0], [2.0, 1.0]], "line[0] lies outside");
    refuse(&[[1.0, 1.0], [1.0, 2.500_01]], "line[1] lies outside");
    assert!(trace(&[[-1e-9, 1.0], [3.000_000_001, 1.0]], [6, 5], SIZE).is_ok());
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
    refuse(&eight, "meets itself");
}

#[test]
fn lines_that_turn_back_over_themselves_are_refused() {
    let refuse = |line: &[[f64; 2]], part: &str| {
        let line: Vec<_> = line.iter().map(|p| p.map(|x| x * SIZE)).collect();
        let error = trace(&line, [8, 8], SIZE).unwrap_err();
        assert!(error.contains(part), "{error}");
    };
    let back = "turns back over itself in segment";
    refuse(&[[1.0, 1.0], [2.0, 2.0], [1.0, 1.0]], &format!("{back} 1"));
    refuse(&[[2.0, 0.0], [2.0, 4.0], [2.0, 2.0]], back);
    refuse(&[[2.0, 1.0], [4.0, 1.0], [2.0, 1.0]], back);
    // By less than a cell, and past a repeated point.
    refuse(&[[2.0, 1.0], [2.0, 4.0], [2.0, 3.8]], back);
    refuse(
        &[[2.0, 1.0], [2.0, 4.0], [2.0, 4.0], [2.0, 2.0]],
        &format!("{back} 2"),
    );
    // Back through other nodes, which would close a ring.
    refuse(&[[1.0, 1.0], [3.0, 2.0], [2.0, 1.5], [1.0, 1.0]], back);
    // Nearly over itself: the faces say it.
    refuse(&[[2.0, 1.0], [2.1, 5.0], [2.2, 2.0]], back);
    // An open line that the grid would close.
    let open = [[1.0, 1.0], [5.0, 1.0], [5.0, 5.0], [1.2, 1.2]];
    refuse(&open, "meets itself");
    // Out and back by steps finer than a cell, a little beside.
    let mut fine: Vec<_> = (0..20).map(|k| [2.0, 1.0 + 0.2 * k as f64]).collect();
    fine.extend((0..15).map(|k| [2.1, 4.8 - 0.2 * k as f64]));
    refuse(&fine, back);
}

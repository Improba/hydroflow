use std::collections::BTreeSet;

use super::*;

pub(super) const SIZE: f64 = 0.5;

pub(super) fn chain(line: &[[f64; 2]], count: [usize; 2]) -> Vec<Link> {
    trace(line, count, SIZE).unwrap().faces
}

pub(super) fn places(chain: &[Link]) -> Vec<(usize, [usize; 2], f64)> {
    chain.iter().map(|l| (l.axis, l.cell, l.sign)).collect()
}

/// Cells reached from the first one without crossing the chain.
pub(super) fn flood(
    chain: &[Link],
    [nx, ny]: [usize; 2],
    start: [usize; 2],
) -> BTreeSet<[usize; 2]> {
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

/// Faces as a set of axis, cell and sign.
fn faces(line: &[[f64; 2]], count: [usize; 2]) -> Vec<(usize, [usize; 2], f64)> {
    places(&chain(line, count))
}

#[test]
fn a_line_on_cell_sides_takes_those_sides() {
    // Along x, its left is north of it. Along y, its left is west.
    let east: Vec<_> = (0..4).map(|i| (1, [i, 2], -1.0)).collect();
    assert_eq!(faces(&[[0.0, 1.0], [2.0, 1.0]], [6, 5]), east);
    let west: Vec<_> = (0..4).map(|i| (1, [i, 2], 1.0)).collect();
    assert_eq!(faces(&[[2.0, 1.0], [0.0, 1.0]], [6, 5]), west);
    let north = faces(&[[1.0, 0.0], [1.0, 1.0]], [6, 5]);
    assert_eq!(north, [(0, [2, 0], 1.0), (0, [2, 1], 1.0)]);
    let found = chain(&[[0.0, 1.0], [2.0, 1.0]], [6, 5]);
    let weights: Vec<_> = found.iter().map(|l| l.weights[1]).collect();
    assert_eq!(weights, [0.125, 0.375, 0.625, 0.875]);
    // A corner, then sizes that binary numbers cannot hold.
    for size in [0.1, 0.7, 3.3] {
        let corner = [[1.0, 0.0], [1.0, 2.0], [5.0, 2.0]].map(|p| p.map(|x| x * size));
        let found = trace(&corner, [5, 4], size).unwrap().faces;
        let mut expected = vec![(0, [1, 0], 1.0), (0, [1, 1], 1.0)];
        expected.extend((1..5).map(|i| (1, [i, 2], -1.0)));
        assert_eq!(places(&found), expected);
        // The second segment lies over the first four sides along x.
        assert!(found[2..].iter().all(|l| l.segment == 1));
    }
}

#[test]
fn oblique_lines_keep_their_length() {
    // 45 and 27 degrees, steep and gentle, then a slope of 2 in 7. All end on sides. The last
    // one runs within half a cell of them over four cells, where there is no link.
    for (count, from, to, lost) in [
        ([44, 40], [2, 0], [42, 40], 0.0),
        ([44, 40], [7, 0], [27, 40], 0.0),
        ([40, 30], [0, 5], [40, 25], 0.0),
        ([44, 10], [3, 0], [38, 10], 4.0),
    ] {
        let found = chain(&[from, to].map(|p| p.map(|n| n as f64 * SIZE)), count);
        let [m, n] = [0, 1].map(|d| (to[d] - from[d]) as f64);
        assert_eq!(found.len() as f64, m + n - lost);
        let length = SIZE * (m.hypot(n) - lost * m / m.hypot(n));
        assert!((projected(&found, [m, n]) / length - 1.0).abs() < 1e-12);
        for l in &found {
            // Every face crosses from left to right in the same sense.
            assert_eq!(l.sign, if l.axis == 0 { 1.0 } else { -1.0 });
            assert!((l.weights[0] + l.weights[1] - 1.0).abs() < 1e-15);
        }
    }
}

#[test]
fn a_ring_does_not_depend_on_its_first_point() {
    let refused = [[1, 2], [2, 2], [3, 2], [3, 3], [2, 3], [2, 2]];
    let square = [[2, 1], [4, 1], [6, 1], [6, 5], [2, 5], [2, 3]];
    for (points, found) in [(refused, None), (square, Some(16))] {
        let mut seen: Option<Vec<_>> = None;
        for first in 0..points.len() {
            let mut ring = points.map(|p| p.map(|n| f64::from(n) * SIZE));
            ring.rotate_left(first);
            let mut ring = ring.to_vec();
            ring.push(ring[0]);
            let now = trace(&ring, [8, 8], SIZE).ok().map(|t| places(&t.faces));
            assert_eq!(now.as_ref().map(Vec::len), found);
            let now = now.unwrap_or_default();
            assert_eq!(*seen.get_or_insert(now.clone()), now, "{first}");
        }
    }
}

#[test]
fn unusable_lines_are_refused_with_their_segments() {
    let refuse = |line: &[[f64; 2]], parts: &[&str]| {
        let line: Vec<_> = line.iter().map(|p| p.map(|x| x * SIZE)).collect();
        let error = trace(&line, [8, 8], SIZE).err().unwrap();
        for part in parts {
            assert!(error.contains(part), "{error}");
        }
    };
    refuse(&[[2.0, 2.0], [2.2, 2.4]], &["separates no two"]);
    refuse(&[[0.0, 2.0], [0.0, 4.0]], &["separates no two"]);
    refuse(&[[2.0, 8.0], [4.0, 8.0]], &["separates no two"]);
    // Less than half a cell out, then beyond the rounding of projected coordinates.
    refuse(&[[-0.4, 2.0], [4.0, 2.0]], &["line[0] lies outside"]);
    refuse(&[[2.0, 2.0], [2.0, 8.000_01]], &["line[1] lies outside"]);
    assert!(trace(&[[-1e-9, 1.0], [4.000_000_001, 1.0]], [8, 8], SIZE).is_ok());

    let back = "turns back between its two passes";
    refuse(
        &[[1.0, 1.0], [2.0, 2.0], [1.0, 1.0]],
        &[back, "segments 0 and 1"],
    );
    refuse(
        &[[2.0, 0.0], [2.0, 4.0], [2.0, 2.0]],
        &[back, "segments 0 and 1"],
    );
    refuse(&[[2.0, 0.0], [2.0, 4.0], [2.1, 3.0]], &[back]);
    refuse(
        &[[2.0, 1.0], [2.0, 4.0], [2.0, 4.0], [2.0, 2.0]],
        &[back, "segments 0 and 2"],
    );
    // Two passes that face each other across less than a cell.
    refuse(
        &[[2.1, 1.0], [2.1, 5.0], [2.4, 5.0], [2.4, 1.0]],
        &[back, "segments 0 and 2"],
    );
    // The fine survey whose levels once depended on its sense.
    let x = [1.4375, 1.4375, 1.5625, 1.4375, 1.5625, 1.5625];
    let y = [0.0, 1.625, 1.875, 2.125, 2.375, 4.0];
    let mut survey: Vec<_> = x.into_iter().zip(y).map(|(x, y)| [x, y]).collect();
    refuse(&survey, &["three times", "segments 1, 2 and 3", "Simplify"]);
    survey.reverse();
    refuse(&survey, &["three times", "segments 1, 2 and 3", "Simplify"]);
}

/// The level of a face is read on its segment, where it comes nearest to the centre of the face,
/// within half a cell, down to lines that run along a row of centres within rounding.
#[test]
fn levels_are_read_nearest_to_the_face() {
    let mut met = 0;
    // Far from the middle of a long grid, coordinates carry a larger rounding.
    for (size, count) in [(10.0, 4), (0.7, 12_000), (0.1, 90_000)] {
        let centre = 1.5 * size;
        for k in 0..40_000_u32 {
            let tilt = |n: u32| {
                let wave = f64::from((k * n) % 997) / 498.5 - 1.0;
                centre + size * wave * 10_f64.powi(-i32::try_from(k % 15).unwrap())
            };
            let [west, middle, east] = [
                f64::from(k % 19),
                20.0 + f64::from(k % 7) / 10.0,
                21.0 + f64::from(k % 18),
            ]
            .map(|x| x / 10.0 * size);
            let mut line = [[west, tilt(31)], [middle, tilt(57)], [east, tilt(83)]];
            let turned = k % 2 == 1;
            if turned {
                line = line.map(|[x, y]| [y, x]);
            }
            let Ok(trace) = trace(&line, if turned { [count, 40] } else { [40, count] }, size)
            else {
                continue;
            };
            for link in &trace.faces {
                let [a, b] = [line[link.segment], line[link.segment + 1]];
                let centre = [0, 1].map(|d| {
                    let half = if d == link.axis { 0.0 } else { 0.5 };
                    (link.cell[d] as f64 + half) * size
                });
                let apart = |share: f64| {
                    let gap = [0, 1].map(|d| a[d] + share * (b[d] - a[d]) - centre[d]);
                    gap[0].hypot(gap[1]) / size
                };
                let share = link.weights[1];
                let found = apart(share);
                assert!(found < 0.500_001, "{line:?} {link:?}");
                for other in [0.0, 1.0, share - 1e-3, share + 1e-3] {
                    assert!(
                        found <= apart(other.clamp(0.0, 1.0)) + 1e-9,
                        "{line:?} {link:?}"
                    );
                }
                met += 1;
            }
        }
    }
    assert!(met > 60_000, "{met} faces");
}

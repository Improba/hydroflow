//! The sense of a line and mirrors do not change its faces.

use std::f64::consts::TAU;

use super::{
    flood_tests::{Line, Random, scaled},
    tests::{SIZE, chain, places},
    *,
};

/// Twenty steps of a tenth to one cell, in directions within `spread` radians.
fn survey(random: &mut Random, spread: f64) -> Line {
    let middle = TAU * random.next();
    let mut line = vec![[16.0 + 8.0 * random.next(), 16.0 + 8.0 * random.next()]];
    for _ in 0..20 {
        let angle = middle + spread * (random.next() - 0.5);
        let (step, [x, y]) = (0.1 + 0.8 * random.next(), line[line.len() - 1]);
        line.push([x + step * angle.cos(), y + step * angle.sin()]);
    }
    line
}

fn random_lines() -> Vec<(Line, [usize; 2])> {
    let mut random = Random(7);
    let mut lines = Vec::new();
    for spread in [0.5, 1.57, 4.0] {
        lines.extend((0..1500).map(|_| (survey(&mut random, spread), [40, 40])));
    }
    for exact in [false, true] {
        lines.extend((0..3000).map(|_| {
            let count = random.count();
            let points = 2 + random.below(3);
            let line = (0..points).map(|_| random.inside(count, exact)).collect();
            (line, count)
        }));
    }
    lines
}

#[test]
fn a_reversed_line_keeps_its_faces() {
    let mut kept = 0;
    for (line, count) in random_lines() {
        let mut line = scaled(&line);
        let found = trace(&line, count, SIZE).ok().map(|t| t.faces);
        line.reverse();
        let mut back = trace(&line, count, SIZE).ok().map(|t| t.faces);
        for link in back.iter_mut().flatten() {
            link.sign = -link.sign;
            link.weights.reverse();
            link.segment = line.len() - 2 - link.segment;
        }
        assert_eq!(found, back, "{line:?}");
        kept += usize::from(found.is_some());
    }
    assert!(kept > 4000, "{kept}");
}

/// Centres on the middle row or column of an odd grid have no mirror of their own. A line that
/// passes through one, or has a point on that row or column, may change there.
fn meets_the_middle(line: &[[f64; 2]], count: [usize; 2]) -> bool {
    (0..2).filter(|&d| count[d] % 2 == 1).any(|d| {
        let middle = 0.5 * count[d] as f64;
        line.iter().any(|p| p[d] == middle)
            || line.windows(2).any(|ends| {
                let share = (middle - ends[0][d]) / (ends[1][d] - ends[0][d]);
                let at = ends[0][1 - d] + share * (ends[1][1 - d] - ends[0][1 - d]);
                (0.0..=1.0).contains(&share) && (at.fract() - 0.5).abs() < 1e-9
            })
    })
}

#[test]
fn a_mirrored_line_has_mirrored_faces() {
    let mut kept = 0;
    for (line, count) in random_lines() {
        if meets_the_middle(&line, count) {
            continue;
        }
        let found = trace(&scaled(&line), count, SIZE).map(|t| t.faces);
        for d in 0..2 {
            let mut image = line.clone();
            for point in &mut image {
                point[d] = count[d] as f64 - point[d];
            }
            let expected = found.as_ref().ok().map(|links| {
                let mut faces: Vec<_> = places(links)
                    .into_iter()
                    .map(|(axis, mut cell, sign)| {
                        cell[d] = count[d] - usize::from(axis != d) - cell[d];
                        // A mirror along the axis of a face turns it and swaps left and right.
                        (axis, cell, if axis == d { sign } else { -sign })
                    })
                    .collect();
                faces.sort_by_key(|&(axis, cell, _)| (axis, cell[1], cell[0]));
                faces
            });
            let faces = trace(&scaled(&image), count, SIZE).ok();
            assert_eq!(
                faces.map(|t| places(&t.faces)),
                expected,
                "{count:?} {line:?}"
            );
        }
        kept += usize::from(found.is_ok());
    }
    assert!(kept > 4000, "{kept}");
    // Both diagonals of the middle cell cannot agree.
    assert_eq!(chain(&[[0.5, 0.5], [1.0, 1.0]], [3, 3]).len(), 2);
}

/// The turn is just at the limit, where rounded angles once depended on the sense.
#[test]
fn a_turn_at_the_limit_is_judged_alike_in_both_senses() {
    let mut line = vec![
        [1.6, 1.3],
        [1.9, 1.54],
        [2.05, 1.69],
        [2.615679768066704, 1.1243089182247967],
    ];
    let there = trace(&line, [4, 4], 1.0).is_ok();
    line.reverse();
    assert_eq!(trace(&line, [4, 4], 1.0).is_ok(), there);
}

#[test]
fn points_on_a_rounding_limit_keep_their_mirror() {
    let faces = |x: f64| {
        let trace = trace(&[[x, 0.0], [x, 0.408]], [4, 4], 0.102).unwrap();
        trace.faces.iter().map(|l| l.cell[0]).collect::<Vec<_>>()
    };
    assert_eq!(faces(0.15300004863739014), [2; 4]);
    assert_eq!(faces(0.25499995136260983), [2; 4]);
}

/// A thousand ways across the grid stop at the third one.
#[test]
fn a_line_that_keeps_coming_back_is_refused_at_once() {
    let line: Vec<_> = (0..1000)
        .map(|k| [f64::from(k % 2) * 2000.0, 2.2 + 0.0005 * f64::from(k)])
        .collect();
    let error = trace(&line, [2000, 5], 1.0).err().unwrap();
    assert!(error.contains("segments 0, 1 and 2"), "{error}");
}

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
            link.crossing.reverse();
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

/// Coordinates as whole numbers of 2^-60, which hold them exactly.
fn whole(value: f64) -> i128 {
    let scaled = value * (1_u64 << 60) as f64;
    assert!(scaled.fract() == 0.0);
    scaled as i128
}

/// Lines almost along a row of centres, against crossings computed from the coordinates as given
/// with whole numbers.
#[test]
fn lines_that_graze_a_row_of_centres_keep_their_crossings() {
    let mut random = Random(31);
    let (mut checked, mut worst) = (0, 0.0_f64);
    for k in 0..40_000 {
        let size = [10.0, 0.5, 0.7, 1.0][k % 4];
        let (count, row) = ([8, 5], 1 + random.below(3));
        let height = 10.0_f64.powf(-9.0 + 4.0 * random.next());
        let points = 2 + random.below(3);
        let line: Line = (0..points)
            .map(|n| {
                let x = (n as f64 + 0.8 * random.next()) * 8.0 / points as f64;
                [x, row as f64 + 0.5 + height * (2.0 * random.next() - 1.0)].map(|c| c * size)
            })
            .collect();
        let levels: Vec<_> = line.iter().map(|_| 3.0 * random.next()).collect();
        let cell = whole(size);
        let centre = (2 * row as i128 + 1) * cell / 2;
        let gaps: Vec<_> = line.iter().map(|p| whole(p[1]) - centre).collect();
        // Nearer than the rounding of the grid, the segment that crosses is not decided.
        let close = |gap: &i128| gap.abs() * (1 << 38) < cell;
        if gaps.iter().any(close) {
            continue;
        }
        let mut expected: BTreeMap<usize, Vec<f64>> = BTreeMap::new();
        let mut clear = true;
        for s in 0..points - 1 {
            if (gaps[s] > 0) == (gaps[s + 1] > 0) {
                continue;
            }
            let share = gaps[s] as f64 / (gaps[s] - gaps[s + 1]) as f64;
            let x = (line[s][0] + share * (line[s + 1][0] - line[s][0])) / size;
            // Nor is the face, if the crossing may lie on either side of a centre.
            let doubt =
                8.0 * cell as f64 / (1_u64 << 40) as f64 / (gaps[s] - gaps[s + 1]).abs() as f64;
            let past = (x + 0.5).floor();
            clear &= (x + 0.5 - past).min(past + 1.0 - x - 0.5) > 8.0 * doubt + 1e-9;
            let level = levels[s] + share * (levels[s + 1] - levels[s]);
            expected.entry(past as usize).or_default().push(level);
        }
        if !clear {
            continue;
        }
        let Ok(found) = trace(&line, count, size) else {
            continue;
        };
        expected.retain(|i, at| at.len() % 2 == 1 && (1..count[0]).contains(i));
        let along: Vec<_> = found.faces.iter().filter(|l| l.axis == 0).collect();
        let places: Vec<_> = along.iter().map(|l| l.cell).collect();
        let wanted: Vec<_> = expected.keys().map(|&i| [i, row]).collect();
        assert_eq!(places, wanted, "{size} {line:?}");
        for link in along {
            let level = link.crossing[0] * levels[link.segment]
                + link.crossing[1] * levels[link.segment + 1];
            worst = worst.max((level - expected[&link.cell[0]][0]).abs());
            checked += 1;
        }
    }
    println!("grazing lines: {checked} crossings, levels within {worst:e} m");
    assert!(checked > 10_000 && worst < 1e-6);
}

/// Neighbouring points less than a millimetre from the link do not count as a contact.
#[test]
fn a_line_does_not_touch_the_tip_it_goes_on_from() {
    for beside in [1e-6, 3e-4, 9e-4, 3e-3] {
        let tip = |x: f64, y: f64| [x, 1.5 + y];
        let mut line = vec![
            [1.0, 0.5],
            tip(1.7 - beside, -beside),
            tip(1.7 + beside, beside),
            [2.0, 1.8],
            tip(2.3 - beside, beside),
            tip(2.3 + beside, -beside),
            [3.0, 0.5],
        ];
        for ring in [false, true] {
            if ring {
                line.push(line[0]);
            }
            let trace = trace(&line, [4, 4], 1.0).unwrap();
            assert!(!trace.tips.is_empty());
            assert!(contact(&[trace], [4.0; 2]).is_none(), "{beside} {ring}");
        }
    }
}

/// Two lines at a millimetre from each other, within rounding, in every sense.
#[test]
fn a_contact_at_the_limit_is_judged_alike_in_all_senses() {
    let mut random = Random(77);
    let mut touched = 0;
    for _ in 0..40_000 {
        let angle = std::f64::consts::TAU * random.next();
        let (sine, cosine) = angle.sin_cos();
        let apart = contacts::NEAR_M + 1e-15 * (random.next() - 0.5);
        let foot = [2.0 + random.next(), 2.0 + random.next()];
        let mut one = [foot, [foot[0] + cosine, foot[1] + sine]];
        let start = [foot[0] - apart * cosine, foot[1] - apart * sine];
        let mut two = [-1.3, 0.7].map(|t| [start[0] - t * sine, start[1] + t * cosine]);
        let first = contacts::near(one, two);
        touched += usize::from(first);
        for turn in 0..4 {
            one.reverse();
            if turn % 2 == 0 {
                two.reverse();
            }
            assert_eq!(contacts::near(one, two), first);
            assert_eq!(contacts::near(two, one), first);
        }
    }
    assert!((4_000..36_000).contains(&touched), "{touched}");
}

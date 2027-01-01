//! The line against its own geometry: random lines, mirrors, senses and compartments.

use std::{collections::BTreeMap, f64::consts::TAU};

use super::{
    tests::{SIZE, chain, flood, places},
    *,
};

type Line = Vec<[f64; 2]>;

struct Random(u64);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005) + 1;
        (self.0 >> 40) as f64 / (1_u64 << 24) as f64
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() * end as f64) as usize
    }

    /// In cells, anywhere or on a half cell, where centres and sides are.
    fn place(&mut self, count: usize, exact: bool) -> f64 {
        let value = self.next() * count as f64;
        if exact {
            (2.0 * value).round() / 2.0
        } else {
            value
        }
    }

    fn inside(&mut self, count: [usize; 2], exact: bool) -> [f64; 2] {
        count.map(|n| self.place(n, exact))
    }

    fn on_side(&mut self, count: [usize; 2], exact: bool) -> [f64; 2] {
        let mut point = self.inside(count, exact);
        let d = self.below(2);
        point[d] = (self.below(2) * count[d]) as f64;
        point
    }

    fn count(&mut self) -> [usize; 2] {
        [0; 2].map(|_| 2 + self.below(9))
    }
}

fn scaled(line: &[[f64; 2]]) -> Line {
    line.iter().map(|p| p.map(|x| x * SIZE)).collect()
}

/// Position along the outline of the domain, from its south-west corner through the south.
fn outline([x, y]: [f64; 2], [nx, ny]: [f64; 2]) -> f64 {
    if y == 0.0 {
        x
    } else if x == nx {
        nx + y
    } else if y == ny {
        2.0 * nx + ny - x
    } else {
        2.0 * (nx + ny) - y
    }
}

/// On which side of each arc of the line a centre lies, by casting a ray. Arcs end where the
/// line meets a side of the domain, and close along it. Lines are in cells. Centres really move
/// here, by more than the rounding of a sum and less than that of the points.
fn compartment(line: &[[f64; 2]], count: [usize; 2], cell: [usize; 2]) -> Vec<bool> {
    let size = count.map(|n| n as f64);
    let contact = |p: &[f64; 2]| (0..2).any(|d| p[d] == 0.0 || p[d] == size[d]);
    let contacts: Vec<_> = (0..line.len()).filter(|&k| contact(&line[k])).collect();
    let mut arcs: Vec<Line> = Vec::new();
    for ends in contacts.windows(2) {
        let mut arc = line[ends[0]..=ends[1]].to_vec();
        let whole = 2.0 * (size[0] + size[1]);
        let (from, mut to) = (outline(line[ends[1]], size), outline(line[ends[0]], size));
        if to < from {
            to += whole;
        }
        for turn in [0.0, whole] {
            for corner in [[0.0, 0.0], [size[0], 0.0], size, [0.0, size[1]]] {
                if (from..to).contains(&(outline(corner, size) + turn)) {
                    arc.push(corner);
                }
            }
        }
        arcs.push(arc);
    }
    if line.first() == line.last() {
        arcs.push(line.to_vec());
    }
    let shift = [1e-8, 1e-11];
    let [x, y] = [0, 1].map(|d| {
        let sense = if 2 * cell[d] < count[d] { 1.0 } else { -1.0 };
        cell[d] as f64 + 0.5 + sense * shift[d]
    });
    let inside = |arc: &Line| {
        let next = arc.iter().cycle().skip(1);
        let crossed = arc
            .iter()
            .zip(next)
            .filter(|([a, b], [c, d])| (*b > y) != (*d > y) && x < a + (y - b) * (c - a) / (d - b));
        crossed.count() % 2 == 1
    };
    arcs.iter().map(inside).collect()
}

/// Whether water can go round an accepted line, by the faces left open.
fn leaks(line: &[[f64; 2]], count: [usize; 2], links: &[Link]) -> bool {
    let mut left: BTreeMap<_, _> = (0..count[0])
        .flat_map(|i| (0..count[1]).map(move |j| [i, j]))
        .map(|cell| (cell, compartment(line, count, cell)))
        .collect();
    while let Some((&start, side)) = left.first_key_value() {
        let side = side.clone();
        for cell in flood(links, count, start) {
            if left.remove(&cell) != Some(side.clone()) {
                return true;
            }
        }
    }
    false
}

/// Count the accepted lines of a family, none of which may leak.
fn accepted(name: &str, lines: impl IntoIterator<Item = (Line, [usize; 2])>) -> [usize; 2] {
    let (mut kept, mut all) = (0, 0);
    for (line, count) in lines {
        all += 1;
        if let Ok(links) = trace(&scaled(&line), count, SIZE) {
            kept += 1;
            assert!(!leaks(&line, count, &links), "{name} {count:?}: {line:?}");
        }
    }
    println!("{name}: {kept} accepted of {all}, none leaks");
    [kept, all]
}

/// Rounded as the tracing does, so that both read the same line.
fn rounded(line: Line, count: [usize; 2]) -> Line {
    let round = |p: [f64; 2]| {
        [0, 1].map(|d| place(p[d], count[d], 1.0).unwrap() as f64 / (2 * HALF) as f64)
    };
    line.into_iter().map(round).collect()
}

#[test]
fn no_accepted_line_leaks() {
    let mut random = Random(3);
    for exact in [false, true] {
        let straight = (0..5000).map(|_| {
            let count = random.count();
            let line = [0; 2].map(|_| random.on_side(count, exact)).to_vec();
            (rounded(line, count), count)
        });
        assert!(accepted("straight", straight)[0] >= 2000);
        // Several contacts with the sides, some in a ring, with free points in between.
        let wild = (0..12_000).map(|_| {
            let count = random.count();
            let mut line = vec![random.on_side(count, exact)];
            for _ in 0..=random.below(3) {
                for _ in 0..random.below(3) {
                    line.push(random.inside(count, exact));
                }
                line.push(random.on_side(count, exact));
            }
            if random.below(4) == 0 {
                line.push(line[0]);
            }
            (rounded(line, count), count)
        });
        assert!(accepted("several contacts", wild)[0] >= 2000);
    }
    let rings = (0..5000).map(|_| {
        let count = [0; 2].map(|_| 8 + random.below(6));
        let (corners, start) = (3 + random.below(4), random.next());
        let mut ring: Line = (0..corners)
            .map(|k| {
                let angle = TAU * (start + (k as f64 + 0.6 * random.next()) / corners as f64);
                let radius = 1.0 + 2.9 * random.next();
                let middle = count.map(|n| 0.5 * n as f64);
                [
                    middle[0] + radius * angle.cos(),
                    middle[1] + radius * angle.sin(),
                ]
            })
            .collect();
        ring.push(ring[0]);
        (rounded(ring, count), count)
    });
    assert!(accepted("rings", rings)[0] >= 2000);
}

/// A right angle that touches a side between two centres once came off it.
#[test]
fn right_angles_on_a_side_hold() {
    let mut random = Random(11);
    for hair in [0.0, 1e-6, 1e-5, 1e-2] {
        let corners: Vec<_> = (0..4000)
            .map(|_| {
                // Two cells wide, such a corner could hold every centre.
                let count = random.count().map(|n| n + 1);
                let d = random.below(2);
                let (along, deep) = (count[d] as f64, count[1 - d] as f64);
                let tip = 1.0 + (random.next() * (2.0 * along - 4.0)).round() / 2.0;
                let end = random.below(2) == 1;
                let turn = TAU / 8.0 + hair * (random.next() - 0.5);
                // Up to the next side, at right angles but for rounding.
                let leg = |sense: f64, angle: f64| {
                    let (u, v) = (sense * angle.sin(), angle.cos());
                    let room = if sense < 0.0 { tip } else { along - tip };
                    let length = (room / u.abs()).min(deep / v);
                    [(tip + length * u).clamp(0.0, along), (length * v).min(deep)]
                };
                let line = [leg(-1.0, turn), [tip, 0.0], leg(1.0, TAU / 4.0 - turn)];
                let line = line.map(|[along, depth]| {
                    let mut point = [if end { deep - depth } else { depth }; 2];
                    point[d] = along;
                    point
                });
                (rounded(line.to_vec(), count), count)
            })
            .collect();
        let [kept, all] = accepted("right angles on a side", corners);
        assert!(
            hair != 0.0 && hair != 1e-2 || 50 * kept >= 49 * all,
            "{kept}"
        );
    }
}

#[test]
fn dykes_with_square_corners_are_kept() {
    let mut random = Random(17);
    let mut refused = 0;
    for _ in 0..4000 {
        let angle = TAU * random.next();
        let (cos, sin) = angle.sin_cos();
        let mut line = vec![[16.0 + 8.0 * random.next(), 16.0 + 8.0 * random.next()]];
        // Three legs of two to six cells, turning left or right.
        let mut step = [cos, sin];
        for _ in 0..3 {
            let (length, [x, y]) = (2.0 + 4.0 * random.next(), line[line.len() - 1]);
            line.push([x + length * step[0], y + length * step[1]]);
            let sense = if random.below(2) == 0 { 1.0 } else { -1.0 };
            step = [-sense * step[1], sense * step[0]];
        }
        refused += usize::from(trace(&scaled(&line), [40, 40], SIZE).is_err());
    }
    println!("square dykes: {refused} refused of 4000");
    assert_eq!(refused, 0);
}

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
        let found = trace(&line, count, SIZE).ok();
        line.reverse();
        let mut back = trace(&line, count, SIZE).ok();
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
        let found = trace(&scaled(&line), count, SIZE);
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
                faces.map(|links| places(&links)),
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

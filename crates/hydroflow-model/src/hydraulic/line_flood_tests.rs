//! No accepted structure lets water go from one compartment to another.

use std::{collections::BTreeSet, f64::consts::TAU};

use super::{
    compartments::rounds,
    tests::{SIZE, flood},
    *,
};

pub(super) type Line = Vec<[f64; 2]>;

pub(super) struct Random(pub u64);

impl Random {
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005) + 1;
        (self.0 >> 40) as f64 / (1_u64 << 24) as f64
    }

    pub fn below(&mut self, end: usize) -> usize {
        (self.next() * end as f64) as usize
    }

    /// In cells, anywhere or on a half cell, where centres and sides are.
    pub fn place(&mut self, count: usize, exact: bool) -> f64 {
        let value = self.next() * count as f64;
        if exact {
            (2.0 * value).round() / 2.0
        } else {
            value
        }
    }

    pub fn inside(&mut self, count: [usize; 2], exact: bool) -> [f64; 2] {
        count.map(|n| self.place(n, exact))
    }

    pub fn on_side(&mut self, count: [usize; 2], exact: bool) -> [f64; 2] {
        let mut point = self.inside(count, exact);
        let d = self.below(2);
        point[d] = (self.below(2) * count[d]) as f64;
        point
    }

    pub fn count(&mut self) -> [usize; 2] {
        [0; 2].map(|_| 2 + self.below(9))
    }
}

pub(super) fn scaled(line: &[[f64; 2]]) -> Line {
    line.iter().map(|p| p.map(|x| x * SIZE)).collect()
}

/// Faces of lines that a study would accept, or none.
fn accept(lines: &[Line], count: [usize; 2]) -> Option<Vec<Link>> {
    let traces: Vec<_> = (lines.iter())
        .map(|line| trace(&scaled(line), count, SIZE).ok())
        .collect::<Option<_>>()?;
    let found: Vec<_> = traces.iter().flat_map(|t| t.faces.clone()).collect();
    let places: BTreeSet<_> = found.iter().map(|l| (l.axis, l.cell)).collect();
    (places.len() == found.len() && contact(&traces, count.map(|n| n as f64 * SIZE)).is_none())
        .then_some(found)
}

/// Whether water can go from one compartment to another by the faces left open.
fn leaks(lines: &[Line], count: [usize; 2], links: &[Link]) -> bool {
    let exact: Vec<Vec<Point>> = (lines.iter())
        .map(|line| {
            let point = |p: &[f64; 2]| {
                [0, 1].map(|d| {
                    place(
                        aside(SIZE * p[d], count[d] as f64 * SIZE).unwrap(),
                        count[d],
                        SIZE,
                    )
                })
            };
            line.iter().map(point).collect()
        })
        .collect();
    let rounds = rounds(&exact, count, 1e-3 / SIZE);
    let mut left: BTreeSet<_> = (0..count[0] * count[1]).collect();
    while let Some(&k) = left.first() {
        let mut pool = 0_u128;
        for [i, j] in flood(links, count, [k % count[0], k / count[0]]) {
            left.remove(&(j * count[0] + i));
            pool |= 1 << (j * count[0] + i);
        }
        if rounds
            .iter()
            .any(|&bits| bits & pool != 0 && bits & pool != pool)
        {
            return true;
        }
    }
    false
}

/// Count the accepted cases of a family, none of which may leak.
fn accepted(name: &str, cases: impl IntoIterator<Item = (Vec<Line>, [usize; 2])>) -> [usize; 2] {
    let (mut kept, mut all) = (0, 0);
    for (lines, count) in cases {
        all += 1;
        if let Some(links) = accept(&lines, count) {
            kept += 1;
            assert!(!leaks(&lines, count, &links), "{name} {count:?}: {lines:?}");
        }
    }
    println!("{name}: {kept} accepted of {all}, none leaks");
    [kept, all]
}

#[test]
fn no_accepted_line_leaks() {
    let mut random = Random(3);
    for exact in [false, true] {
        let straight = (0..5000).map(|_| {
            let count = random.count();
            let line = [0; 2].map(|_| random.on_side(count, exact)).to_vec();
            (vec![line], count)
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
            (vec![line], count)
        });
        assert!(accepted("several contacts", wild)[0] >= 2000);
    }
    let rings = (0..5000).map(|_| {
        let count = [0; 2].map(|_| 8 + random.below(4));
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
        (vec![ring], count)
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
                (vec![line.to_vec()], count)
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

/// Two lobes that meet at one point, between two centres, in one or several lines.
#[test]
fn lobes_that_touch_by_their_tips_are_refused() {
    let count = [4, 6];
    let (low, high) = ([[0.0, 0.75], [4.0, 0.75]], [[4.0, 4.75], [0.0, 4.75]]);
    let tip = [2.0, 2.75];
    let eight = vec![low[0], tip, low[1], high[0], tip, high[1], low[0]];
    let apart = [vec![low[0], tip, low[1]], vec![high[0], tip, high[1]]];
    let mut inner = eight.clone();
    for point in &mut inner {
        point[0] = 1.0 + 0.5 * point[0];
    }
    for lines in [vec![eight], apart.to_vec()] {
        assert!(leaks(&lines, count, &every_face(&lines, count)));
        assert!(accept(&lines, count).is_none());
    }
    assert!(accept(&[inner], count).is_none());
    // Closer than a millimetre they count as touching. A centimetre apart, both lobes hold.
    let mut apart = apart;
    apart[1][1][1] += 1e-3;
    assert!(accept(&apart, count).is_none());
    apart[1][1][1] += 1e-2;
    let links = accept(&apart, count).unwrap();
    assert!(!leaks(&apart, count, &links));
}

fn every_face(lines: &[Line], count: [usize; 2]) -> Vec<Link> {
    let faces = |line: &Line| trace(&scaled(line), count, SIZE).unwrap().faces;
    lines.iter().flat_map(faces).collect()
}

/// Lines through common points, often placed between two centres.
#[test]
fn figures_that_touch_or_cross_do_not_leak() {
    let mut random = Random(23);
    let knot = |random: &mut Random, count: [usize; 2]| {
        let mut point = random.inside(count, true);
        for (d, n) in count.into_iter().enumerate() {
            point[d] = (point[d] + 0.25 * random.below(2) as f64).clamp(2.0, n as f64 - 2.0);
        }
        point
    };
    for exact in [false, true] {
        let mut eights = Vec::new();
        let mut several = Vec::new();
        for _ in 0..10_000 {
            let count = [0; 2].map(|_| 6 + random.below(6));
            let tip = knot(&mut random, count);
            // Two lobes through one point, as one line, then as two rings. Each has a blunt tip
            // and a base away from it.
            let mut lobe = |up: f64| {
                let at = |x: f64, y: f64| {
                    let round = |x: f64| if exact { (4.0 * x).round() / 4.0 } else { x };
                    let [x, y] = [tip[0] + round(x), tip[1] + up * round(y)];
                    [x.clamp(0.0, count[0] as f64), y.clamp(0.0, count[1] as f64)]
                };
                let runs = [0; 2].map(|_| 1.0 + 2.0 * random.next());
                let rises = runs.map(|run| run * random.next());
                [
                    at(-runs[0], 4.5),
                    at(-runs[0], rises[0]),
                    tip,
                    at(runs[1], rises[1]),
                    at(runs[1], 4.5),
                ]
            };
            let ([a, b, _, c, d], [e, f, _, g, h]) = (lobe(-1.0), lobe(1.0));
            eights.push((vec![vec![a, b, tip, g, h, e, f, tip, c, d, a]], count));
            eights.push((vec![vec![a, b, tip, f, e, h, g, tip, c, d, a]], count));
            // Rings that touch share a side. Further apart, they hold.
            let gap = [0.0, 0.25, 1.0, 1.5][random.below(4)];
            let second = [e, f, tip, g, h, e].map(|[x, y]| [x, (y + gap).min(count[1] as f64)]);
            let first = vec![a, b, tip, c, d, a];
            eights.push((vec![first, second.to_vec()], count));
            // Lines from side to side, one or two of them bent at the same point.
            let lines = (0..2 + random.below(2))
                .map(|_| {
                    let mut line = vec![random.on_side(count, exact)];
                    if random.below(4) > 0 {
                        line.push(tip);
                    }
                    line.push(random.on_side(count, exact));
                    line
                })
                .collect();
            several.push((lines, count));
        }
        assert!(accepted("figures of eight and touching rings", eights)[0] >= 2000);
        assert!(accepted("two or three structures", several)[0] >= 500);
    }
}

/// The tip lies on the wall but for the rounding of its coordinates, one or the other way.
#[test]
fn a_tip_against_an_oblique_wall_does_not_leak() {
    let mut random = Random(29);
    let mut cases = Vec::new();
    for k in 0..10_000 {
        let count = [0; 2].map(|_| 4 + random.below(7));
        let size = count.map(|n| n as f64);
        // From a point along a direction up to a side of the domain.
        let reach = |from: [f64; 2], angle: f64| {
            let step = [angle.cos(), angle.sin()];
            let room = [0, 1].map(|d| {
                let side = if step[d] > 0.0 { size[d] } else { 0.0 };
                (side - from[d]) / step[d]
            });
            let length = room[0].min(room[1]);
            [0, 1].map(|d| (from[d] + length * step[d]).clamp(0.0, size[d]))
        };
        let (middle, angle) = (random.inside(count, false), TAU * random.next());
        let wall = [angle, angle + TAU / 2.0].map(|angle| reach(middle, angle));
        let share = 0.2 + 0.6 * random.next();
        let gap = [0.0, 0.0, 1e-9, 1e-5, 1e-3][k % 5];
        let mut tip = [0, 1].map(|d| wall[0][d] + share * (wall[1][d] - wall[0][d]));
        tip[0] -= gap * angle.sin();
        tip[1] += gap * angle.cos();
        // Both legs leave on the same side of the wall, at right angles or more.
        let turn = TAU / 4.0 * random.next();
        let legs = [0.5 * turn, TAU / 4.0 + turn].map(|turn| reach(tip, angle + turn));
        cases.push((vec![wall.to_vec(), vec![legs[0], tip, legs[1]]], count));
    }
    assert!(accepted("tips against a wall", cases)[0] >= 300);
}

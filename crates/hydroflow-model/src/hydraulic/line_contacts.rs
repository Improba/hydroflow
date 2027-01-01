//! What comes near the tip of a line that crosses a link and comes back over it.
//!
//! If nothing touches the tip, a closed way that separates cells and takes one of its passes
//! takes the other too. So both centres of the link lie in the same compartment, and the grid
//! may join them. A side of the domain, another part of the line or another structure on the
//! tip could close a compartment there. A gap under `NEAR_M` counts as closed: it is not
//! surveyed, and the grid would leak through it.
//!
//! The line itself goes on from both ends of the tip, on the link. That is no contact as long
//! as it stays within `LEFT_M` of that end. From where it first leaves, it counts like any other
//! part. Distances are in metres, from the coordinates as given.

use super::{Link, Trace};

/// Distance under which two parts of structures count as touching.
pub(super) const NEAR_M: f64 = 1e-3;
/// Distance at which a line has left the end of its own tip, above `NEAR_M` so that a straight
/// line never counts as near.
const LEFT_M: f64 = 2e-3;

/// A point in metres.
type Place = [f64; 2];

/// The part of a line between two passes over the same link.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tip {
    /// Both passes, in the order of the walk. Past the end of a ring the first segment is the
    /// greater.
    first: Link,
    last: Link,
    /// Number of segments of the line.
    segments: usize,
}

/// A tip, and what comes near it: a segment, or a side of the domain if none.
pub(in super::super) struct Contact {
    pub line: usize,
    pub segments: [usize; 2],
    pub other: Option<(usize, usize)>,
}

/// Where the line has left one end of a tip: number of segments from there, then the place. None
/// if it ends before.
type Exit = Option<(usize, Place)>;

impl Tip {
    pub fn new(first: Link, last: Link, segments: usize) -> Self {
        Self {
            first,
            last,
            segments,
        }
    }

    /// Segments of the tip, both passes included, in the order of the walk.
    pub fn segments(self) -> impl Iterator<Item = usize> {
        let (first, last) = (self.first.segment, self.last.segment);
        let end = if first > last {
            last + self.segments
        } else {
            last
        };
        (first..=end).map(move |k| k % self.segments)
    }

    /// Places of the tip, from the link and back to it.
    fn places(self, points: &[Place]) -> Vec<Place> {
        let on_link = |link: Link| {
            let [a, b] = [points[link.segment], points[link.segment + 1]];
            [0, 1].map(|d| link.crossing[0] * a[d] + link.crossing[1] * b[d])
        };
        [on_link(self.first)]
            .into_iter()
            .chain(self.segments().skip(1).map(|k| points[k]))
            .chain([on_link(self.last)])
            .collect()
    }

    /// Follow the line back from the first end of the tip, or on from the last one.
    fn exit(self, points: &[Place], end: Place, back: bool, ring: bool) -> Exit {
        let mut from = end;
        for steps in 0..self.segments {
            let to = match (back, ring) {
                (true, false) => self.first.segment.checked_sub(steps)?,
                (true, true) => (self.first.segment + self.segments - steps) % self.segments,
                (false, false) => self.last.segment + 1 + steps,
                (false, true) => (self.last.segment + 1 + steps) % self.segments,
            };
            let to = *points.get(to)?;
            if squared(to, end) > LEFT_M * LEFT_M {
                // Where the segment leaves the circle that holds its start.
                let [[u, v], [x, y]] = [minus(to, from), minus(from, end)];
                let (length, along) = (u * u + v * v, u * x + v * y);
                let depth = (LEFT_M * LEFT_M - squared(from, end)).max(0.0);
                let share = ((along * along + length * depth).sqrt() - along) / length;
                return Some((steps, between(from, to, share.min(1.0))));
            }
            from = to;
        }
        None
    }

    /// Part of a segment of the same line that lies outside the tip, past both exits.
    fn outside(
        self,
        points: &[Place],
        segment: usize,
        ring: bool,
        [back, on]: [Exit; 2],
    ) -> Option<[Place; 2]> {
        let (first, last) = (self.first.segment, self.last.segment);
        let within = if first > last {
            segment > first || segment < last
        } else {
            first < segment && segment < last
        };
        if within {
            return None;
        }
        // Steps from either end of the tip. An open line has only one way to each segment.
        let steps = |from: usize, to: usize| {
            if ring {
                Some((to + self.segments - from) % self.segments)
            } else {
                to.checked_sub(from)
            }
        };
        let mut part = [points[segment], points[segment + 1]];
        for (steps, exit, end) in [
            (steps(segment, first), back, 1),
            (steps(last, segment), on, 0),
        ] {
            if let Some(steps) = steps {
                let (left, place) = exit?;
                if steps < left {
                    return None;
                }
                if steps == left {
                    part[end] = place;
                }
            }
        }
        Some(part)
    }
}

/// Least and greatest coordinates.
#[derive(Clone, Copy)]
struct Extent([Place; 2]);

impl Extent {
    fn of(places: &[Place]) -> Self {
        let first = Self([places[0]; 2]);
        (places.iter()).fold(first, |all, &place| all.join(Self([place; 2])))
    }

    fn join(self, other: Self) -> Self {
        Self([
            [0, 1].map(|d| self.0[0][d].min(other.0[0][d])),
            [0, 1].map(|d| self.0[1][d].max(other.0[1][d])),
        ])
    }

    fn near(self, other: Self) -> bool {
        (0..2)
            .all(|d| self.0[0][d] < other.0[1][d] + NEAR_M && other.0[0][d] < self.0[1][d] + NEAR_M)
    }
}

/// Extents of successive segments, by pairs of pairs. The first one holds them all.
struct Tree {
    extents: Vec<Option<Extent>>,
    leaves: usize,
}

impl Tree {
    fn new(segments: impl ExactSizeIterator<Item = Extent>) -> Self {
        let leaves = segments.len().next_power_of_two();
        let mut extents = vec![None; 2 * leaves];
        for (k, extent) in segments.enumerate() {
            extents[leaves + k] = Some(extent);
        }
        for k in (1..leaves).rev() {
            extents[k] = match [extents[2 * k], extents[2 * k + 1]] {
                [Some(a), Some(b)] => Some(a.join(b)),
                [a, _] => a,
            };
        }
        Self { extents, leaves }
    }

    /// First segment near an extent that satisfies a test.
    fn find(&self, near: Extent, test: impl Fn(usize) -> bool) -> Option<usize> {
        let mut next = vec![1];
        while let Some(k) = next.pop() {
            if self.extents[k].is_some_and(|extent| extent.near(near)) {
                if k < self.leaves {
                    next.extend([2 * k + 1, 2 * k]);
                } else if test(k - self.leaves) {
                    return Some(k - self.leaves);
                }
            }
        }
        None
    }
}

fn between(a: Place, b: Place, share: f64) -> Place {
    [0, 1].map(|d| a[d] + share * (b[d] - a[d]))
}

fn minus(a: Place, b: Place) -> Place {
    [a[0] - b[0], a[1] - b[1]]
}

/// Squared distance.
fn squared(a: Place, b: Place) -> f64 {
    let [x, y] = minus(a, b);
    x * x + y * y
}

fn to_segment(place: Place, [a, b]: [Place; 2]) -> f64 {
    let ([u, v], [x, y]) = (minus(b, a), minus(place, a));
    // No share on a segment without length.
    let share = (x * u + y * v) / (u * u + v * v);
    let share = if share > 0.0 { share.min(1.0) } else { 0.0 };
    squared(place, between(a, b, share))
}

/// Whether two segments come within a millimetre. Their ends are put in order first, so the answer
/// does not depend on the sense of either, to the last bit.
pub(super) fn near(one: [Place; 2], two: [Place; 2]) -> bool {
    let [one, two] = [one, two].map(super::ordered);
    let side = |[a, b]: [Place; 2], p: Place| {
        let ([u, v], [x, y]) = (minus(b, a), minus(p, a));
        u * y - v * x > 0.0
    };
    let touches = |place: &Place, ends| to_segment(*place, ends) < NEAR_M * NEAR_M;
    one.iter().any(|place| touches(place, two))
        || two.iter().any(|place| touches(place, one))
        || side(one, two[0]) != side(one, two[1]) && side(two, one[0]) != side(two, one[1])
}

/// First tip of these lines that something else comes near, on a grid that ends at `end`.
pub(in super::super) fn contact(lines: &[Trace], end: Place) -> Option<Contact> {
    if lines.iter().all(|line| line.tips.is_empty()) {
        return None;
    }
    let names: Vec<_> = (lines.iter().enumerate())
        .flat_map(|(k, line)| (0..line.places.len() - 1).map(move |segment| (k, segment)))
        .collect();
    let ends = |(line, segment): (usize, usize)| {
        let places = &lines[line].places;
        [places[segment], places[segment + 1]]
    };
    let tree = Tree::new(names.iter().map(|&name| Extent::of(&ends(name))));
    for (k, line) in lines.iter().enumerate() {
        let points = &line.places;
        let ring = line.ring;
        for &tip in &line.tips {
            let places = tip.places(points);
            let extent = Extent::of(&places);
            let found = |other| {
                Some(Contact {
                    line: k,
                    segments: [tip.first.segment, tip.last.segment],
                    other,
                })
            };
            let [low, high] = extent.0;
            if (0..2).any(|d| low[d] < NEAR_M || high[d] > end[d] - NEAR_M) {
                return found(None);
            }
            let back = tip.exit(points, places[0], true, ring);
            let on = tip.exit(points, places[places.len() - 1], false, ring);
            let touches = |at: usize| {
                let (other, segment) = names[at];
                let part = if other == k {
                    tip.outside(points, segment, ring, [back, on])
                } else {
                    Some(ends(names[at]))
                };
                part.is_some_and(|part| {
                    places.windows(2).any(|ends| near([ends[0], ends[1]], part))
                })
            };
            if let Some(at) = tree.find(extent, touches) {
                return found(Some(names[at]));
            }
        }
    }
    None
}

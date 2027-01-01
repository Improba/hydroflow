//! What touches the tip of a line that crosses a link and comes back over it.
//!
//! If nothing touches the tips over an open link, following each of them leads from one of its
//! centres to the other. So both lie in the same compartment, and the grid may join them. A
//! side of the domain, another part of the line or another structure on a tip could close a
//! compartment there.

use super::{HALF, Link, Point, Trace, above, centre};

/// Segments tested together before one by one.
const BLOCK: usize = 64;

/// The part of a line between two passes over the same link.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tip {
    /// Segments of both passes, in the order of the walk. Past the end of a ring the first is
    /// the greater.
    first: usize,
    last: usize,
    /// Number of segments of the line.
    segments: usize,
    axis: usize,
    cell: [usize; 2],
}

/// A tip, and the segment that touches it.
pub(in super::super) struct Contact {
    pub line: usize,
    pub segments: [usize; 2],
    pub other: usize,
    pub segment: usize,
}

/// Least and greatest coordinates.
type Extent = [Point; 2];

impl Tip {
    pub fn new(first: Link, last: Link, segments: usize) -> Self {
        Self {
            first: first.segment,
            last: last.segment,
            segments,
            axis: first.axis,
            cell: first.cell,
        }
    }

    /// Segments of the tip, both passes included, in the order of the walk.
    pub fn segments(self) -> impl Iterator<Item = usize> {
        let end = if self.first > self.last {
            self.last + self.segments
        } else {
            self.last
        };
        (self.first..=end).map(move |k| k % self.segments)
    }

    fn holds(self, segment: usize) -> bool {
        if self.first > self.last {
            segment >= self.first || segment <= self.last
        } else {
            (self.first..=self.last).contains(&segment)
        }
    }

    /// The tip lies between the link and the points that follow its first pass.
    fn extent(self, points: &[Point]) -> Extent {
        let mut ends = [self.cell.map(centre); 2];
        ends[0][self.axis] -= 2 * HALF;
        self.segments()
            .skip(1)
            .fold(ends, |all, k| join(all, [points[k]; 2]))
    }

    /// Whether a segment of some line touches the tip, beyond the link.
    fn touched(self, points: &[Point], count: [usize; 2], other: [Point; 2]) -> bool {
        let d = 1 - self.axis;
        let row = self.cell[d];
        let past = |gap| above(gap, row, count[d]);
        let beyond = past(points[self.first + 1][d] - centre(row));
        self.segments().any(|k| {
            let [a, b] = [points[k], points[k + 1]];
            // Both passes count from the link on.
            let whole = k != self.first && k != self.last;
            let counts = |gap: i128| whole || past(gap) == beyond;
            let (u, v) = (minus(b, a), minus(other[1], other[0]));
            let apart = minus(other[0], a);
            let area = cross(u, v);
            if a == b {
                // Its neighbours hold this point.
                false
            } else if area != 0 {
                let sense = area.signum();
                let size = area * sense;
                let along = cross(apart, v) * sense;
                let across = cross(apart, u) * sense;
                (0..=size).contains(&along)
                    && (0..=size).contains(&across)
                    && counts((a[d] - centre(row)) * size + along * u[d])
            } else if cross(apart, u) != 0 {
                false
            } else {
                // On one straight line, they share a part that ends at some of these points.
                [a, b, other[0], other[1]].into_iter().any(|point| {
                    within(point, [a, b]) && within(point, other) && counts(point[d] - centre(row))
                })
            }
        })
    }
}

fn minus(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross(a: Point, b: Point) -> i128 {
    a[0] * b[1] - a[1] * b[0]
}

fn join(a: Extent, b: Extent) -> Extent {
    [
        [0, 1].map(|d| a[0][d].min(b[0][d]).min(b[1][d])),
        [0, 1].map(|d| a[1][d].max(b[0][d]).max(b[1][d])),
    ]
}

fn extent(points: &[Point]) -> Extent {
    points
        .iter()
        .fold([points[0]; 2], |all, &point| join(all, [point; 2]))
}

fn apart(a: Extent, b: Extent) -> bool {
    (0..2).any(|d| a[1][d] < b[0][d] || b[1][d] < a[0][d])
}

fn within(point: Point, ends: [Point; 2]) -> bool {
    !apart([point; 2], extent(&ends))
}

/// First contact between a tip of these lines and another part of them.
pub(in super::super) fn contact(lines: &[Trace], count: [usize; 2]) -> Option<Contact> {
    if lines.iter().all(|line| line.tips.is_empty()) {
        return None;
    }
    // Consecutive blocks share a point, since their segments do.
    let blocks: Vec<Vec<_>> = (lines.iter())
        .map(|line| {
            let starts = (0..line.points.len() - 1).step_by(BLOCK);
            starts
                .map(|start| {
                    let end = (start + BLOCK).min(line.points.len() - 1);
                    (start..end, extent(&line.points[start..=end]))
                })
                .collect()
        })
        .collect();
    for (k, line) in lines.iter().enumerate() {
        for tip in &line.tips {
            let near = tip.extent(&line.points);
            for (other, blocks) in blocks.iter().enumerate() {
                let close = blocks.iter().filter(|block| !apart(block.1, near));
                for segment in close.flat_map(|block| block.0.clone()) {
                    if other == k && tip.holds(segment) {
                        continue;
                    }
                    let ends = [0, 1].map(|d| lines[other].points[segment + d]);
                    if !apart(extent(&ends), near) && tip.touched(&line.points, count, ends) {
                        return Some(Contact {
                            line: k,
                            segments: [tip.first, tip.last],
                            other,
                            segment,
                        });
                    }
                }
            }
        }
    }
    None
}

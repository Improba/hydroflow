//! Grid faces that carry a surveyed line.
//!
//! A link joins the centres of two cells that share a face. The face belongs to the structure
//! if the line crosses its link an odd number of times. So the sense of the line does not
//! matter, and any way from centre to centre between both sides of a line that is closed, or
//! that ends on the sides of the domain, meets a face.
//!
//! Coordinates are rounded once, then every comparison is exact. Each centre stands off by an
//! infinitesimal `(ε, ε²)` towards the middle of the grid, so none lies on the line.

use std::collections::{BTreeMap, btree_map::Entry};

#[path = "line_contacts.rs"]
mod contacts;
use contacts::Tip;
pub(super) use contacts::contact;

/// Distance in metres within which a point lies on a side of the domain, from inside or outside.
/// It covers the rounding of projected coordinates and nothing else.
const ROUNDING_M: f64 = 1e-6;
/// Cosine below which two directions oppose each other. Rounding can take a right angle there.
const OPPOSED: f64 = -1e-5;
/// Half a cell in the unit of the exact coordinates. Points are rounded to two units, 2^-40 cell:
/// finer than binary64 coordinates can hold beyond a few thousand cells, and far finer than any survey.
///
/// With `nx ny ≤ 4e6 < 2^22`, a coordinate stays below `2^22 · 2^41 = 2^63` in any shape of grid.
/// The only products multiply an extent along x by one along y, so each stays below
/// `nx ny · 2^82 < 2^104` and their difference below `2^105`, well within 127 bits.
const HALF: i128 = 1 << 40;

/// Half length of a link in cells, widened by 2^-20 cell. Rounding moves a coordinate by less than
/// 2^-29 cell on the largest grid: 2^-40 for the exact unit, and a few times 2^-31 for its
/// calculation from up to 2^22 cells. So the line as given has a point beside each link that the
/// rounded line crosses, and as near to its row. Levels move by 2^-20 of their change over a cell.
const BESIDE: f64 = 0.5 + 1.0 / (1 << 20) as f64;

/// A point in units of `HALF`, from the origin of the grid.
type Point = [i128; 2];

/// One face under the line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Link {
    /// 0 for a face crossed by x, 1 for a face crossed by y.
    pub axis: usize,
    /// `(i, j)`, the cell after the face.
    pub cell: [usize; 2],
    /// Segment of the line that crosses the link.
    pub segment: usize,
    /// Weights of both ends of that segment at its point nearest to the centre of the face.
    pub weights: [f64; 2],
    /// The same where it crosses the link.
    crossing: [f64; 2],
    /// 1 where the left of the line lies before the face, -1 where it lies after.
    pub sign: f64,
}

/// A line on the grid.
pub(super) struct Trace {
    /// Faces that carry the line, in the order of the grid.
    pub faces: Vec<Link>,
    /// Points as given.
    places: Vec<[f64; 2]>,
    /// Whether the line closes, once rounded.
    ring: bool,
    /// Parts that cross a link and come back over it, without a face.
    tips: Vec<Tip>,
}

/// Put a line on a grid of `count` cells of width `size` from the origin. Where the line has
/// tips, [`contact`] must then find nothing near them.
pub(super) fn trace(line: &[[f64; 2]], count: [usize; 2], size: f64) -> Result<Trace, String> {
    // Points beside a side of the grid move to it here, once, for the faces and the levels alike.
    let mut line = line.to_vec();
    let mut points = Vec::with_capacity(line.len());
    for (k, point) in line.iter_mut().enumerate() {
        for d in 0..2 {
            point[d] = aside(point[d], count[d] as f64 * size)
                .ok_or_else(|| format!("line[{k}] lies outside the grid"))?;
        }
        points.push([0, 1].map(|d| place(point[d], count[d], size)));
    }
    let line = &line[..];
    let mut passes = BTreeMap::<_, (Link, Option<Link>)>::new();
    for (segment, ends) in points.windows(2).enumerate() {
        for axis in 0..2 {
            cross(axis, [ends[0], ends[1]], count, |mut link| {
                link.segment = segment;
                let ends = [line[segment], line[segment + 1]];
                link.weights = nearest(&link, ends, size);
                link.crossing = crossing(&link, ordered(ends), size);
                if ordered(ends) != ends {
                    link.crossing.reverse();
                }
                match passes.entry((axis, link.cell[1], link.cell[0])) {
                    Entry::Vacant(entry) => {
                        entry.insert((link, None));
                    }
                    Entry::Occupied(mut entry) => {
                        let (first, second) = entry.get_mut();
                        if let Some(second) = second {
                            return Err(format!(
                                "line passes three times or more between the same two cell centres, in segments {}, {} and {segment}. Simplify it to the scale of the grid or use smaller cells",
                                first.segment, second.segment
                            ));
                        }
                        *second = Some(link);
                    }
                }
                Ok(())
            })?;
        }
    }
    let (mut faces, mut tips) = (Vec::new(), Vec::new());
    for &(first, second) in passes.values() {
        match second {
            None => faces.push(first),
            Some(second) => tips.push(tip(line, &points, [first, second])?),
        }
    }
    if faces.is_empty() {
        return Err("line separates no two neighbouring cell centres, so it has no cell side. Check its length and position or use smaller cells".into());
    }
    Ok(Trace {
        faces,
        places: line.to_vec(),
        ring: points.first() == points.last(),
        tips,
    })
}

/// A coordinate, moved to the side of the grid if it is beside it. None outside the grid.
fn aside(value: f64, end: f64) -> Option<f64> {
    if !(-ROUNDING_M..=end + ROUNDING_M).contains(&value) {
        None
    } else if value <= ROUNDING_M {
        Some(0.0)
    } else if value >= end - ROUNDING_M {
        Some(end)
    } else {
        Some(value)
    }
}

/// Exact coordinate of a point of the grid. Rounding starts from the middle of the grid, so
/// that mirrored points stay mirrored.
fn place(value: f64, count: usize, size: f64) -> i128 {
    let cells = (value - 0.5 * (count as f64 * size)) / size;
    2 * (cells * HALF as f64).round() as i128 + count as i128 * HALF
}

/// Coordinate of the centre of a row of cells.
fn centre(row: usize) -> i128 {
    (2 * row as i128 + 1) * HALF
}

/// Sense of the infinitesimal shift of a centre, towards the middle. On the middle it is up.
fn shift(row: usize, count: usize) -> i128 {
    if 2 * row < count { 1 } else { -1 }
}

/// Side of a row of centres on which a point lies, from its distance to them, never zero.
fn above(gap: i128, row: usize, count: usize) -> i128 {
    if gap == 0 {
        -shift(row, count)
    } else {
        gap.signum()
    }
}

/// Both ends of a segment in an order that does not depend on its sense.
fn ordered([from, to]: [[f64; 2]; 2]) -> [[f64; 2]; 2] {
    if from <= to { [from, to] } else { [to, from] }
}

/// Weights of the ends of a segment at its point nearest to the centre of a face. They divide by
/// the length of the segment, so no angle makes them ill conditioned.
fn nearest(link: &Link, [from, to]: [[f64; 2]; 2], size: f64) -> [f64; 2] {
    let centre = [0, 1].map(|d| {
        let half = if d == link.axis { 0.0 } else { 0.5 };
        (link.cell[d] as f64 + half) * size
    });
    let step = [0, 1].map(|d| to[d] - from[d]);
    let along = |start: [f64; 2]| {
        let gap = [0, 1].map(|d| centre[d] - start[d]);
        gap[0] * step[0] + gap[1] * step[1]
    };
    let square = step[0] * step[0] + step[1] * step[1];
    [-along(to), along(from)].map(|part| (part / square).clamp(0.0, 1.0))
}

/// Weights of the ends of a segment where it crosses a link, for the ends of a tip: at the point
/// nearest to the row of centres, among those beside the link.
fn crossing(link: &Link, [from, to]: [[f64; 2]; 2], size: f64) -> [f64; 2] {
    let (along, across) = (link.axis, 1 - link.axis);
    let part = |d: usize, half: f64, end: [f64; 2]| {
        // Rounded only once, since a segment may meet the row at a very small angle.
        (link.cell[d] as f64 + half).mul_add(size, -end[d])
    };
    let rise = to[across] - from[across];
    let met =
        [-part(across, 0.5, to), part(across, 0.5, from)].map(|gap| (gap / rise).clamp(0.0, 1.0));
    let run = to[along] - from[along];
    if run == 0.0 {
        return met;
    }
    let ends = [-BESIDE, BESIDE].map(|half| (part(along, half, from) / run).clamp(0.0, 1.0));
    let (low, high) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
    if (low..=high).contains(&met[1]) {
        met
    } else {
        let share = met[1].clamp(low, high);
        [1.0 - share, share]
    }
}

/// Visit the links along `axis` that a segment crosses, one at most in each row of centres.
fn cross(
    axis: usize,
    [from, to]: [Point; 2],
    count: [usize; 2],
    mut visit: impl FnMut(Link) -> Result<(), String>,
) -> Result<(), String> {
    let other = 1 - axis;
    let step = [to[0] - from[0], to[1] - from[1]];
    let past = |point: Point, row| above(point[other] - centre(row), row, count[other]);
    // Side of the segment on which a centre lies.
    let side = |k: usize, row: usize| {
        let mut cell = [k; 2];
        cell[other] = row;
        let [x, y] = [0, 1].map(|d| centre(cell[d]) - from[d]);
        let area = step[0] * y - step[1] * x;
        [
            area,
            -step[1] * shift(cell[0], count[0]),
            step[0] * shift(cell[1], count[1]),
        ]
        .into_iter()
        .find(|&term| term != 0)
        .map_or(0, i128::signum)
    };
    let (low, high) = (from[other].min(to[other]), from[other].max(to[other]));
    let first = (low / (2 * HALF)) as usize;
    let last = ((high / (2 * HALF)) as usize + 1).min(count[other]);
    for row in first..last {
        if past(from, row) == past(to, row) {
            continue;
        }
        // Centres of the row change side once. Find the first one past the segment.
        let start = side(0, row);
        let (mut before, mut after) = (0, count[axis]);
        while before + 1 < after {
            let middle = before.midpoint(after);
            if side(middle, row) == start {
                before = middle;
            } else {
                after = middle;
            }
        }
        if after == count[axis] {
            continue;
        }
        let mut cell = [after; 2];
        cell[other] = row;
        // Walking north the left is west, before the face. Walking east it is north, after it.
        let forward = (step[other] > 0) == (axis == 0);
        visit(Link {
            axis,
            cell,
            segment: 0,
            weights: [0.0; 2],
            crossing: [0.0; 2],
            sign: if forward { 1.0 } else { -1.0 },
        })?;
    }
    Ok(())
}

/// The part of a line between two passes over one link, if it goes forward there. It then goes
/// round no centre. A ring may do so along either part.
fn tip(line: &[[f64; 2]], points: &[Point], [first, second]: [Link; 2]) -> Result<Tip, String> {
    let segments = points.len() - 1;
    let found = Tip::new(first, second, segments);
    let ring = points[0] == points[segments];
    [Some(found), ring.then(|| Tip::new(second, first, segments))]
        .into_iter()
        .flatten()
        .find(|tip| {
            let steps: Vec<_> = tip
                .segments()
                .filter(|&k| points[k] != points[k + 1])
                .map(|k| [0, 1].map(|d| line[k + 1][d] - line[k][d]))
                .collect();
            // Both senses, since rounding could tell them apart.
            goes_forward(steps.iter()) && goes_forward(steps.iter().rev())
        })
        .ok_or_else(|| {
            format!(
                "line turns back between its two passes by the same two cell centres, in segments {} and {}. Simplify it to the scale of the grid or use smaller cells",
                first.segment, second.segment
            )
        })
}

/// Whether no two directions oppose each other.
fn goes_forward<'a>(mut steps: impl Iterator<Item = &'a [f64; 2]>) -> bool {
    let Some(&first) = steps.next() else {
        return true;
    };
    let (mut right, mut left) = (first, first);
    let agree = |[x, y]: [f64; 2], [u, v]: [f64; 2]| {
        x * u + y * v >= OPPOSED * (libm::hypot(x, y) * libm::hypot(u, v))
    };
    let turn = |[x, y]: [f64; 2], [u, v]: [f64; 2]| x * v - y * u;
    steps.all(|&step| {
        let fits = agree(right, step) && agree(left, step);
        if turn(right, step) < 0.0 {
            right = step;
        }
        if turn(left, step) > 0.0 {
            left = step;
        }
        fits
    })
}

#[cfg(test)]
#[path = "line_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "line_flood_tests.rs"]
mod flood_tests;

#[cfg(test)]
#[path = "line_compartments.rs"]
mod compartments;

#[cfg(test)]
#[path = "line_symmetry_tests.rs"]
mod symmetry_tests;

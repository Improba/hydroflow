//! Grid faces that carry a surveyed line.
//!
//! A link joins the centres of two cells that share a face. The face belongs to the structure
//! if the line crosses its link an odd number of times. So the sense of the line does not
//! matter, and any way from centre to centre between both sides of a line that is closed, or
//! that ends on the sides of the domain, meets a face.
//!
//! Coordinates are rounded once, then every comparison is exact. Each centre stands off by an
//! infinitesimal `(ε, ε²)` towards the middle of the grid, so none lies on the line.

use std::{collections::BTreeMap, f64::consts::FRAC_PI_2};

/// How far outside the grid a point may lie, in metres. It covers the rounding of projected
/// coordinates and nothing else.
const ROUNDING_M: f64 = 1e-6;
/// Excess over a right angle, in radians, that rounding can give to a right angle.
const RIGHT_ANGLE: f64 = 1e-5;
/// Half a cell in the unit of the exact coordinates. Points are rounded to two units.
const HALF: i128 = 1 << 20;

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
    /// Weights of both ends of that segment at the crossing.
    pub weights: [f64; 2],
    /// 1 where the left of the line lies before the face, -1 where it lies after.
    pub sign: f64,
}

/// Faces that carry a line, in the order of the grid. The grid has `count` cells of width
/// `size` from the origin.
pub(super) fn trace(line: &[[f64; 2]], count: [usize; 2], size: f64) -> Result<Vec<Link>, String> {
    let mut points = Vec::with_capacity(line.len());
    for (k, point) in line.iter().enumerate() {
        let exact = [0, 1].map(|d| place(point[d], count[d], size));
        let [Some(x), Some(y)] = exact else {
            return Err(format!("line[{k}] lies outside the grid"));
        };
        points.push([x, y]);
    }
    let mut passes = BTreeMap::<_, Vec<Link>>::new();
    for (segment, ends) in points.windows(2).enumerate() {
        for axis in 0..2 {
            cross(axis, [ends[0], ends[1]], count, |mut link| {
                link.segment = segment;
                let key = (axis, link.cell[1], link.cell[0]);
                passes.entry(key).or_default().push(link);
            });
        }
    }
    let mut faces = Vec::new();
    for links in passes.values() {
        match links[..] {
            [link] => faces.push(link),
            [first, second] => between(line, &points, count, [first.segment, second.segment])?,
            _ => {
                let names: Vec<_> = (links.iter().take(4))
                    .map(|link| link.segment.to_string())
                    .collect();
                return Err(format!(
                    "line passes {} times between the same two cell centres, in segments {}{}. Simplify it to the scale of the grid or use smaller cells",
                    links.len(),
                    names.join(", "),
                    if links.len() > 4 { "..." } else { "" }
                ));
            }
        }
    }
    if faces.is_empty() {
        return Err("line separates no two neighbouring cell centres, so it has no cell side. Check its length and position or use smaller cells".into());
    }
    Ok(faces)
}

/// Exact coordinate, or none outside the grid. Rounding starts from the middle of the grid, so
/// that mirrored points stay mirrored.
fn place(value: f64, count: usize, size: f64) -> Option<i128> {
    let end = count as f64 * size;
    if !(-ROUNDING_M..=end + ROUNDING_M).contains(&value) {
        return None;
    }
    let cells = value.clamp(0.0, end) / size - 0.5 * count as f64;
    Some(2 * (cells * HALF as f64).round() as i128 + count as i128 * HALF)
}

/// Visit the links along `axis` that a segment crosses, one at most in each row of centres.
fn cross(axis: usize, [from, to]: [Point; 2], count: [usize; 2], mut visit: impl FnMut(Link)) {
    let other = 1 - axis;
    let centre = |k: usize| (2 * k as i128 + 1) * HALF;
    // Sense of the infinitesimal, towards the middle. A centre on the middle moves up.
    let shift = |d: usize, k: usize| if 2 * k < count[d] { 1 } else { -1 };
    let step = [to[0] - from[0], to[1] - from[1]];
    let above = |point: Point, row: usize| {
        let gap = point[other] - centre(row);
        if gap == 0 {
            -shift(other, row)
        } else {
            gap.signum()
        }
    };
    // Side of the segment on which a centre lies.
    let side = |k: usize, row: usize| {
        let mut cell = [k; 2];
        cell[other] = row;
        let [x, y] = [0, 1].map(|d| centre(cell[d]) - from[d]);
        let area = step[0] * y - step[1] * x;
        [
            area,
            -step[1] * shift(0, cell[0]),
            step[0] * shift(1, cell[1]),
        ]
        .into_iter()
        .find(|&term| term != 0)
        .map_or(0, i128::signum)
    };
    let (low, high) = (from[other].min(to[other]), from[other].max(to[other]));
    let first = (low / (2 * HALF)) as usize;
    let last = ((high / (2 * HALF)) as usize + 1).min(count[other]);
    for row in first..last {
        if above(from, row) == above(to, row) {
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
        let parts = [to[other] - centre(row), centre(row) - from[other]];
        // Walking north the left is west, before the face. Walking east it is north, after it.
        let forward = (step[other] > 0) == (axis == 0);
        visit(Link {
            axis,
            cell,
            segment: 0,
            weights: parts.map(|part| part as f64 / step[other] as f64),
            sign: if forward { 1.0 } else { -1.0 },
        });
    }
}

/// Accept two passes over one link if the line goes forward between them. It then holds no
/// centre, and the face is free. A ring may do so along either of its parts.
fn between(
    line: &[[f64; 2]],
    points: &[Point],
    count: [usize; 2],
    [first, second]: [usize; 2],
) -> Result<(), String> {
    let segments = points.len() - 1;
    let direct = forward(line, points, count, first..=second);
    let ring = points[0] == points[segments];
    if direct.is_ok()
        || ring && forward(line, points, count, (second..segments).chain(0..=first)).is_ok()
    {
        return Ok(());
    }
    direct.map_err(|why| {
        format!(
            "line {why} between its two passes by the same two cell centres, in segments {first} and {second}. Simplify it to the scale of the grid or use smaller cells"
        )
    })
}

/// Whether no two of these successive segments oppose each other, without a contact with a
/// side of the domain in between: that side would close a compartment that the grid loses.
fn forward(
    line: &[[f64; 2]],
    points: &[Point],
    count: [usize; 2],
    segments: impl Iterator<Item = usize>,
) -> Result<(), &'static str> {
    let mut start = None;
    let (mut low, mut high) = (0.0_f64, 0.0_f64);
    for (k, segment) in segments.enumerate() {
        let from = points[segment];
        if k > 0 && (0..2).any(|d| from[d] == 0 || from[d] == 2 * HALF * count[d] as i128) {
            return Err("touches a side of the domain");
        }
        if from == points[segment + 1] {
            continue;
        }
        let [u, v] = [0, 1].map(|d| line[segment + 1][d] - line[segment][d]);
        let [x, y] = *start.get_or_insert([u, v]);
        let angle = (x * v - y * u).atan2(x * u + y * v);
        (low, high) = (low.min(angle), high.max(angle));
        if high - low > FRAC_PI_2 + RIGHT_ANGLE {
            return Err("turns back");
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "line_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "line_flood_tests.rs"]
mod flood_tests;

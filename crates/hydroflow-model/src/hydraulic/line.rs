//! Grid faces that carry a surveyed line.
//!
//! Each point moves to the nearest grid node, then the walk goes from node to node along cell
//! sides, never away from the next node. Successive sides share a node, so the chain is
//! watertight: water can only pass from one side of it to the other through its faces.

use std::{cmp::Ordering, collections::BTreeSet};

/// One face of the chain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Link {
    /// 0 for a face crossed by x, 1 for a face crossed by y.
    pub axis: usize,
    /// `(i, j)`, the cell after the face.
    pub cell: [usize; 2],
    /// Segment of the line that it follows.
    pub segment: usize,
    /// Position of the middle of the face along that segment, from 0 to 1.
    pub share: f64,
    /// 1 where the left of the line lies before the face, -1 where it lies after.
    pub sign: f64,
}

/// Faces that carry a line, in the order of its walk. The grid has `count` cells of width
/// `size` from the origin.
pub(super) fn trace(line: &[[f64; 2]], count: [usize; 2], size: f64) -> Result<Vec<Link>, String> {
    let mut nodes = Vec::with_capacity(line.len());
    for (k, point) in line.iter().enumerate() {
        let node = [0, 1].map(|d| snap(point[d] / size, count[d]));
        let [Some(i), Some(j)] = node else {
            return Err(format!("line[{k}] lies outside the grid"));
        };
        nodes.push([i, j]);
    }
    let mut chain: Vec<Link> = Vec::new();
    for (segment, ends) in nodes.windows(2).enumerate() {
        walk(ends[0], ends[1], count, |mut link| {
            link.segment = segment;
            // Going back over the last face removes it: nothing stands between both walks.
            match chain.last() {
                Some(last) if (last.axis, last.cell) == (link.axis, link.cell) => {
                    chain.pop();
                }
                _ => chain.push(link),
            }
        });
    }
    if chain.is_empty() {
        return Err("line is shorter than one cell side once moved to the grid nodes".into());
    }
    let mut seen = BTreeSet::new();
    for link in &chain {
        let place = link.cell[link.axis];
        if place == 0 || place == count[link.axis] {
            return Err(format!(
                "line follows a side of the domain in segment {}",
                link.segment
            ));
        }
        if !seen.insert((link.axis, link.cell)) {
            return Err(format!(
                "line passes twice over the same cell side, the second time in segment {}",
                link.segment
            ));
        }
    }
    Ok(chain)
}

/// Nearest node. Halfway, the one nearer to the middle of the grid, so that mirrored points
/// have mirrored nodes.
fn snap(place: f64, count: usize) -> Option<usize> {
    let low = place.floor();
    let rest = place - low;
    let up = rest > 0.5 || (rest == 0.5 && place < 0.5 * count as f64);
    let node = low + f64::from(u8::from(up));
    (0.0..=count as f64)
        .contains(&node)
        .then_some(node as usize)
}

/// Go from one node to another by cell sides, each time to the node nearer to the straight
/// segment. On a tie the axis of the first step comes first, and x before it. A segment that ends on a side of the domain leaves it or
/// meets it straight, or its last faces would lie on that side and serve for nothing.
fn walk(from: [usize; 2], to: [usize; 2], count: [usize; 2], mut visit: impl FnMut(Link)) {
    let [m, n] = [0, 1].map(|d| from[d].abs_diff(to[d]) as i128);
    let forward = [0, 1].map(|d| to[d] >= from[d]);
    let node = |d: usize, done: i128| {
        let done = done as usize;
        if forward[d] {
            from[d] + done
        } else {
            from[d] - done
        }
    };
    let side = |d: usize, done: i128| [0, count[d]].contains(&node(d, done));
    let (mut p, mut q) = (0, 0);
    let mut x_first = None;
    while p < m || q < n {
        // Twice the area between the segment and the next node, for either step.
        let (by_x, by_y) = ((p + 1) * n - q * m, p * n - (q + 1) * m);
        let along_x = if p == m || q == n {
            q == n
        } else {
            // Steps that follow a side, or reach one that the rest would have to follow.
            let (bad_x, bad_y) = (side(1, q) || side(0, p + 1), side(0, p) || side(1, q + 1));
            bad_y && !bad_x
                || bad_x == bad_y
                    && match by_x.abs().cmp(&by_y.abs()) {
                        Ordering::Equal => x_first.unwrap_or(true),
                        order => order.is_lt(),
                    }
        };
        x_first.get_or_insert(along_x);
        let d = usize::from(!along_x);
        let mut cell = [node(0, p), node(1, q)];
        if !forward[d] {
            cell[d] -= 1;
        }
        let middle = 2 * (p * m + q * n) + if along_x { m } else { n };
        visit(Link {
            axis: 1 - d,
            cell,
            segment: 0,
            share: middle as f64 / (2 * (m * m + n * n)) as f64,
            // Walking east the left is north, walking north it is west.
            sign: if forward[d] == along_x { -1.0 } else { 1.0 },
        });
        if along_x {
            p += 1;
        } else {
            q += 1;
        }
    }
}

#[cfg(test)]
#[path = "line_tests.rs"]
mod tests;

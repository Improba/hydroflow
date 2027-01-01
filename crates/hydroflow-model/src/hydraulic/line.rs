//! Grid faces that carry a surveyed line.
//!
//! Each point moves to the nearest grid node, then the walk goes from node to node along cell
//! sides, as near as it can to the segment. Successive sides share a node, so the chain is
//! watertight: water can only pass from one side of it to the other through its faces.
//! A line walked backwards gives the same faces.

use std::{
    collections::BTreeMap,
    f64::consts::{FRAC_PI_2, PI},
};

/// How far outside the grid a point may lie, in metres. It covers the rounding of projected
/// coordinates and nothing else.
const ROUNDING_M: f64 = 1e-6;
/// How near to half a turn, in radians, two segments retrace each other. Same purpose.
const RETRACED: f64 = 1e-6;

/// One face of the chain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Link {
    /// 0 for a face crossed by x, 1 for a face crossed by y.
    pub axis: usize,
    /// `(i, j)`, the cell after the face.
    pub cell: [usize; 2],
    /// Segment of the line that it follows.
    pub segment: usize,
    /// Weights of both ends of that segment at the middle of the face.
    pub weights: [f64; 2],
    /// 1 where the left of the line lies before the face, -1 where it lies after.
    pub sign: f64,
}

/// Faces that carry a line, in the order of its walk. The grid has `count` cells of width
/// `size` from the origin.
pub(super) fn trace(line: &[[f64; 2]], count: [usize; 2], size: f64) -> Result<Vec<Link>, String> {
    let mut nodes = Vec::with_capacity(line.len());
    for (k, point) in line.iter().enumerate() {
        let node = [0, 1].map(|d| snap(point[d], count[d], size));
        let [Some(i), Some(j)] = node else {
            return Err(format!("line[{k}] lies outside the grid"));
        };
        nodes.push([i, j]);
    }
    let back = |segment| {
        format!(
            "line turns back over itself in segment {segment}, or too sharply for these cells. Keep one pass"
        )
    };
    let segments: Vec<_> = line
        .windows(2)
        .map(|ends| [0, 1].map(|d| ends[1][d] - ends[0][d]))
        .collect();
    let mut previous = None;
    for (k, &segment) in segments.iter().enumerate() {
        if segment != [0.0; 2]
            && previous
                .replace(segment)
                .is_some_and(|before| turn(before, segment).abs() >= PI - RETRACED)
        {
            return Err(back(k));
        }
    }
    let mut path = Path::default();
    for (segment, ends) in nodes.windows(2).enumerate() {
        for (mut link, node) in walk(ends[0], ends[1], count) {
            link.segment = segment;
            let gap = [0, 1].map(|d| {
                let along =
                    link.weights[0] * line[segment][d] + link.weights[1] * line[segment + 1][d];
                let middle = link.cell[d] as f64 + if d == link.axis { 0.0 } else { 0.5 };
                along - middle * size
            });
            if let Some(first) = path.step(link, node, gap[0].hypot(gap[1]))
                && !goes_forward(&segments[first..=segment])
            {
                return Err(back(segment));
            }
        }
    }
    let mut chain = path.reduced();
    if chain.is_empty() {
        return Err("line is shorter than one cell side once moved to the grid nodes".into());
    }
    let ring = line.first() == line.last();
    let mut start = nodes[0];
    let same = |chain: &[(Link, _)]| {
        let [first, .., last] = chain else {
            return false;
        };
        (first.0.axis, first.0.cell) == (last.0.axis, last.0.cell)
    };
    if ring && same(&chain) {
        // The corner where a ring closes folds like the others.
        chain.pop();
        start = chain.remove(0).1;
        if same(&chain) {
            return Err(back(segments.len() - 1));
        }
    }
    let mut seen = BTreeMap::from([(start, 0)]);
    for (k, (link, node)) in chain.iter().enumerate() {
        let segment = link.segment;
        let place = link.cell[link.axis];
        if place == 0 || place == count[link.axis] {
            return Err(format!(
                "line follows a side of the domain in segment {segment}"
            ));
        }
        if let Some(first) = seen.insert(*node, segment)
            && !(ring && k + 1 == chain.len())
        {
            return Err(format!(
                "line meets itself at one cell corner in segments {first} and {segment}, once moved to the grid nodes. Only a ring may close, with the same first and last points"
            ));
        }
    }
    Ok(chain.into_iter().map(|(link, _)| link).collect())
}

/// Walk of a line along cell sides, without the sides that it takes back at once.
///
/// On the grid a corner can fold over one side, and a fine survey can hesitate between two
/// nodes. Dropping that side moves the corner by one cell. Coming back over more sides means
/// that the line itself comes back.
struct Path {
    places: Vec<Place>,
    at: usize,
    steps: usize,
}

/// A place reached by one way, whatever the sides taken back in between.
struct Place {
    parent: usize,
    children: Vec<usize>,
    /// Last side of the way, the node where it ends and how far from the line it lies. None
    /// at the start.
    last: Option<(Link, [usize; 2], f64)>,
    /// Number of steps when the walk was last here, and segment by which it left.
    visited: usize,
    left: usize,
}

impl Default for Path {
    fn default() -> Self {
        Self {
            places: vec![Place {
                parent: 0,
                children: Vec::new(),
                last: None,
                visited: 0,
                left: 0,
            }],
            at: 0,
            steps: 0,
        }
    }
}

impl Path {
    fn follows(&self, place: usize, link: &Link) -> bool {
        let last = self.places[place].last.as_ref();
        last.is_some_and(|(last, ..)| (last.axis, last.cell) == (link.axis, link.cell))
    }

    /// Take a side. If that returns to a place after coming back over more than one side,
    /// gives the segment by which the walk had left it.
    fn step(&mut self, link: Link, node: [usize; 2], gap: f64) -> Option<usize> {
        self.steps += 1;
        let from = &mut self.places[self.at];
        from.left = link.segment;
        from.visited = self.steps - 1;
        if self.follows(self.at, &link) {
            self.at = self.places[self.at].parent;
            let place = &self.places[self.at];
            return (self.steps - place.visited > 2).then_some(place.left);
        }
        let known = self.places[self.at].children.iter().copied();
        if let Some(next) = known.into_iter().find(|&next| self.follows(next, &link)) {
            self.at = next;
            let place = &mut self.places[next];
            // Of several passes keep the nearest, which does not depend on the sense.
            if place.last.as_ref().is_some_and(|last| gap < last.2) {
                place.last = Some((link, node, gap));
            }
            return (self.steps - place.visited > 2).then_some(place.left);
        }
        let next = self.places.len();
        self.places[self.at].children.push(next);
        self.places.push(Place {
            parent: self.at,
            children: Vec::new(),
            last: Some((link, node, gap)),
            visited: self.steps,
            left: link.segment,
        });
        self.at = next;
        None
    }

    /// Sides from the start to the present place, each with the node where it ends.
    fn reduced(mut self) -> Vec<(Link, [usize; 2])> {
        let mut chain = Vec::new();
        while let Some((link, node, _)) = self.places[self.at].last.take() {
            chain.push((link, node));
            self.at = self.places[self.at].parent;
        }
        chain.reverse();
        chain
    }
}

/// Angle from one direction to another, in radians.
fn turn([x, y]: [f64; 2], [u, v]: [f64; 2]) -> f64 {
    (x * v - y * u).atan2(x * u + y * v)
}

/// Whether the directions of all these segments hold within a right angle.
fn goes_forward(segments: &[[f64; 2]]) -> bool {
    let (mut low, mut high) = (0.0_f64, 0.0_f64);
    for &segment in segments.iter().filter(|&&segment| segment != [0.0; 2]) {
        let angle = turn(segments[0], segment);
        (low, high) = (low.min(angle), high.max(angle));
    }
    high - low < FRAC_PI_2
}

/// Nearest node, or none outside the grid. Halfway, the one nearer to the middle of the grid,
/// so that mirrored points have mirrored nodes.
fn snap(place: f64, count: usize, size: f64) -> Option<usize> {
    let end = count as f64 * size;
    if !(-ROUNDING_M..=end + ROUNDING_M).contains(&place) {
        return None;
    }
    let place = place.clamp(0.0, end) / size;
    let low = place.floor();
    let rest = place - low;
    let up = rest > 0.5 || (rest == 0.5 && place < 0.5 * count as f64);
    Some(low as usize + usize::from(up))
}

/// Go from one node to another by cell sides, each time to the node nearer to the straight
/// segment. Each face comes with the node where it ends. A segment that ends on a side of the
/// domain leaves it or meets it straight, or its last faces would lie on that side and serve
/// for nothing.
fn walk(from: [usize; 2], to: [usize; 2], count: [usize; 2]) -> Vec<(Link, [usize; 2])> {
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
    // Order of two nodes as far from the segment, one on each side: that on the side of the
    // middle of the grid comes first. If the segment points at the middle, the nearer to it
    // does. Neither a mirror nor the sense of the walk changes that. Only around the middle cell
    // of an odd grid are both as near, and the southern one is taken.
    let middle = [0, 1].map(|d| count[d] as i128);
    let apart = |[x, y]: [i128; 2]| {
        let [u, v] = [0, 1].map(|d| to[d] as i128 - from[d] as i128);
        (u * (y - 2 * from[1] as i128) - v * (x - 2 * from[0] as i128)).signum()
    };
    let aim = apart(middle);
    let order = |p: i128, q: i128| {
        let twice = [node(0, p), node(1, q)].map(|n| 2 * n as i128);
        let [x, y] = [0, 1].map(|d| (twice[d] - middle[d]).abs());
        (aim != 0 && apart(twice) != aim, x, y, twice[1])
    };
    let mut links = Vec::with_capacity((m + n) as usize);
    let (mut p, mut q) = (0, 0);
    while p < m || q < n {
        // Twice the area between the segment and the next node, for either step.
        let (by_x, by_y) = ((p + 1) * n - q * m, p * n - (q + 1) * m);
        let along_x = if p == m || q == n {
            q == n
        } else {
            // Steps that follow a side, or reach one that the rest would have to follow.
            let (bad_x, bad_y) = (side(1, q) || side(0, p + 1), side(0, p) || side(1, q + 1));
            bad_y && !bad_x
                || bad_x == bad_y && (by_x.abs(), order(p + 1, q)) < (by_y.abs(), order(p, q + 1))
        };
        let d = usize::from(!along_x);
        let mut cell = [node(0, p), node(1, q)];
        if !forward[d] {
            cell[d] -= 1;
        }
        // Twice the squared length, and its part up to the middle of the face.
        let whole = 2 * (m * m + n * n);
        let part = 2 * (p * m + q * n) + if along_x { m } else { n };
        if along_x {
            p += 1;
        } else {
            q += 1;
        }
        let link = Link {
            axis: 1 - d,
            cell,
            segment: 0,
            weights: [whole - part, part].map(|part| part as f64 / whole as f64),
            // Walking east the left is north, walking north it is west.
            sign: if forward[d] == along_x { -1.0 } else { 1.0 },
        };
        links.push((link, [node(0, p), node(1, q)]));
    }
    links
}

#[cfg(test)]
#[path = "line_tests.rs"]
mod tests;

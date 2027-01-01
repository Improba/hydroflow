//! Compartments cut by lines in the plane, computed without the grid links.
//!
//! Every line and the outline of the domain are split at each of their contacts. Two points lie
//! in the same compartment if no closed way along these pieces goes round only one of them. It is
//! enough to check one way for each piece that closes one. All of it is exact.

use std::collections::BTreeMap;

use super::{HALF, Point, centre, shift};

/// A point as a reduced fraction, `[x, y, divisor]`.
type Node = [i128; 3];

fn node(x: i128, y: i128, divisor: i128) -> Node {
    let mut common = [x.abs(), y.abs(), divisor.abs()].into_iter().fold(0, gcd);
    if divisor < 0 {
        common = -common;
    }
    [x / common, y / common, divisor / common]
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn cross(a: Point, b: Point) -> i128 {
    a[0] * b[1] - a[1] * b[0]
}

fn minus(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

/// Points of the first segment where it meets the second one.
fn cuts([a, b]: [Point; 2], [p, q]: [Point; 2]) -> Vec<Node> {
    let (u, v, w) = (minus(b, a), minus(q, p), minus(p, a));
    let size = cross(u, v);
    if size == 0 {
        if cross(u, w) != 0 {
            return Vec::new();
        }
        let length = u[0] * u[0] + u[1] * u[1];
        let on = |point: &Point| {
            let along = minus(*point, a);
            (0..=length).contains(&(along[0] * u[0] + along[1] * u[1]))
        };
        return [p, q]
            .into_iter()
            .filter(on)
            .map(|[x, y]| node(x, y, 1))
            .collect();
    }
    let (along, across) = (cross(w, v) * size.signum(), cross(w, u) * size.signum());
    let size = size.abs();
    if (0..=size).contains(&along) && (0..=size).contains(&across) {
        vec![node(
            a[0] * size + along * u[0],
            a[1] * size + along * u[1],
            size,
        )]
    } else {
        Vec::new()
    }
}

/// Centres, one bit each by row, that each closed way goes round an odd number of times.
pub(super) fn rounds(lines: &[Vec<Point>], count: [usize; 2]) -> Vec<u128> {
    assert!(count[0] * count[1] <= 128);
    // Points are even. Half of them leaves room for the products.
    let lines: Vec<Vec<Point>> = (lines.iter())
        .map(|line| line.iter().map(|p| p.map(|x| x / 2)).collect())
        .collect();
    let [x, y] = count.map(|n| n as i128 * HALF);
    let outline = vec![[0, 0], [x, 0], [x, y], [0, y], [0, 0]];
    let segments: Vec<[Point; 2]> = (lines.iter().chain([&outline]))
        .flat_map(|line| line.windows(2).map(|ends| [ends[0], ends[1]]))
        .filter(|ends| ends[0] != ends[1])
        .collect();
    let mut names = BTreeMap::new();
    let mut edges: Vec<Vec<(usize, u128)>> = Vec::new();
    for &[a, b] in &segments {
        let step = minus(b, a);
        let mut on: Vec<_> = (segments.iter())
            .flat_map(|&other| cuts([a, b], other))
            .chain([node(a[0], a[1], 1), node(b[0], b[1], 1)])
            .collect();
        let d = usize::from(step[0] == 0);
        let place = |n: &Node| n[d] * step[d].signum();
        on.sort_by(|m, n| (place(m) * n[2]).cmp(&(place(n) * m[2])));
        on.dedup();
        for ends in on.windows(2) {
            let bits = rays(ends, a, step, count);
            let [from, to] = [0, 1].map(|d| {
                let next = names.len();
                *names.entry(ends[d]).or_insert(next)
            });
            edges.resize(names.len(), Vec::new());
            edges[from].push((to, bits));
            edges[to].push((from, bits));
        }
    }
    // Centres passed from the root of a tree to each node, then one way for each other edge.
    let mut passed: Vec<Option<u128>> = vec![None; edges.len()];
    let mut ways = Vec::new();
    for root in 0..edges.len() {
        if passed[root].is_some() {
            continue;
        }
        passed[root] = Some(0);
        let mut next = vec![root];
        while let Some(from) = next.pop() {
            for &(to, bits) in &edges[from] {
                let here = passed[from].unwrap() ^ bits;
                match passed[to] {
                    None => {
                        passed[to] = Some(here);
                        next.push(to);
                    }
                    Some(there) => ways.push(there ^ here),
                }
            }
        }
    }
    ways.sort_unstable();
    ways.dedup();
    ways
}

/// Centres from which a ray to the east crosses a piece of the segment that starts at `from`.
fn rays(ends: &[Node], from: Point, step: Point, count: [usize; 2]) -> u128 {
    let mut bits = 0;
    for k in 0..count[0] * count[1] {
        let cell = [k % count[0], k / count[0]];
        let at = cell.map(|k| centre(k) / 2);
        let off = [0, 1].map(|d| shift(cell[d], count[d]));
        let above = |n: &Node| match n[1] - at[1] * n[2] {
            0 => off[1] < 0,
            gap => gap > 0,
        };
        let area = cross(step, minus(at, from));
        let left = [area, -step[1] * off[0], step[0] * off[1]]
            .into_iter()
            .find(|&term| term != 0)
            .unwrap();
        if above(&ends[0]) != above(&ends[1]) && (left > 0) == (step[1] > 0) {
            bits |= 1 << k;
        }
    }
    bits
}

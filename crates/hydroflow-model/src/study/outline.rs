//! Outlines of fine zones: checks, areas and the cells that they touch.

/// Share of a cell below which an outline does not touch it. It absorbs the rounding of
/// projected coordinates along cell sides.
const TOUCH: f64 = 1e-6;

type Point = [f64; 2];

/// Twice the signed area of a triangle.
fn turn(a: Point, b: Point, c: Point) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

pub(super) fn area(outline: &[Point]) -> f64 {
    let Some(&first) = outline.first() else {
        return 0.0;
    };
    let pairs = outline.windows(2);
    (pairs.map(|p| turn(first, p[0], p[1])).sum::<f64>() / 2.0).abs()
}

/// Whether `p`, aligned with `a` and `b`, lies between them.
fn between(a: Point, b: Point, p: Point) -> bool {
    (0..2).all(|d| (a[d].min(b[d])..=a[d].max(b[d])).contains(&p[d]))
}

fn meet([a, b]: [Point; 2], [c, d]: [Point; 2]) -> bool {
    let (c_side, d_side) = (turn(a, b, c), turn(a, b, d));
    let (a_side, b_side) = (turn(c, d, a), turn(c, d, b));
    (c_side * d_side < 0.0 && a_side * b_side < 0.0)
        || (c_side == 0.0 && between(a, b, c))
        || (d_side == 0.0 && between(a, b, d))
        || (a_side == 0.0 && between(c, d, a))
        || (b_side == 0.0 && between(c, d, b))
}

/// Whether two sides cross, touch or fold back, other than at the corner that they share.
pub(super) fn crosses_itself(outline: &[Point]) -> bool {
    let n = outline.len();
    let side = |k: usize| [outline[k % n], outline[(k + 1) % n]];
    (0..n).any(|i| {
        let [a, b] = side(i);
        let c = outline[(i + 2) % n];
        let ahead = (b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1]);
        let folds = a == b || (turn(a, b, c) == 0.0 && ahead < 0.0);
        folds || (i + 2..n).any(|j| (j + 1) % n != i && meet(side(i), side(j)))
    })
}

/// Part of an outline on one side of a line across `axis`. Its area is exact even when the part
/// has several pieces, since the sides that join them cancel.
fn clip(outline: &[Point], axis: usize, bound: f64, above: bool) -> Vec<Point> {
    let inside = |p: Point| {
        if above {
            p[axis] >= bound
        } else {
            p[axis] <= bound
        }
    };
    let mut kept = Vec::with_capacity(outline.len() + 2);
    for (k, &to) in outline.iter().enumerate() {
        let from = outline[(k + outline.len() - 1) % outline.len()];
        if inside(from) != inside(to) {
            let share = (bound - from[axis]) / (to[axis] - from[axis]);
            let mut at = [0, 1].map(|d| from[d] + share * (to[d] - from[d]));
            at[axis] = bound;
            kept.push(at);
        }
        if inside(to) {
            kept.push(to);
        }
    }
    kept
}

/// Cells of a grid that share area with an outline, south row first. Coordinates start at the
/// southwest corner.
pub(super) fn touched(outline: &[Point], count: [usize; 2], size: [f64; 2]) -> Vec<usize> {
    let range = |part: &[Point], d: usize| {
        let values = || part.iter().map(|p| p[d] / size[d]);
        let low = values().fold(f64::INFINITY, f64::min).max(0.0) as usize;
        let high = values().fold(0.0, f64::max).ceil() as usize;
        low.min(count[d])..high.min(count[d])
    };
    let strip = |part: &[Point], d: usize, k: usize| {
        let low = clip(part, d, k as f64 * size[d], true);
        clip(&low, d, (k + 1) as f64 * size[d], false)
    };
    let mut cells = Vec::new();
    for j in range(outline, 1) {
        let row = strip(outline, 1, j);
        for i in range(&row, 0) {
            if area(&strip(&row, 0, i)) > TOUCH * size[0] * size[1] {
                cells.push(j * count[0] + i);
            }
        }
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_outline_touches_the_cells_that_it_shares_area_with() {
        // An L whose inner corner leaves the cell (1, 1) out. Its sides follow cell sides.
        let corner = [
            [1.0, 1.0],
            [3.0, 1.0],
            [3.0, 2.0],
            [2.0, 2.0],
            [2.0, 3.0],
            [1.0, 3.0],
        ];
        assert_eq!(area(&corner), 3.0);
        assert!(!crosses_itself(&corner));
        assert_eq!(touched(&corner, [4, 4], [1.0; 2]), [5, 6, 9]);
        // A thin triangle reaches three cells without holding a centre.
        let thin = [[0.1, 0.1], [2.9, 0.1], [2.9, 0.2]];
        assert_eq!(touched(&thin, [4, 4], [1.0; 2]), [0, 1, 2]);
        // A U gives two pieces in its upper row.
        let u = [
            [0.0, 0.0],
            [3.0, 0.0],
            [3.0, 2.0],
            [2.0, 2.0],
            [2.0, 1.0],
            [1.0, 1.0],
            [1.0, 2.0],
            [0.0, 2.0],
        ];
        assert_eq!(touched(&u, [3, 2], [1.0; 2]), [0, 1, 2, 3, 5]);
    }

    #[test]
    fn outlines_that_cross_touch_or_fold_are_found() {
        let bow = [[0.0, 0.0], [2.0, 2.0], [2.0, 0.0], [0.0, 2.0]];
        let pinched = [[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [2.0, 0.0], [0.0, 2.0]];
        let folded = [[0.0, 0.0], [2.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
        let closed = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 0.0]];
        for outline in [&bow[..], &pinched, &folded, &closed] {
            assert!(crosses_itself(outline), "{outline:?}");
        }
    }
}

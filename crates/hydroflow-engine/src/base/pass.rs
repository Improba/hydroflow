//! One explicit pass, row by row: water first, then speeds. All comes from the start of the pass,
//! except the mass that each face moves at its end.
//!
//! Sums group mirrored terms, so a mirrored or transposed problem gives the same bits.

use rayon::prelude::*;

use super::frame::{
    DUALS, Duals, EMPTY, FLUX, Frame, G, MASS, MOMENTUM, SLOPE, SPEEDS, Span, State, common, union,
};

/// Most rows given to one parallel task: the wet rows may be few and side by side.
const ROWS: usize = 4;
/// Depths below this are written as zero once the speeds are known, m. This water is far below the
/// rounding of any result, but numbers under 1e-300 slow the processor.
const NOTHING: f64 = 1e-100;

/// Depth as it is stored.
#[inline(always)]
pub(crate) fn kept(h: f64) -> f64 {
    if h.abs() < NOTHING { 0.0 } else { h }
}

/// Share of an earlier state, whose duals are `duals`, in the average that ends a pass.
#[derive(Clone, Copy)]
pub(super) struct Mean<'a> {
    pub share: f64,
    pub state: &'a State,
    pub duals: &'a Duals,
}

impl Mean<'_> {
    #[inline(always)]
    pub fn of(&self, earlier: f64, new: f64) -> f64 {
        self.share * earlier + (1.0 - self.share) * new
    }
}

/// Value of the side the flow comes from.
#[inline(always)]
fn upwind(flow: f64, before: f64, after: f64) -> f64 {
    if flow > 0.0 { before } else { after }
}

/// Positive part. Unlike `f64::max`, these comparisons compile to one instruction each.
#[inline(always)]
pub(crate) fn pos(x: f64) -> f64 {
    if x > 0.0 { x } else { 0.0 }
}

#[inline(always)]
pub(crate) fn larger(a: f64, b: f64) -> f64 {
    if a > b { a } else { b }
}

#[inline(always)]
pub(crate) fn smaller(a: f64, b: f64) -> f64 {
    if a < b { a } else { b }
}

/// Smallest of two differences of the same sign, zero otherwise. No product: it could underflow.
#[inline(always)]
pub(crate) fn minmod(a: f64, b: f64) -> f64 {
    pos(smaller(a, b)) - pos(-larger(a, b))
}

/// Momentum `r` after the pressure `p`, weighed by `brake` against the flow or `push` along it.
#[inline(always)]
pub(crate) fn pushed(r: f64, p: f64, brake: f64, push: f64) -> f64 {
    let braked = r - brake * p;
    let pushed = r - push * p;
    // Signs relative to the pressure. Products of thin films would underflow.
    let signed = |force: f64| if p < 0.0 { -force } else { force };
    let stuck = if signed(pushed) <= 0.0 { pushed } else { 0.0 };
    if signed(braked) >= 0.0 { braked } else { stuck }
}

/// Part of one buffer row, `n` fields per row, shifted by whole rows and columns.
struct Window<'a> {
    data: &'a [f64],
    n: usize,
    w: usize,
    row: usize,
    first: usize,
    len: usize,
}

impl<'a> Window<'a> {
    #[inline(always)]
    fn new(
        data: &'a [f64],
        n: usize,
        w: usize,
        row: usize,
        columns: &std::ops::Range<usize>,
    ) -> Self {
        Self {
            data,
            n,
            w,
            row,
            first: columns.start,
            len: columns.len(),
        }
    }

    /// Field `f`, `shift` cells further along each direction.
    #[inline(always)]
    fn at(&self, f: usize, shift: [isize; 2]) -> &'a [f64] {
        let row = self.row.wrapping_add_signed(shift[1]);
        let start = ((row * self.n + f) * self.w + self.first).wrapping_add_signed(shift[0]);
        &self.data[start..start + self.len]
    }
}

/// Unit steps along direction `d` and across it.
fn steps(d: usize) -> ([isize; 2], [isize; 2]) {
    if d == 0 {
        ([1, 0], [0, 1])
    } else {
        ([0, 1], [1, 0])
    }
}

fn back(s: [isize; 2]) -> [isize; 2] {
    [-s[0], -s[1]]
}

fn clear(row: &mut [f64], w: usize, stale: Span) {
    if stale != EMPTY {
        for field in row.chunks_exact_mut(w) {
            field[stale.0..stale.1].fill(0.0);
        }
    }
}

/// Face depths, momenta, upwind discharges and speed slopes of a state.
pub(super) fn duals(frame: &Frame, x: &State, q: &mut Duals) {
    let w = frame.w;
    q.data
        .par_chunks_exact_mut(DUALS * w)
        .zip(&mut q.reach)
        .with_max_len(ROWS)
        .enumerate()
        .for_each(|(j, (row, reach))| {
            clear(row, w, *reach);
            *reach = x.reach[j];
            let (mass, rest) = row.split_at_mut(2 * w);
            let (momentum, rest) = rest.split_at_mut(2 * w);
            let (flux, slopes) = rest.split_at_mut(2 * w);
            for d in 0..2 {
                let columns = common(x.reach[j], frame.faces(d, j));
                if columns.is_empty() {
                    continue;
                }
                let h = Window::new(&x.h, 1, w, j, &columns);
                let (s, t) = steps(d);
                let (left, right) = (h.at(0, [0, 0]), h.at(0, s));
                let (before, after) = (h.at(0, back(s)), h.at(0, [2 * s[0], 2 * s[1]]));
                let left_half = &frame.cell_halves(d, j)[columns.clone()];
                let right_half =
                    &frame.cell_halves(d, j + d)[columns.start + 1 - d..][..columns.len()];
                let speeds = Window::new(&x.u, SPEEDS, w, j, &columns);
                let u = speeds.at(d, [0, 0]);
                let own = d * w + columns.start..d * w + columns.end;
                let mass = &mut mass[own.clone()];
                let momentum = &mut momentum[own.clone()];
                let flux = &mut flux[own];
                for k in 0..columns.len() {
                    mass[k] = 0.5 * (left[k] + right[k]);
                    momentum[k] = mass[k] * u[k];
                    let rise = right[k] - left[k];
                    let low = left[k] + left_half[k] * minmod(left[k] - before[k], rise);
                    let high = right[k] - right_half[k] * minmod(rise, after[k] - right[k]);
                    flux[k] = upwind(u[k], low, high) * u[k];
                }
                for (axis, step) in [(d, s), (1 - d, t)] {
                    let half = if axis == d {
                        frame.face_halves(axis, j)
                    } else {
                        frame.cell_halves(axis, j)
                    };
                    let half = &half[columns.clone()];
                    let (before, after) = (speeds.at(d, back(step)), speeds.at(d, step));
                    let first = (2 * axis + d) * w + columns.start;
                    let slope = &mut slopes[first..][..columns.len()];
                    for k in 0..columns.len() {
                        slope[k] = half[k] * minmod(u[k] - before[k], after[k] - u[k]);
                    }
                }
            }
        });
    frame.set_discharges(x, q);
}

/// Largest `1 / lambda` asked by conditions (C1), (C2) and (C3).
pub(super) fn rate(frame: &Frame, x: &State, q: &Duals) -> f64 {
    // The fastest wave of the grid turns at 2 sqrt(d g h) / dx, and three passes follow it
    // up to sqrt(3) / dt.
    let directions = if frame.nx == 1 || frame.ny == 1 {
        1.0
    } else {
        2.0
    };
    let wave = 2.0 * (directions / 3.0_f64).sqrt();
    (0..frame.rows)
        .into_par_iter()
        .with_max_len(ROWS)
        .map(|j| larger(cell_rate(frame, x, q, wave, j), face_rate(frame, x, q, j)))
        .reduce(|| 0.0, larger)
        .max(frame.side_rate(x, wave))
        .max(frame.openings.rate(frame, x, wave))
}

fn cell_rate(frame: &Frame, x: &State, q: &Duals, wave: f64, j: usize) -> f64 {
    let columns = common(x.reach[j], frame.cells(j));
    if columns.is_empty() {
        return 0.0;
    }
    let h = Window::new(&x.h, 1, frame.w, j, &columns).at(0, [0, 0]);
    let u = Window::new(&x.u, SPEEDS, frame.w, j, &columns);
    let (east, west) = (u.at(0, [0, 0]), u.at(0, [-1, 0]));
    let (north, south) = (u.at(1, [0, 0]), u.at(1, [0, -1]));
    let q = Window::new(&q.data, DUALS, frame.w, j, &columns);
    let (to_east, from_west) = (q.at(FLUX, [0, 0]), q.at(FLUX, [-1, 0]));
    let (to_north, from_south) = (q.at(FLUX + 1, [0, 0]), q.at(FLUX + 1, [0, -1]));
    let mut rate = 0.0;
    for k in 0..columns.len() {
        let out = (pos(to_east[k]) + pos(-from_west[k])) + (pos(to_north[k]) + pos(-from_south[k]));
        let speed = larger(east[k].abs(), west[k].abs()) + larger(north[k].abs(), south[k].abs());
        let speed = speed + wave * (G * h[k]).sqrt();
        rate = larger(
            rate,
            if h[k] > 0.0 {
                larger(out / h[k], speed)
            } else {
                0.0
            },
        );
    }
    rate
}

fn face_rate(frame: &Frame, x: &State, q: &Duals, j: usize) -> f64 {
    let mut rate = 0.0;
    for d in 0..2 {
        let columns = common(x.reach[j], frame.moving(d, j));
        if columns.is_empty() {
            continue;
        }
        let q = Window::new(&q.data, DUALS, frame.w, j, &columns);
        let mass = q.at(MASS + d, [0, 0]);
        let flows = Flows::new(&q, d);
        for (k, mass) in mass.iter().enumerate() {
            let [before, after, below, above] = flows.around(k);
            let out = (pos(after) + pos(-before)) + (pos(above) + pos(-below));
            // An extended speed can weigh 3/2 on its own face.
            rate = larger(rate, if *mass > 0.0 { 1.5 * out / mass } else { 0.0 });
        }
    }
    rate
}

/// Discharges through the four edges of the dual cells of a row of faces.
struct Flows<'a> {
    along: [&'a [f64]; 3],
    below: [&'a [f64]; 2],
    above: [&'a [f64]; 2],
}

impl<'a> Flows<'a> {
    #[inline(always)]
    fn new(q: &Window<'a>, d: usize) -> Self {
        let (s, t) = steps(d);
        let (own, other) = (FLUX + d, FLUX + 1 - d);
        Self {
            along: [q.at(own, back(s)), q.at(own, [0, 0]), q.at(own, s)],
            below: [
                q.at(other, back(t)),
                q.at(other, [s[0] - t[0], s[1] - t[1]]),
            ],
            above: [q.at(other, [0, 0]), q.at(other, s)],
        }
    }

    #[inline(always)]
    fn around(&self, k: usize) -> [f64; 4] {
        [
            0.5 * (self.along[0][k] + self.along[1][k]),
            0.5 * (self.along[1][k] + self.along[2][k]),
            0.5 * (self.below[0][k] + self.below[1][k]),
            0.5 * (self.above[0][k] + self.above[1][k]),
        ]
    }
}

/// One pass of length `dt` from `x`, whose duals are `q`, averaged with an earlier state into `y`.
/// Returns whether every value is finite.
pub(super) fn pass(
    frame: &mut Frame,
    x: &State,
    q: &Duals,
    dt: f64,
    mean: Mean<'_>,
    y: &mut State,
) -> bool {
    let lam = dt / frame.dx;
    let finite = water(frame, x, q, lam, mean, y) & frame.openings.close(x, q, lam, mean, y);
    frame.spread(y);
    frame.set_outside(y);
    frame.set_outlets(x);
    let (frame, w) = (&*frame, frame.w);
    let (ended, reach) = (&y.ended, &y.reach);
    y.u.par_chunks_exact_mut(SPEEDS * w)
        .with_max_len(ROWS)
        .enumerate()
        .map(|(j, row)| {
            let mut finite = true;
            for (d, row) in row.chunks_exact_mut(w).enumerate() {
                let columns = common(reach[j], frame.moving(d, j));
                if !columns.is_empty() {
                    let faces = Faces {
                        frame,
                        d,
                        j,
                        columns: columns.clone(),
                        jets: [1.0; 2],
                    };
                    let row = &mut row[columns];
                    faces.drag(x, q, ended, dt, row);
                    faces.speeds::<false>(x, q, ended, lam, mean, row);
                    faces.mend(x, q, ended, dt, mean, row);
                    finite &= row.iter().all(|u| u.is_finite());
                }
            }
            finite
        })
        .reduce(|| finite, |a, b| a & b)
}

/// New depths, and clean speeds for the second half of the pass.
fn water(frame: &Frame, x: &State, q: &Duals, lam: f64, mean: Mean<'_>, y: &mut State) -> bool {
    let w = frame.w;
    std::mem::swap(&mut y.stale, &mut y.reach);
    y.h.par_chunks_exact_mut(w)
        .zip(y.ended.par_chunks_exact_mut(w))
        .zip(y.u.par_chunks_exact_mut(SPEEDS * w))
        .zip(&mut y.span)
        .zip(&y.stale)
        .with_max_len(ROWS)
        .enumerate()
        .map(|(j, ((((h, ended), u), span), stale))| {
            clear(h, w, *stale);
            clear(ended, w, *stale);
            clear(u, w, *stale);
            *span = EMPTY;
            let columns = common(union(x.reach[j], mean.state.reach[j]), frame.cells(j));
            if columns.is_empty() {
                return true;
            }
            let q = Window::new(&q.data, DUALS, w, j, &columns);
            let (east, west) = (q.at(FLUX, [0, 0]), q.at(FLUX, [-1, 0]));
            let (north, south) = (q.at(FLUX + 1, [0, 0]), q.at(FLUX + 1, [0, -1]));
            let old = Window::new(&x.h, 1, w, j, &columns).at(0, [0, 0]);
            let earlier = Window::new(&mean.state.h, 1, w, j, &columns).at(0, [0, 0]);
            let first = columns.start;
            let (h, ended) = (&mut h[columns.clone()], &mut ended[columns.clone()]);
            for k in 0..columns.len() {
                ended[k] = old[k] - lam * ((east[k] - west[k]) + (north[k] - south[k]));
                h[k] = kept(mean.of(earlier[k], kept(ended[k])));
            }
            let wet = |k: &usize| h[*k] != 0.0 || ended[*k] != 0.0;
            if let Some(low) = (0..h.len()).find(wet) {
                let high = (0..h.len()).rfind(wet).unwrap_or(low);
                *span = (first + low, first + high + 1);
            }
            h.iter().all(|h| h.is_finite())
        })
        .reduce(|| true, |a, b| a & b)
}

/// Part of a row of faces of direction `d`.
pub(super) struct Faces<'a> {
    pub frame: &'a Frame,
    pub d: usize,
    pub j: usize,
    pub columns: std::ops::Range<usize>,
    /// Shares of the speeds carried along from the faces before and after, when `JETS`.
    pub jets: [f64; 2],
}

impl Faces<'_> {
    #[inline(always)]
    fn window<'b>(&self, data: &'b [f64], n: usize) -> Window<'b> {
        Window::new(data, n, self.frame.w, self.j, &self.columns)
    }

    /// Friction term added to the mass of each face at the end of the pass.
    pub fn drag(&self, x: &State, q: &Duals, ended: &[f64], dt: f64, out: &mut [f64]) {
        let (frame, d) = (self.frame, self.d);
        if frame.rough.is_empty() {
            return;
        }
        let (s, t) = steps(d);
        let (q, h) = (self.window(&q.data, DUALS), self.window(ended, 1));
        let (left, right) = (h.at(0, [0, 0]), h.at(0, s));
        let own = self.window(&x.u, SPEEDS).at(d, [0, 0]);
        let rough = self.window(&frame.rough, SPEEDS).at(d, [0, 0]);
        let corners = [[0, 0], back(t), s, [s[0] - t[0], s[1] - t[1]]];
        let mass = corners.map(|c| q.at(MASS + 1 - d, c));
        let momentum = corners.map(|c| q.at(MOMENTUM + 1 - d, c));
        for (k, out) in out.iter_mut().enumerate() {
            let depth = 0.5 * (left[k] + right[k]);
            if depth > 0.0 && rough[k] > 0.0 {
                let sum = |f: &[&[f64]; 4]| (f[0][k] + f[1][k]) + (f[2][k] + f[3][k]);
                let weight = sum(&mass);
                let across = if weight > 0.0 {
                    sum(&momentum) / weight
                } else {
                    0.0
                };
                let speed = (own[k] * own[k] + across * across).sqrt();
                *out = dt * rough[k] * speed / libm::cbrt(depth);
            }
        }
    }

    /// Speeds after the pass and its average. `out` holds the friction term until they replace it.
    pub fn speeds<const JETS: bool>(
        &self,
        x: &State,
        q: &Duals,
        ended: &[f64],
        lam: f64,
        mean: Mean<'_>,
        out: &mut [f64],
    ) {
        // The same length for every slice lets the compiler drop the bounds checks.
        let out = &mut out[..self.columns.len()];
        let d = self.d;
        let (s, t) = steps(d);
        let sides = |data| {
            let window = self.window(data, 1);
            (window.at(0, [0, 0]), window.at(0, s))
        };
        let (left, right) = sides(&x.h);
        let (left_bed, right_bed) = sides(&self.frame.bed);
        let (left_end, right_end) = sides(ended);
        let (left_earlier, right_earlier) = sides(&mean.state.h);
        let earlier = self
            .window(&mean.duals.data, DUALS)
            .at(MOMENTUM + d, [0, 0]);
        let (q, u) = (self.window(&q.data, DUALS), self.window(&x.u, SPEEDS));
        let own = u.at(d, [0, 0]);
        let (before, after) = (u.at(d, back(s)), u.at(d, s));
        let (below, above) = (u.at(d, back(t)), u.at(d, t));
        let (along, across) = (SLOPE + 2 * d + d, SLOPE + 2 * (1 - d) + d);
        let (before_half, after_half) = (q.at(along, back(s)), q.at(along, s));
        let (below_half, above_half) = (q.at(across, back(t)), q.at(across, t));
        let (own_along, own_across) = (q.at(along, [0, 0]), q.at(across, [0, 0]));
        let mass = q.at(MASS + d, [0, 0]);
        let momentum = q.at(MOMENTUM + d, [0, 0]);
        let flows = Flows::new(&q, d);
        for k in 0..self.columns.len() {
            let [f_before, f_after, f_below, f_above] = flows.around(k);
            // Speeds extended towards the edge that the water crosses.
            let (ahead, behind) = (own[k] + own_along[k], own[k] - own_along[k]);
            let mut to_after = f_after * upwind(f_after, ahead, after[k] - after_half[k]);
            let mut from_before = f_before * upwind(f_before, before[k] + before_half[k], behind);
            if JETS {
                from_before *= self.jets[0];
                to_after *= self.jets[1];
            }
            let along = to_after - from_before;
            let (ahead, behind) = (own[k] + own_across[k], own[k] - own_across[k]);
            let across = f_above * upwind(f_above, ahead, above[k] - above_half[k])
                - f_below * upwind(f_below, below[k] + below_half[k], behind);
            let r = momentum[k] - lam * (along + across);
            let (a, b) = (left[k], right[k]);
            let p = lam * G * ((b + right_bed[k]) - (a + left_bed[k]));
            let (high, low) = if p > 0.0 { (b, a) } else { (a, b) };
            let force = pushed(r, p, larger(mass[k], low), smaller(mass[k], high));
            let end = 0.5 * (left_end[k] + right_end[k]);
            let speed = if end > 0.0 {
                force / (end + out[k])
            } else {
                0.0
            };
            // The average starts from the depths kept by the pass, and drops its own afterwards.
            let (a, b) = (kept(left_end[k]), kept(right_end[k]));
            let momentum = mean.of(earlier[k], 0.5 * (a + b) * speed);
            let (a, b) = (mean.of(left_earlier[k], a), mean.of(right_earlier[k], b));
            out[k] = if 0.5 * (kept(a) + kept(b)) > 0.0 {
                momentum / (0.5 * (a + b))
            } else {
                0.0
            };
        }
    }
}

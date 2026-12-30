//! Direct factorisation on faces for M + alpha B^T B, including alpha = 0.
//! See docs/science/wave-junction.md for the common K, G, B convention.

use crate::H;
use std::array;

pub type Vector<const N: usize> = [f64; N];
pub type Matrix<const N: usize> = [Vector<N>; N];

pub fn dot<const N: usize>(a: Vector<N>, b: Vector<N>) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn apply<const N: usize>(a: Matrix<N>, x: Vector<N>) -> Vector<N> {
    a.map(|row| dot(row, x))
}

fn product<const N: usize>(a: Matrix<N>, b: Matrix<N>) -> Matrix<N> {
    a.map(|row| array::from_fn(|j| dot(row, b.map(|r| r[j]))))
}

// Only used in setup, on positive definite 2x2 or 3x3 Schur pivots.
fn inverse<const N: usize>(mut a: Matrix<N>) -> Matrix<N> {
    let mut inv = [[0.0; N]; N];
    for i in 0..N {
        inv[i][i] = 1.0;
        let pivot = a[i][i];
        assert!(pivot.is_finite() && pivot > 0.0);
        for j in 0..N {
            a[i][j] /= pivot;
            inv[i][j] /= pivot;
        }
        for r in 0..N {
            if r != i {
                let scale = a[r][i];
                for j in 0..N {
                    a[r][j] -= scale * a[i][j];
                    inv[r][j] -= scale * inv[i][j];
                }
            }
        }
    }
    inv
}

struct Row<const N: usize> {
    gain: Vector<N>,
    propagate: Matrix<N>,
}

struct Line<const N: usize>(Vec<Row<N>>);

impl<const N: usize> Line<N> {
    // Diagonal K + 2C, neighbours -C. A ghost equal to parity times
    // the adjacent unknown subtracts parity*C from that end diagonal.
    fn new(len: usize, k: Vector<N>, c: Matrix<N>, parity: f64) -> Self {
        let mut rows = Vec::with_capacity(len);
        let mut r = c.map(|row| row.map(|v| (1.0 - parity) * v));
        for i in 0..len {
            for j in 0..N {
                r[j][j] += k[j];
            }
            let right = if i + 1 == len { 1.0 - parity } else { 1.0 };
            let s = array::from_fn(|u| array::from_fn(|v| r[u][v] + right * c[u][v]));
            let inv = inverse(s);
            let propagate = product(inv, c);
            rows.push(Row {
                gain: inv.map(|row| row[0]),
                propagate,
            });
            // Carry C - C S^-1 C as R S^-1 C to avoid cancellation, S = R + C.
            r = product(r, propagate);
        }
        Self(rows)
    }

    // Only the first basis function couples to surface forcing. The
    // forward sweep overwrites this scalar RHS with full profile vectors.
    fn solve(&self, x: &mut [Vector<N>]) {
        debug_assert_eq!(self.0.len(), x.len());
        let mut prev = [0.0; N];
        for (row, value) in self.0.iter().zip(x.iter_mut()) {
            let from_left = apply(row.propagate, prev);
            prev = array::from_fn(|j| from_left[j] + value[0] * row.gain[j]);
            *value = prev;
        }
        let mut next = [0.0; N];
        for (row, value) in self.0.iter().zip(x).rev() {
            let from_right = apply(row.propagate, next);
            next = array::from_fn(|j| from_right[j] + value[j]);
            *value = next;
        }
    }
}

pub struct Factor<const N: usize> {
    line: Line<N>,
    odd: Option<Line<N>>,
    pub solves: usize,
}

impl<const N: usize> Factor<N> {
    pub fn new(cells: usize, periodic: bool, k: Vector<N>, g: Matrix<N>, alpha: f64) -> Self {
        let mut c = g;
        c[0][0] += alpha;
        c = c.map(|row| row.map(|x| x / (H * H)));
        let (line, odd) = if periodic {
            assert_eq!(cells % 2, 0);
            let half = cells / 2;
            (
                Line::new(half, k, c, 1.0),
                Some(Line::new(half, k, c, -1.0)),
            )
        } else {
            (Line::new(cells - 1, k, c, 0.0), None)
        };
        Self {
            line,
            odd,
            solves: 0,
        }
    }

    // Solve against B^T eta. Include both boundary faces in the result.
    pub fn solve(&mut self, eta: &[f64], x: &mut [Vector<N>]) {
        let n = eta.len();
        debug_assert_eq!(x.len(), n + 1);
        for i in 1..n {
            x[i][0] = (eta[i - 1] - eta[i]) / H;
        }
        if let Some(odd) = &self.odd {
            // Reflection i <-> n-1-i commutes with the cyclic operator.
            // Solve sums and differences on the half grid, then unfold.
            x[0][0] = (eta[n - 1] - eta[0]) / H;
            let (left, right) = x[..n].split_at_mut(n / 2);
            for (a, b) in left.iter_mut().zip(right.iter_mut().rev()) {
                (a[0], b[0]) = (a[0] + b[0], a[0] - b[0]);
            }
            self.line.solve(left);
            odd.solve(right);
            for (a, b) in left.iter_mut().zip(right.iter_mut().rev()) {
                for j in 0..N {
                    (a[j], b[j]) = (0.5 * (a[j] + b[j]), 0.5 * (a[j] - b[j]));
                }
            }
            x[n] = x[0];
        } else {
            x[0] = [0.0; N];
            x[n] = [0.0; N];
            self.line.solve(&mut x[1..n]);
        }
        self.solves += 1;
    }
}

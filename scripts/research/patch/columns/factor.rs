//! Native block LDL^T with the periodic seam eliminated last.

use crate::Profile;

pub(super) type Block = [Profile; 4];
const ZERO: Block = [[0.; 4]; 4];

// Each pivot is SPD, size at most four. Cholesky A = LL^T,
// then store the inverse via L^-T L^-1 for repeated right hand sides.
fn inverse(mut a: Block, p: usize) -> Block {
    let mut linv = ZERO;
    for i in 0..p {
        for j in 0..=i {
            for k in 0..j {
                a[i][j] -= a[i][k] * a[j][k];
            }
            if i == j {
                assert!(a[i][i] > 0.);
                a[i][i] = a[i][i].sqrt();
            } else {
                a[i][j] /= a[j][j];
            }
        }
        linv[i][i] = 1.;
        for j in 0..=i {
            for k in j..i {
                linv[i][j] -= a[i][k] * linv[k][j];
            }
            linv[i][j] /= a[i][i];
        }
    }
    let mut out = ZERO;
    for i in 0..p {
        for j in 0..p {
            for k in i.max(j)..p {
                out[i][j] += linv[k][i] * linv[k][j];
            }
        }
    }
    out
}

fn pack(target: &mut Vec<f64>, a: Block, p: usize, q: usize) {
    for row in &a[..p] {
        target.extend_from_slice(&row[..q]);
    }
}

// y += A x or y += A^T x. Specialize the two common blocks to expose
// the small fixed row widths in the two triangular sweeps.
#[inline]
fn square<const P: usize, const TRANSPOSE: bool>(a: &[f64], x: &[f64], y: &mut [f64]) {
    let a = a.as_chunks::<P>().0.first_chunk::<P>().unwrap();
    let x = x.first_chunk::<P>().unwrap();
    let y = y.first_chunk_mut::<P>().unwrap();
    for i in 0..P {
        for j in 0..P {
            y[i] += if TRANSPOSE { a[j][i] } else { a[i][j] } * x[j];
        }
    }
}

#[inline]
fn apply<const TRANSPOSE: bool>(a: &[f64], x: &[f64], y: &mut [f64]) {
    match (x.len(), y.len()) {
        (2, 2) => square::<2, TRANSPOSE>(a, x, y),
        (4, 4) => square::<4, TRANSPOSE>(a, x, y),
        (m, n) => {
            for i in 0..n {
                for j in 0..m {
                    let k = if TRANSPOSE { j * n + i } else { i * m + j };
                    y[i] += a[k] * x[j];
                }
            }
        }
    }
}

struct Chain {
    sizes: Box<[usize]>,
    pivots: Vec<f64>,
    gains: Vec<f64>,
}

impl Chain {
    fn new(
        sizes: &[usize],
        diagonal: &impl Fn(usize) -> Block,
        coupling: &impl Fn(usize, usize) -> Block,
    ) -> Self {
        let mut pivots = Vec::with_capacity(sizes.iter().map(|p| p * p).sum());
        let mut gains = Vec::with_capacity(sizes.windows(2).map(|w| w[0] * w[1]).sum());
        let mut previous = ZERO;
        for (i, &p) in sizes.iter().enumerate() {
            let face = i + 1;
            let mut d = diagonal(face);
            if i > 0 {
                // Off-diagonal block is -C. G = C D_prev^-1, D = A_ii - G C^T.
                let c = coupling(face, face - 1);
                let q = sizes[i - 1];
                let mut g = ZERO;
                for r in 0..p {
                    for s in 0..q {
                        for k in 0..q {
                            g[r][s] += c[r][k] * previous[k][s];
                        }
                        for t in 0..p {
                            d[r][t] -= g[r][s] * c[t][s];
                        }
                    }
                }
                pack(&mut gains, g, p, q);
            }
            previous = inverse(d, p);
            pack(&mut pivots, previous, p, p);
        }
        Self {
            sizes: sizes.into(),
            pivots,
            gains,
        }
    }

    fn solve(&self, x: &mut [f64]) {
        let mut end = self.sizes[0];
        let mut g = 0;
        for pair in self.sizes.windows(2) {
            let (q, p) = (pair[0], pair[1]);
            let (left, right) = x.split_at_mut(end);
            apply::<false>(&self.gains[g..], &left[end - q..], &mut right[..p]);
            end += p;
            g += p * q;
        }
        let mut d = self.pivots.len();
        let mut next = 0;
        for &p in self.sizes.iter().rev() {
            let mut answer = [0.; 4];
            d -= p * p;
            apply::<false>(&self.pivots[d..], &x[end - p..end], &mut answer[..p]);
            if next != 0 {
                g -= p * next;
                apply::<true>(&self.gains[g..], &x[end..end + next], &mut answer[..p]);
            }
            x[end - p..end].copy_from_slice(&answer[..p]);
            next = p;
            end -= p;
        }
    }
}

// In seam-first order the blocks are [A00, -K^T; -K, chain].
// K has nonzero blocks only at the two ends of the open chain.
struct Border {
    first: Block,
    last: Block,
    width: usize,
    responses: Vec<f64>,
    schur_inverse: Block,
}

impl Border {
    fn transpose(&self, x: &[f64], chain: &Chain) -> Profile {
        let first = chain.sizes[0];
        let last = *chain.sizes.last().unwrap();
        let mut y = [0.; 4];
        for i in 0..self.width {
            for j in 0..first {
                y[i] += self.first[j][i] * x[j];
            }
            for j in 0..last {
                y[i] += self.last[j][i] * x[x.len() - last + j];
            }
        }
        y
    }

    fn new(chain: &Chain, width: usize, mut s: Block, first: Block, last: Block) -> Self {
        let len = chain.sizes.iter().sum::<usize>();
        let mut border = Self {
            first,
            last,
            width,
            responses: Vec::new(),
            schur_inverse: ZERO,
        };
        let mut responses = vec![0.; width * len];
        for (i, x) in responses.chunks_exact_mut(len).enumerate() {
            for j in 0..chain.sizes[0] {
                x[j] += first[j][i];
            }
            let q = *chain.sizes.last().unwrap();
            for j in 0..q {
                x[len - q + j] += last[j][i];
            }
            chain.solve(x);
            let col = border.transpose(x, chain);
            for j in 0..width {
                s[j][i] -= col[j];
            }
        }
        border.responses = responses;
        border.schur_inverse = inverse(s, width);
        border
    }

    fn correct(&self, seam: &mut [f64], x: &mut [f64], chain: &Chain) {
        let mut rhs = self.transpose(x, chain);
        for i in 0..self.width {
            rhs[i] += seam[i];
        }
        for (i, column) in self.responses.chunks_exact(x.len()).enumerate() {
            seam[i] = 0.;
            for j in 0..self.width {
                seam[i] += self.schur_inverse[i][j] * rhs[j];
            }
            for (v, &h) in x.iter_mut().zip(column) {
                *v += h * seam[i];
            }
        }
    }
}

pub(super) struct Factor {
    chain: Chain,
    border: Option<Border>,
}

impl Factor {
    pub fn new(
        sizes: &[usize],
        diagonal: impl Fn(usize) -> Block,
        coupling: impl Fn(usize, usize) -> Block,
    ) -> Self {
        let chain = Chain::new(&sizes[1..], &diagonal, &coupling);
        let border = (sizes[0] > 0).then(|| {
            Border::new(
                &chain,
                sizes[0],
                diagonal(0),
                coupling(1, 0),
                coupling(sizes.len() - 1, 0),
            )
        });
        Self { chain, border }
    }

    pub fn solve(&self, rhs: &mut [f64]) {
        if let Some(border) = &self.border {
            let (seam, x) = rhs.split_at_mut(border.width);
            self.chain.solve(x);
            border.correct(seam, x, &self.chain);
        } else {
            self.chain.solve(rhs);
        }
    }

    pub fn heap_bytes(&self) -> usize {
        size_of_val(&*self.chain.sizes)
            + size_of::<f64>()
                * (self.chain.pivots.capacity()
                    + self.chain.gains.capacity()
                    + self.border.as_ref().map_or(0, |b| b.responses.capacity()))
    }
}

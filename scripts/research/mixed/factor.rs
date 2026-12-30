//! Bordered band Cholesky: eliminate all faces except the first, then its Schur block.
//! No reflection, dummy coordinates, iteration, or repeated factorization is used.

pub struct Matrix {
    pub n: usize,
    r: usize,
    w: usize,
    band: Vec<f64>,
    border: Vec<f64>,
    corner: Vec<f64>,
}

impl Matrix {
    pub fn new(n: usize, r: usize, w: usize) -> Self {
        assert!(r <= n);
        Self {
            n,
            r,
            w,
            band: vec![0.0; (n - r) * (w + 1)],
            border: vec![0.0; (n - r) * r],
            corner: vec![0.0; r * r],
        }
    }
    // Add one lower-triangle entry. Symmetry is implicit, not added twice.
    pub fn add(&mut self, i: usize, j: usize, value: f64) {
        let (i, j) = if i >= j { (i, j) } else { (j, i) };
        if i < self.r {
            self.corner[i * self.r + j] += value;
            if i != j {
                self.corner[j * self.r + i] += value;
            }
        } else if j < self.r {
            self.border[(i - self.r) * self.r + j] += value;
        } else {
            assert!(i - j <= self.w, "non-banded interior entry");
            self.band[(i - self.r) * (self.w + 1) + i - j] += value;
        }
    }
}

fn band_solve(l: &[f64], w: usize, x: &mut [f64]) {
    for i in 0..x.len() {
        for j in i.saturating_sub(w)..i {
            x[i] -= l[i * (w + 1) + i - j] * x[j];
        }
        x[i] /= l[i * (w + 1)];
    }
    for i in (0..x.len()).rev() {
        for j in i + 1..(i + w + 1).min(x.len()) {
            x[i] -= l[j * (w + 1) + j - i] * x[j];
        }
        x[i] /= l[i * (w + 1)];
    }
}

pub struct Factor {
    r: usize,
    w: usize,
    l: Vec<f64>,
    c: Vec<f64>,
    z: Vec<f64>,
    schur: Vec<f64>,
    pub solves: usize,
    pub setup_rhs_solves: usize,
}

impl Factor {
    pub fn new(mut a: Matrix) -> Self {
        let m = a.n - a.r;
        let stride = a.w + 1;
        for i in 0..m {
            for j in i.saturating_sub(a.w)..=i {
                let mut v = a.band[i * stride + i - j];
                for k in i.saturating_sub(a.w).max(j.saturating_sub(a.w))..j {
                    v -= a.band[i * stride + i - k] * a.band[j * stride + j - k];
                }
                a.band[i * stride + i - j] = if i == j {
                    assert!(v.is_finite() && v > 0.0, "nonpositive interior pivot");
                    v.sqrt()
                } else {
                    v / a.band[j * stride]
                };
            }
        }
        let mut z = vec![0.0; m * a.r];
        let mut column = vec![0.0; m];
        for j in 0..a.r {
            for i in 0..m {
                column[i] = a.border[i * a.r + j];
            }
            band_solve(&a.band, a.w, &mut column);
            for i in 0..m {
                z[i * a.r + j] = column[i];
            }
        }
        for i in 0..a.r {
            for j in 0..=i {
                let mut v = a.corner[i * a.r + j];
                for k in 0..m {
                    v -= a.border[k * a.r + i] * z[k * a.r + j];
                }
                for k in 0..j {
                    v -= a.corner[i * a.r + k] * a.corner[j * a.r + k];
                }
                a.corner[i * a.r + j] = if i == j {
                    assert!(v.is_finite() && v > 0.0, "nonpositive cyclic Schur pivot");
                    v.sqrt()
                } else {
                    v / a.corner[j * a.r + j]
                };
            }
        }
        Self {
            r: a.r,
            w: a.w,
            l: a.band,
            c: a.border,
            z,
            schur: a.corner,
            solves: 0,
            setup_rhs_solves: a.r,
        }
    }
    pub fn solve(&mut self, x: &mut [f64]) {
        let (head, tail) = x.split_at_mut(self.r);
        assert_eq!(tail.len() * (self.w + 1), self.l.len());
        band_solve(&self.l, self.w, tail);
        for j in 0..self.r {
            for (i, y) in tail.iter().enumerate() {
                head[j] -= self.c[i * self.r + j] * y;
            }
        }
        for i in 0..self.r {
            for j in 0..i {
                head[i] -= self.schur[i * self.r + j] * head[j];
            }
            head[i] /= self.schur[i * self.r + i];
        }
        for i in (0..self.r).rev() {
            for j in i + 1..self.r {
                head[i] -= self.schur[j * self.r + i] * head[j];
            }
            head[i] /= self.schur[i * self.r + i];
        }
        for (i, y) in tail.iter_mut().enumerate() {
            for j in 0..self.r {
                *y -= self.z[i * self.r + j] * head[j];
            }
        }
        self.solves += 1;
    }
}

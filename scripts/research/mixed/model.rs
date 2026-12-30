//! Native variable face coordinates and frozen physical-space evolution.
use crate::factor::{Factor, Matrix};
use crate::{DT, H, HALF};
use std::f64::consts::TAU;
const K: [f64; 2] = [1.0, 0.2];
const G: [[f64; 2]; 2] = [[1.0 / 3.0, -1.0 / 15.0], [-1.0 / 15.0, 2.0 / 105.0]];

pub struct Layout {
    pub mask: Vec<usize>,
    pub offsets: Vec<usize>,
    pub size: usize,
}
impl Layout {
    pub fn new(mask: Vec<usize>) -> Self {
        assert!(mask.len() >= 3 && mask.iter().all(|&d| d == 1 || d == 2));
        let mut size = 0;
        let offsets = mask
            .iter()
            .map(|&d| {
                let i = size;
                size += d;
                i
            })
            .collect();
        Self {
            mask,
            offsets,
            size,
        }
    }
    pub fn matrix(&self, alpha: f64) -> Matrix {
        let mut a = Matrix::new(self.size, self.mask[0], 3);
        for i in 0..self.mask.len() {
            for b in 0..self.mask[i] {
                for c in 0..=b {
                    let g = G[b][c] + if b == 0 && c == 0 { alpha } else { 0.0 };
                    let k = if b == c { K[b] } else { 0.0 };
                    a.add(
                        self.offsets[i] + b,
                        self.offsets[i] + c,
                        k + 2.0 * g / (H * H),
                    );
                }
            }
            let j = (i + 1) % self.mask.len();
            for b in 0..self.mask[i] {
                for c in 0..self.mask[j] {
                    let g = G[b][c] + if b == 0 && c == 0 { alpha } else { 0.0 };
                    a.add(self.offsets[i] + b, self.offsets[j] + c, -g / (H * H));
                }
            }
        }
        a
    }
    pub fn coefficient(&self, x: &[f64], face: usize, b: usize) -> f64 {
        let face = face % self.mask.len();
        if b < self.mask[face] {
            x[self.offsets[face] + b]
        } else {
            0.0
        }
    }
    pub fn forcing(&self, eta: &[f64], rhs: &mut [f64]) {
        rhs.fill(0.0);
        let n = eta.len();
        for i in 0..n {
            rhs[self.offsets[i]] = (eta[(i + n - 1) % n] - eta[i]) / H;
        }
    }
    pub fn divergence(&self, x: &[f64], i: usize, b: usize) -> f64 {
        (self.coefficient(x, i + 1, b) - self.coefficient(x, i, b)) / H
    }
    // Fixed-Q minimization in the entire retained shape space, including the seam.
    pub fn initialize(&self, psi: &mut [f64]) -> (usize, usize, usize) {
        let faces: Vec<_> = (0..self.mask.len())
            .filter(|&i| self.mask[i] == 2)
            .collect();
        if faces.is_empty() {
            return (0, 0, 0);
        }
        let mut index = vec![None; self.mask.len()];
        for (j, &i) in faces.iter().enumerate() {
            index[i] = Some(j);
        }
        let mut a = Matrix::new(faces.len(), usize::from(self.mask[0] == 2), 1);
        let mut rhs = vec![0.0; faces.len()];
        let n = self.mask.len();
        for (j, &i) in faces.iter().enumerate() {
            a.add(j, j, K[1] + 2.0 * G[1][1] / (H * H));
            if let Some(k) = index[(i + 1) % n] {
                a.add(j, k, -G[1][1] / (H * H));
            }
            let q = |f| psi[self.offsets[f]];
            rhs[j] = -G[1][0] * (2.0 * q(i) - q((i + n - 1) % n) - q((i + 1) % n)) / (H * H);
        }
        let mut f = Factor::new(a);
        f.solve(&mut rhs);
        for (j, &i) in faces.iter().enumerate() {
            psi[self.offsets[i] + 1] = rhs[j];
        }
        (1, f.solves, f.setup_rhs_solves)
    }
}

pub struct State {
    pub eta: Vec<f64>,
    pub psi: Vec<f64>,
    pub acceleration: Vec<f64>,
    predictor: Vec<f64>,
}
impl State {
    pub fn new(layout: &Layout, case: &str) -> Self {
        let n = layout.mask.len();
        let mut eta = vec![0.0; n];
        let mut psi = vec![0.0; layout.size];
        if n == 12 {
            for i in 0..n {
                let c = TAU * (i as f64 + 0.5) / 12.0;
                let f = TAU * i as f64 / 12.0;
                eta[i] = if case == "constant" {
                    0.001
                } else {
                    0.001 * (c.cos() + 0.3 * (2.0 * c).sin())
                };
                psi[layout.offsets[i]] = if case == "constant" {
                    0.0005
                } else {
                    0.001 * (0.8 * f.sin() + 0.2 * (2.0 * f).cos())
                };
            }
        } else {
            for (lo, hi, k0, sigma) in [(6, 35, 0.25, 0.0625), (72, 152, TAU * 28.0 / 128.0, 0.22)]
            {
                let weight = |j| (-0.5 * ((TAU * j as f64 / 512.0 - k0) / sigma).powi(2)).exp();
                let total: f64 = (lo..=hi).map(weight).sum();
                for j in lo..=hi {
                    let k = TAU * j as f64 / 512.0;
                    let z = k * H / 2.0;
                    let a = 0.001 * weight(j) / total * z.sin() / z;
                    let q = a * (k.tanh() / k).sqrt() / z.cos();
                    for i in 0..n {
                        eta[i] += a * (k * ((i as f64 + 0.5) * H - 10.0)).cos();
                        psi[layout.offsets[i]] += q * (k * (i as f64 * H - 10.0)).cos();
                    }
                }
            }
        }
        Self {
            eta,
            psi,
            acceleration: vec![0.0; layout.size],
            predictor: vec![0.0; n],
        }
    }
    // If requested, return polynomial midpoint pressure before replacing the endpoints.
    pub fn step(&mut self, layout: &Layout, factor: &mut Factor, pressure: &mut [f64]) {
        for i in 0..self.eta.len() {
            self.predictor[i] = self.eta[i] - HALF * layout.divergence(&self.psi, i, 0);
        }
        layout.forcing(&self.predictor, &mut self.acceleration);
        factor.solve(&mut self.acceleration);
        for i in 0..self.eta.len() {
            let change = DT
                * (layout.divergence(&self.psi, i, 0)
                    + HALF * layout.divergence(&self.acceleration, i, 0));
            if !pressure.is_empty() {
                let eta_mid = self.eta[i] - 0.5 * change;
                let d0 = layout.divergence(&self.acceleration, i, 0);
                let d1 = layout.divergence(&self.acceleration, i, 1);
                pressure[3 * i] = eta_mid - 0.5 * d0 + 0.125 * d1;
                pressure[3 * i + 1] = 0.5 * d0 - 0.25 * d1;
                pressure[3 * i + 2] = 0.125 * d1;
            }
            self.eta[i] -= change;
        }
        for (x, a) in self.psi.iter_mut().zip(&self.acceleration) {
            *x += DT * a;
        }
    }
}

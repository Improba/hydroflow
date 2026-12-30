//! One kinetic metric on native face nodes. Internal wall constraints and
//! the duplicated output at the periodic seam add no solver unknowns.

mod factor;

use self::factor::{Block, Factor};
use crate::profiles::{expand, p1_element};
use crate::{DT, DX, Profile};

fn basis(p: usize, i: usize) -> [f64; 5] {
    let mut unit = [0.; 4];
    unit[i] = 1.;
    let [a, b, c, d] = if p == 2 {
        expand([unit[0], unit[1]])
    } else {
        unit
    };
    [0., a, b, c, d]
}

// On every cell the common four-interval grid exactly integrates both
// spaces. In particular at a transition form L^T mass R, without
// projecting a fine profile to the neighboring coarse space.
fn block(p: usize, q: usize, diagonal: bool, midpoint: bool) -> Block {
    let (stiffness, mass) = p1_element(0.25);
    let mut out = [[0.; 4]; 4];
    let multiplicity = if diagonal { 2. } else { 1. };
    for i in 0..p {
        let v = basis(p, i);
        for j in 0..q {
            let w = basis(q, j);
            let mut k = 0.;
            let mut m = 0.;
            for layer in 0..4 {
                for a in 0..2 {
                    for b in 0..2 {
                        let product = v[layer + a] * w[layer + b];
                        k += stiffness[a][b] * product;
                        m += mass[a][b] * product;
                    }
                }
            }
            if midpoint {
                m += (DT * DT / 4.) * v[4] * w[4];
            }
            out[i][j] = multiplicity * m / (DX * DX);
            if diagonal {
                out[i][j] += k;
            }
        }
    }
    out
}

fn factor(orders: &[usize], fixed_top: bool, midpoint: bool) -> Factor {
    // At initialization use the leading (p-1) by (q-1) blocks.
    let sizes: Vec<_> = orders
        .iter()
        .map(|p| p.saturating_sub(fixed_top as usize))
        .collect();
    Factor::new(
        &sizes,
        |i| block(orders[i], orders[i], true, midpoint),
        |i, j| block(orders[i], orders[j], false, midpoint),
    )
}

pub struct Columns {
    orders: Box<[usize]>,
    launch: Factor,
    pressure: Factor,
    step: Factor,
    work: Box<[f64]>,
}

impl Columns {
    pub fn new(orders: &[usize], periodic: bool) -> Self {
        assert!(orders.len() >= 3 && orders.iter().all(|&p| matches!(p, 2 | 4)));
        let n = orders.len() - 1;
        assert!(!periodic || orders[0] == orders[n]);
        let mut orders: Box<[usize]> = orders[..n].into();
        if !periodic {
            orders[0] = 0;
        }
        Self {
            launch: factor(&orders, true, false),
            pressure: factor(&orders, false, false),
            step: factor(&orders, false, true),
            work: vec![0.; orders.iter().sum()].into(),
            orders,
        }
    }

    pub fn bytes(&self) -> usize {
        size_of::<Self>()
            + size_of_val(&*self.orders)
            + size_of_val(&*self.work)
            + self.launch.heap_bytes()
            + self.pressure.heap_bytes()
            + self.step.heap_bytes()
    }

    pub fn initialize(&mut self, q_faces: &[f64], psi: &mut [Profile]) {
        let n = self.orders.len();
        assert_eq!(q_faces.len(), n + 1);
        assert_eq!(psi.len(), n + 1);
        // Given top Q, stationarity requires M_ii psi_i = -M_it Q.
        // Leave the two wall profiles at zero even if Q has roundoff there.
        let mut end = 0;
        for (j, &p) in self.orders.iter().enumerate() {
            if p == 0 {
                continue;
            }
            let d = block(p, p, true, false);
            let row = &mut self.work[end..end + p - 1];
            for i in 0..p - 1 {
                row[i] = -d[i][p - 1] * q_faces[j];
            }
            for neighbor in [(j + n - 1) % n, (j + 1) % n] {
                let q = self.orders[neighbor];
                if q > 0 {
                    let c = block(p, q, false, false);
                    for i in 0..p - 1 {
                        row[i] += c[i][q - 1] * q_faces[neighbor];
                    }
                }
            }
            end += p - 1;
        }
        self.launch.solve(&mut self.work[..end]);
        let mut pos = 0;
        for (j, &p) in self.orders.iter().enumerate() {
            psi[j] = match p {
                0 => [0.; 4],
                2 => expand([self.work[pos], q_faces[j]]),
                _ => [
                    self.work[pos],
                    self.work[pos + 1],
                    self.work[pos + 2],
                    q_faces[j],
                ],
            };
            pos += p.saturating_sub(1);
        }
        psi[n] = psi[0];
    }

    pub fn acceleration(&mut self, eta: &[f64], midpoint: bool, result: &mut [Profile]) {
        let n = self.orders.len();
        assert_eq!(eta.len(), n);
        assert_eq!(result.len(), n + 1);
        self.work.fill(0.);
        let mut end = 0;
        let mut left = eta[n - 1];
        for (&p, &right) in self.orders.iter().zip(eta) {
            end += p;
            if p != 0 {
                self.work[end - 1] = (left - right) / DX;
            }
            left = right;
        }
        let matrix = if midpoint { &self.step } else { &self.pressure };
        matrix.solve(&mut self.work);
        let mut pos = 0;
        for (j, &p) in self.orders.iter().enumerate() {
            result[j] = match p {
                0 => [0.; 4],
                2 => expand([self.work[pos], self.work[pos + 1]]),
                _ => self.work[pos..pos + 4].try_into().unwrap(),
            };
            pos += p;
        }
        result[n] = result[0];
    }
}

#[cfg(test)]
mod tests;

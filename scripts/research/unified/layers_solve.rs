//! Direct block tridiagonal solver for the pressures of layers.rs.
use crate::layers::{Block, Col, MAX};

#[derive(Default)]
pub struct Solver {
    pub d: Vec<Block>,
    pub up: Vec<Block>,
    pub r: Vec<Col>,
}

impl Solver {
    /// Symmetric positive definite blocks, so no pivoting is needed.
    pub fn solve(&mut self, size: &[usize], p: &mut [Col]) {
        let last = size.len() - 1;
        for f in 0..=last {
            let k = size[f];
            let next = if f < last { size[f + 1] } else { 0 };
            let (d, up, r) = (&mut self.d[f], &mut self.up[f], &mut self.r[f]);
            let keep = *up;
            // Gauss-Jordan: up becomes D^-1 up, r becomes D^-1 r.
            for i in 0..k {
                let inv = 1.0 / d[i][i];
                d[i][i..k].iter_mut().for_each(|x| *x *= inv);
                up[i][..next].iter_mut().for_each(|x| *x *= inv);
                r[i] *= inv;
                for j in (0..k).filter(|&j| j != i) {
                    let e = d[j][i];
                    for a in i..k {
                        d[j][a] -= e * d[i][a];
                    }
                    for a in 0..next {
                        up[j][a] -= e * up[i][a];
                    }
                    r[j] -= e * r[i];
                }
            }
            let (up, r) = (*up, *r);
            for a in 0..next {
                for i in 0..k {
                    self.r[f + 1][a] -= keep[i][a] * r[i];
                    for b in 0..next {
                        self.d[f + 1][a][b] -= keep[i][a] * up[i][b];
                    }
                }
            }
        }
        for f in (0..=last).rev() {
            p[f] = [0.0; MAX];
            for i in 0..size[f] {
                p[f][i] = self.r[f][i];
                if f < last {
                    for a in 0..size[f + 1] {
                        p[f][i] -= self.up[f][i][a] * p[f + 1][a];
                    }
                }
            }
        }
    }
}

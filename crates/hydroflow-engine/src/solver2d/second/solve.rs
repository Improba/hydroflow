//! Conjugate gradients on the corners that carry pressure. The operator
//! behaves like 1 - (h/2)² times the Laplacian, so the iteration count depends
//! on depth over cell size and never on the length of the domain.

use super::parallel::Team;
use crate::Real;

/// The corner itself and its eight neighbours. Absent ones have a zero weight.
#[derive(Clone, Copy, Default)]
pub(super) struct Stencil {
    pub at: [u32; 9],
    pub weight: [Real; 9],
}

#[derive(Default)]
pub(super) struct Work {
    pub rows: Vec<Stencil>,
    pub inverse: Vec<Real>,
    pub right: Vec<Real>,
    residual: Vec<Real>,
    scaled: Vec<Real>,
    search: Vec<Real>,
    image: Vec<Real>,
}

/// Fewer corners than this are quicker on one worker.
const ALONE: usize = 3000;

/// Part of the product from the given row on.
fn fill(rows: &[Stencil], q: &[Real], start: usize, out: &mut [Real]) {
    for (row, out) in rows[start..].iter().zip(out) {
        let mut sum = 0.0;
        for (&i, &w) in row.at.iter().zip(&row.weight) {
            sum += w * q[i as usize];
        }
        *out = sum;
    }
}

fn dot(a: &[Real], b: &[Real]) -> Real {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

impl Work {
    pub fn solve(&mut self, q: &mut [Real], team: Team) -> Result<usize, String> {
        let n = q.len();
        let team = Team(team.0 && n >= ALONE);
        for field in [
            &mut self.residual,
            &mut self.scaled,
            &mut self.search,
            &mut self.image,
        ] {
            field.resize(n, 0.0);
        }
        let size: Real = team
            .collect(n.div_ceil(1024), |b| {
                (b * 1024..((b + 1) * 1024).min(n))
                    .map(|i| self.right[i] * self.right[i] * self.inverse[i])
                    .sum::<Real>()
            })
            .into_iter()
            .sum();
        // Squared norms: the relative residual falls to 1e-6.
        // The floor is about 1e-9 m²/s² of pressure.
        let goal = size * 1e-12 + 1e-20 * n as Real;
        let rows = &self.rows;
        team.blocks(&mut self.image, |start, image| fill(rows, q, start, image));
        for i in 0..n {
            self.residual[i] = self.right[i] - self.image[i];
            self.scaled[i] = self.residual[i] * self.inverse[i];
        }
        self.search.copy_from_slice(&self.scaled);
        let mut power = team.dot(&self.residual, &self.scaled);
        for count in 0..2000 {
            if !power.is_finite() {
                break;
            }
            if power <= goal {
                return Ok(count);
            }
            let (rows, search) = (&self.rows, &self.search);
            let curve = team.sweep([&mut self.image], |start, [image]| {
                fill(rows, search, start, image);
                dot(&search[start..], image)
            });
            let step = power / curve;
            let (image, inverse) = (&self.image, &self.inverse);
            let fields = [&mut *q, &mut self.residual, &mut self.scaled];
            let next = team.sweep(fields, |start, [q, r, z]| {
                for i in 0..q.len() {
                    q[i] += step * search[start + i];
                    r[i] -= step * image[start + i];
                    z[i] = r[i] * inverse[start + i];
                }
                dot(r, z)
            });
            let keep = next / power;
            power = next;
            let scaled = &self.scaled;
            team.blocks(&mut self.search, |start, p| {
                for (p, z) in p.iter_mut().zip(&scaled[start..]) {
                    *p = z + keep * *p;
                }
            });
        }
        Err(format!(
            "the pressure solve on {n} corners did not converge"
        ))
    }
}

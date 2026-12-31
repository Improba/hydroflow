//! The eight images of a run by flips and transposition.

use crate::case::{Case, Edge, State, largest_gap};
use crate::physics::Axis;

#[derive(Clone, Copy, Debug)]
pub struct Image {
    pub transpose: bool,
    pub flip_x: bool,
    pub flip_y: bool,
}

pub const TRANSPOSE: Image = Image {
    transpose: true,
    flip_x: false,
    flip_y: false,
};

impl Image {
    pub fn all() -> impl Iterator<Item = Image> {
        (0..8).map(|k| Image {
            transpose: k & 4 != 0,
            flip_x: k & 1 != 0,
            flip_y: k & 2 != 0,
        })
    }

    fn size(self, case: &Case) -> (usize, usize) {
        if self.transpose {
            (case.ny, case.nx)
        } else {
            (case.nx, case.ny)
        }
    }

    fn cells(self, case: &Case, field: &[f64]) -> Vec<f64> {
        let (nx, ny) = self.size(case);
        let mut out = vec![0.0; nx * ny];
        for j in 0..case.ny {
            for i in 0..case.nx {
                let a = if self.flip_x { case.nx - 1 - i } else { i };
                let b = if self.flip_y { case.ny - 1 - j } else { j };
                let (a, b) = if self.transpose { (b, a) } else { (a, b) };
                out[b * nx + a] = field[j * case.nx + i];
            }
        }
        out
    }

    /// Velocities (or fluxes) of the image: a flip changes their sign.
    pub fn velocities(self, case: &Case, u: &[f64], v: &[f64]) -> (Vec<f64>, Vec<f64>) {
        let (nx, ny) = self.size(case);
        let mut out = [vec![0.0; (nx + 1) * ny], vec![0.0; nx * (ny + 1)]];
        for (a, axis) in Axis::of(case.nx, case.ny).iter().enumerate() {
            let (flip_n, flip_t) = if a == 0 {
                (self.flip_x, self.flip_y)
            } else {
                (self.flip_y, self.flip_x)
            };
            let to = usize::from((a == 1) != self.transpose);
            let target = Axis::of(nx, ny)[to];
            let source = if a == 0 { u } else { v };
            for j in 0..axis.nt {
                for i in 0..=axis.nn {
                    let p = if flip_n { axis.nn - i } else { i };
                    let q = if flip_t { axis.nt - 1 - j } else { j };
                    let sign = if flip_n { -1.0 } else { 1.0 };
                    out[to][target.face(p, q)] = sign * source[axis.face(i, j)];
                }
            }
        }
        let [u, v] = out;
        (u, v)
    }

    pub fn case(self, case: &Case) -> Case {
        let (nx, ny) = self.size(case);
        let [mut w, mut e, mut s, mut n]: [Edge; 4] = case.sides;
        if self.flip_x {
            std::mem::swap(&mut w, &mut e);
        }
        if self.flip_y {
            std::mem::swap(&mut s, &mut n);
        }
        let sides = if self.transpose {
            [s, n, w, e]
        } else {
            [w, e, s, n]
        };
        let (u, v) = self.velocities(case, &case.u, &case.v);
        Case {
            nx,
            ny,
            dx: case.dx,
            bed: self.cells(case, &case.bed),
            manning: self.cells(case, &case.manning),
            sides,
            h: self.cells(case, &case.h),
            u,
            v,
        }
    }

    /// Largest difference between an image state and the image of the original,
    /// over every cell and every face.
    pub fn gap(self, case: &Case, original: &State, image: &State) -> f64 {
        let (u, v) = self.velocities(case, &original.u, &original.v);
        largest_gap(&self.cells(case, &original.h), &image.h)
            .max(largest_gap(&u, &image.u))
            .max(largest_gap(&v, &image.v))
    }
}

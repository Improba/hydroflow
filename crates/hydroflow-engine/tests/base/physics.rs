//! Gravity, the layout of the fields along each axis, and the energy of closed
//! domains, read from SOCLE-3 independently of the engine.

use crate::case::{Case, State};

pub const G: f64 = 9.81;

/// One code path for both axes: along axis x, i counts columns and j rows;
/// along axis y, i counts rows.
#[derive(Clone, Copy)]
pub struct Axis {
    pub x: bool,
    /// Cells along the axis and across it.
    pub nn: usize,
    pub nt: usize,
    nx: usize,
}

impl Axis {
    pub fn of(nx: usize, ny: usize) -> [Axis; 2] {
        [
            Axis {
                x: true,
                nn: nx,
                nt: ny,
                nx,
            },
            Axis {
                x: false,
                nn: ny,
                nt: nx,
                nx,
            },
        ]
    }

    pub fn cell(&self, i: usize, j: usize) -> usize {
        if self.x {
            j * self.nx + i
        } else {
            i * self.nx + j
        }
    }

    pub fn face(&self, i: usize, j: usize) -> usize {
        if self.x {
            j * (self.nx + 1) + i
        } else {
            i * self.nx + j
        }
    }
}

/// Energy of a domain closed by walls, without dx: sum of theta u^2 / 2 over
/// the faces and g h (h / 2 + b) over the cells.
pub fn energy(case: &Case, state: &State) -> f64 {
    assert!(case.closed(), "energy is read on closed domains only");
    let mut total = 0.0;
    for (a, axis) in Axis::of(case.nx, case.ny).iter().enumerate() {
        let normal = if a == 0 { &state.u } else { &state.v };
        for j in 0..axis.nt {
            for i in 1..axis.nn {
                let theta = (state.h[axis.cell(i - 1, j)] + state.h[axis.cell(i, j)]) / 2.0;
                total += theta * normal[axis.face(i, j)].powi(2) / 2.0;
            }
        }
    }
    let potential = state.h.iter().zip(&case.bed);
    total + potential.map(|(h, b)| G * h * (h / 2.0 + b)).sum::<f64>()
}

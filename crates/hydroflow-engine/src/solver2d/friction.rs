//! Pointwise implicit Manning update (model §5.5).

use super::state::{Cell, Grid, State};
use crate::Real;
use libm::{cbrt, frexp, hypot, scalbn};

/// Transport has already validated the state and zeroed inactive discharges.
pub(super) fn apply(grid: &Grid, next: &mut State, coefficients: &[Real], dt: Real, gravity: Real) {
    for i in grid.representative_blocks().flatten() {
        let n = coefficients[i];
        let cell = next.cell(i);
        if n == 0.0 || (cell.qx == 0.0 && cell.qy == 0.0) {
            continue;
        }
        (next.qx[i], next.qy[i]) = damp(cell, dt, gravity, n);
    }
    if let Some(axis) = grid.repeated {
        axis.replicate(grid, &mut next.qx, None);
        axis.replicate(grid, &mut next.qy, None);
    }
}

/// For wet moving water, write x = dt g n² |q| / h^(7/3) as m * 2^e.
/// Separate powers of two so neither squaring n nor dividing by a thin
/// layer can overflow or underflow before the other factors are applied.
pub(super) fn damp(cell: Cell, dt: Real, gravity: Real, n: Real) -> (Real, Real) {
    let Cell { h, qx, qy } = cell;
    let (t, et) = frexp(dt);
    let (g, eg) = frexp(gravity);
    let (r, er) = frexp(n);
    let (d, ed) = frexp(h);
    let (c, ec) = frexp(cbrt(h));
    let (major, eq) = frexp(qx.abs().max(qy.abs()));
    let minor = scalbn(qx.abs().min(qy.abs()), -eq);
    let m = t * g * r * r * hypot(major, minor) / (d * d * c);
    let e = et + eg + 2 * er + eq - 2 * ed - ec;

    // Divide 1/2 + sqrt(1/4 + x) by 2^k, keeping the radicand bounded.
    // For e < 0, even an underflow of x is negligible beside 1/4.
    let k = (e / 2).max(0);
    let half = scalbn(0.5, -k);
    let denominator = half + (half * half + scalbn(m, e - 2 * k)).sqrt();
    let factor = scalbn(denominator.recip(), -k);
    if factor.is_normal() {
        return (qx * factor, qy * factor);
    }

    // The factor itself may underflow while the discharge is representable.
    let scale = |q| {
        let (fraction, exponent) = frexp(q);
        scalbn(fraction / denominator, exponent - k)
    };
    (scale(qx), scale(qy))
}

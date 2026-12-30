//! Pointwise implicit Manning update (model §5.5).

use super::state::{Cell, Grid, State};
use crate::Real;
use libm::{cbrt, frexp, hypot, scalbn};

/// Transport has already validated the state and zeroed inactive discharges.
pub(super) fn apply(grid: &Grid, next: &mut State, coefficients: &[Real], dt: Real, gravity: Real) {
    for i in grid.representative_blocks().flatten() {
        (next.qx[i], next.qy[i]) = update(next.cell(i), dt, gravity, coefficients[i]);
    }
}

#[inline]
pub(super) fn update(cell: Cell, dt: Real, gravity: Real, n: Real) -> (Real, Real) {
    if n == 0.0 || (cell.qx == 0.0 && cell.qy == 0.0) {
        (cell.qx, cell.qy)
    } else {
        damp(cell, dt, gravity, n)
    }
}

/// Fast path for the parallel update. The reference method below handles
/// all other exponents, including subnormal depths and extreme roughness.
#[inline]
pub(super) fn parallel_update(cell: Cell, dt: Real, gravity: Real, n: Real) -> (Real, Real) {
    let Cell { h, qx, qy } = cell;
    let largest = qx.abs().max(qy.abs());
    if n == 0.0 || largest == 0.0 {
        return (qx, qy);
    }
    // Positive binary64 inputs in [2^-96, 2^96). The sign bit, if
    // present, puts the extracted integer outside this exponent range.
    let bounded = |x: Real| ((1023 - 96)..(1023 + 96)).contains(&(x.to_bits() >> 52));
    if !(bounded(dt) && bounded(gravity) && bounded(n) && bounded(h) && bounded(largest)) {
        return damp(cell, dt, gravity, n);
    }

    // Keep exactly the reference hypot arguments, including any rounding
    // of a tiny secondary discharge to a subnormal or to zero.
    let (major, eq) = frexp(largest);
    let minor = scalbn(qx.abs().min(qy.abs()), -eq);
    let magnitude = scalbn(hypot(major, minor), eq);

    // Every intermediate below, up to the final component products, is
    // normal. The numerator is in [2^-480, 2^481], denominator in
    // [2^-224, 2^224], and x in [2^-704, 2^705]. In damp, e <= 701,
    // so even (0.5 * 2^-k)^2 is normal. Binary scaling preserves the
    // rounded significand, including ties to even. Thus x equals m * 2^e
    // exactly, and scaling both terms in the sum under sqrt by 2^(2k)
    // scales its rounded root by 2^k. There is no subtraction. The
    // reciprocal cancels that scale and gives the identical normal factor.
    // The final products retain signed zeros and may underflow as in damp.
    let x = dt * gravity * n * n * magnitude / (h * h * cbrt(h));
    let factor = (0.5 + (0.25 + x).sqrt()).recip();
    (qx * factor, qy * factor)
}

/// For wet moving water, write x = dt g n² |q| / h^(7/3) as m * 2^e.
/// Separate powers of two so neither squaring n nor dividing by a thin
/// layer can overflow or underflow before the other factors are applied.
#[inline]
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

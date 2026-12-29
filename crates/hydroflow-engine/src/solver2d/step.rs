//! Two-dimensional CFL and unsplit forward Euler update.

use super::{
    state::{Cell, Grid, State},
    sweep::Sweep,
};
use crate::Real;

/// No finite CFL limit is needed when every depth is exactly zero.
pub(super) fn cfl_step(
    grid: &Grid,
    state: &State,
    gravity: Real,
    cfl: Real,
    dry_depth: Real,
    trace_max: [Real; 2],
) -> Result<Option<Real>, String> {
    // Mirroring only changes signs, so wall traces add no larger speeds.
    let [mut ax, mut ay] = trace_max;
    // Maxima of repeated finite, nonnegative speeds are idempotent.
    for block in grid.representative_blocks() {
        let (mut bx, mut by) = (0.0 as Real, 0.0 as Real);
        for i in block {
            let cell = state.cell(i);
            let c = (gravity * cell.h).sqrt();
            let (u, v) = cell.velocity(dry_depth);
            let x = u.abs() + c;
            let y = v.abs() + c;
            if (cell.h > 0.0 && c == 0.0) || !x.is_finite() || !y.is_finite() {
                return Err(format!("unrepresentable CFL speed at cell {i}: {cell:?}"));
            }
            bx = bx.max(x);
            by = by.max(y);
        }
        ax = ax.max(bx);
        ay = ay.max(by);
    }
    if ax == 0.0 && ay == 0.0 {
        return Ok(None);
    }
    let dt = cfl / (ax / grid.dx + ay / grid.dy);
    if !dt.is_finite() || dt <= 0.0 {
        return Err(format!("invalid CFL step {dt} (ax={ax}, ay={ay})"));
    }
    Ok(Some(dt))
}

pub(super) fn advance(
    grid: &Grid,
    old: &State,
    next: &mut State,
    x: &Sweep,
    y: &Sweep,
    dt: Real,
    dry_depth: Real,
) -> Result<(), String> {
    let cx = dt / grid.dx;
    let cy = dt / grid.dy;
    if !cx.is_finite() || !cy.is_finite() || cx == 0.0 || cy == 0.0 {
        return Err(format!(
            "unrepresentable step ratios dt/dx={cx}, dt/dy={cy}"
        ));
    }
    // A repeated stencil has bit-identical old state and both pairs
    // of face inputs. Its outflow, dry check and update are identical too.
    for i in grid.representative_blocks().flatten() {
        let a = x.balance(grid, i);
        let b = y.balance(grid, i);
        let cell = old.cell(i);
        let ox = a.outflow();
        let oy = b.outflow();
        let out = cx * ox + cy * oy;
        // Test the fluxes themselves: scaling by dt/dx can underflow to zero.
        let dry_outflow = cell.h == 0.0 && (ox > 0.0 || oy > 0.0);
        let h = cell.h - cx * (a.high - a.low) - cy * (b.high - b.low);
        let qx = cell.qx - cx * a.normal - cy * b.tangent;
        let qy = cell.qy - cx * a.tangent - cy * b.normal;
        if dry_outflow
            || !out.is_finite()
            || out > cell.h
            || !h.is_finite()
            || h < 0.0
            || !qx.is_finite()
            || !qy.is_finite()
        {
            return Err(format!(
                "rejected update at cell {i}: {cell:?}, fluxes x={a:?}, y={b:?}, outflow depth={out}, dry outflow={dry_outflow}, dt={dt}, h={h}, qx={qx}, qy={qy}, dry_depth={dry_depth}"
            ));
        }
        next.set(i, Cell { h, qx, qy }, dry_depth);
    }
    Ok(())
}

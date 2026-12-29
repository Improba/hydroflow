//! Two-dimensional CFL and unsplit forward Euler update.

use super::{
    state::{Grid, State},
    sweep::Sweep,
};
use crate::Real;

pub(super) fn cfl_step(
    grid: &Grid,
    state: &State,
    gravity: Real,
    cfl: Real,
) -> Result<Real, String> {
    // Mirroring only changes signs, so wall traces add no larger speeds.
    let (mut ax, mut ay) = (0.0 as Real, 0.0 as Real);
    for block in grid.blocks() {
        let (mut bx, mut by) = (0.0 as Real, 0.0 as Real);
        for i in block {
            let cell = state.cell(i);
            let c = (gravity * cell.h).sqrt();
            let x = (cell.qx / cell.h).abs() + c;
            let y = (cell.qy / cell.h).abs() + c;
            if c == 0.0 || !x.is_finite() || !y.is_finite() {
                return Err(format!("unrepresentable CFL speed at cell {i}: {cell:?}"));
            }
            bx = bx.max(x);
            by = by.max(y);
        }
        ax = ax.max(bx);
        ay = ay.max(by);
    }
    let dt = cfl / (ax / grid.dx + ay / grid.dy);
    if !dt.is_finite() || dt <= 0.0 {
        return Err(format!("invalid CFL step {dt} (ax={ax}, ay={ay})"));
    }
    Ok(dt)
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
    for i in grid.blocks().flatten() {
        let a = x.balance(grid, i);
        let b = y.balance(grid, i);
        let cell = old.cell(i);
        let out = cx * a.outflow() + cy * b.outflow();
        let h = cell.h - cx * (a.high - a.low) - cy * (b.high - b.low);
        let qx = cell.qx - cx * a.normal - cy * b.tangent;
        let qy = cell.qy - cx * a.tangent - cy * b.normal;
        if !out.is_finite()
            || out > cell.h
            || !h.is_finite()
            || h <= dry_depth
            || !qx.is_finite()
            || !qy.is_finite()
        {
            return Err(format!(
                "rejected wet update at cell {i}: {cell:?}, fluxes x={a:?}, y={b:?}, outflow depth={out}, dt={dt}, h={h}, qx={qx}, qy={qy}, dry_depth={dry_depth}"
            ));
        }
        next.h[i] = h;
        next.qx[i] = qx;
        next.qy[i] = qy;
    }
    Ok(())
}

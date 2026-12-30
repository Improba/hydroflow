//! Two-dimensional CFL and unsplit forward Euler update.

use super::{
    state::{Cell, Grid, State},
    sweep::Sweep,
};
use crate::Real;
use rayon::prelude::*;

/// No finite CFL limit is needed when every depth is exactly zero.
pub(super) fn cfl_step(
    grid: &Grid,
    state: &State,
    gravity: Real,
    cfl: Real,
    dry_depth: Real,
    trace_max: [Real; 2],
    maxima: &mut [[Real; 2]],
) -> Result<Option<Real>, String> {
    // Mirroring only changes signs, so wall traces add no larger speeds.
    let [mut ax, mut ay] = trace_max;
    if grid.parallel && grid.repeated.is_none() {
        // Each block writes one preallocated slot. Search in block order,
        // never allowing a later failing worker to mask an earlier error.
        let error = maxima
            .par_iter_mut()
            .enumerate()
            .find_map_first(|(index, slot)| {
                let start = index * Grid::BLOCK;
                let block = start..(start + Grid::BLOCK).min(grid.bed.len());
                speeds(state, gravity, dry_depth, block)
                    .map(|pair| *slot = pair)
                    .err()
            });
        if let Some(error) = error {
            return Err(error);
        }
        for &[bx, by] in maxima.iter() {
            ax = ax.max(bx);
            ay = ay.max(by);
        }
    } else {
        for block in grid.representative_blocks() {
            let [bx, by] = speeds(state, gravity, dry_depth, block)?;
            ax = ax.max(bx);
            ay = ay.max(by);
        }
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

fn speeds(
    state: &State,
    gravity: Real,
    dry_depth: Real,
    block: impl Iterator<Item = usize>,
) -> Result<[Real; 2], String> {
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
    Ok([bx, by])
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
    let predict = |i| -> Result<Cell, String> {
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
        Ok(Cell { h, qx, qy })
    };
    if grid.parallel && grid.repeated.is_none() {
        let chunks = (
            next.h.par_chunks_mut(Grid::BLOCK),
            next.qx.par_chunks_mut(Grid::BLOCK),
            next.qy.par_chunks_mut(Grid::BLOCK),
        );
        let error = chunks
            .into_par_iter()
            .enumerate()
            .find_map_first(|(index, (h, x, y))| {
                for j in 0..h.len() {
                    let cell = match predict(index * Grid::BLOCK + j) {
                        Ok(cell) => cell.project(dry_depth),
                        Err(error) => return Some(error),
                    };
                    (h[j], x[j], y[j]) = (cell.h, cell.qx, cell.qy);
                }
                None
            });
        if let Some(error) = error {
            return Err(error);
        }
    } else {
        for i in grid.representative_blocks().flatten() {
            next.set(i, predict(i)?, dry_depth);
        }
    }
    Ok(())
}

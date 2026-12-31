//! Two-dimensional CFL and unsplit forward Euler update.

use super::{
    active::{WIDTH, WORDS, offsets},
    friction,
    state::{Axis, Cell, Grid, State},
    sweep::Sweep,
};
use crate::Real;
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Fastest signals on both axes, in the cells and at the open sides.
pub(super) fn top_speeds(
    grid: &mut Grid,
    state: &State,
    trace_max: [Real; 2],
) -> Result<[Real; 2], String> {
    let (gravity, dry_depth) = (grid.gravity, grid.dry_depth);
    // Mirroring only changes signs, so wall traces add no larger speeds.
    let [mut ax, mut ay] = trace_max;
    if let Some(active) = &mut grid.active
        && grid.repeated.is_none()
    {
        // Preserve the block reduction and order of failures. A +0
        // depth has projected discharge and contributes only +0 speeds.
        let error = active
            .maxima
            .par_iter_mut()
            .zip(active.words.par_chunks_mut(WORDS))
            .zip(state.h.par_chunks(Grid::BLOCK))
            .with_min_len(5)
            .enumerate()
            .find_map_first(|(index, ((slot, words), depths))| {
                let start = index * Grid::BLOCK;
                let cells = words
                    .iter_mut()
                    .zip(depths.chunks(WIDTH))
                    .enumerate()
                    .flat_map(|(j, (word, h))| {
                        offsets(word.refresh(h)).map(move |bit| start + WIDTH * j + bit)
                    });
                speeds(state, gravity, dry_depth, cells)
                    .map(|pair| *slot = pair)
                    .err()
            });
        if let Some(error) = error {
            return Err(error);
        }
        for &[bx, by] in &active.maxima {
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
    Ok([ax, ay])
}

/// No finite CFL limit is needed when every depth is exactly zero.
pub(super) fn cfl_limit(
    grid: &Grid,
    cfl: Real,
    [ax, ay]: [Real; 2],
) -> Result<Option<Real>, String> {
    if ax == 0.0 && ay == 0.0 {
        return Ok(None);
    }
    let dt = cfl / (ax / grid.dx + ay / grid.dy);
    if !dt.is_finite() || dt <= 0.0 {
        return Err(format!("invalid CFL step {dt} (ax={ax}, ay={ay})"));
    }
    Ok(Some(dt))
}

/// Step of the first order. No speed is slower than the fastest waves, which must cross
/// at most half a cell in each direction, or they grow above sloping beds (model §5.6).
/// Square cells always obey.
pub(super) fn first_order_limit(
    grid: &Grid,
    cfl: Real,
    [ax, ay]: [Real; 2],
) -> Result<Option<Real>, String> {
    let limit = cfl_limit(grid, cfl, [ax, ay])?;
    let waves = 2.0 * (ax.min(ay) / grid.dx.min(grid.dy));
    Ok(limit.map(|dt| {
        if waves > ax / grid.dx + ay / grid.dy {
            cfl / waves
        } else {
            dt
        }
    }))
}

pub(super) fn step_ratios(grid: &Grid, dt: Real) -> Result<[Real; 2], String> {
    let cx = dt / grid.dx;
    let cy = dt / grid.dy;
    if !cx.is_finite() || !cy.is_finite() || cx == 0.0 || cy == 0.0 {
        return Err(format!(
            "unrepresentable step ratios dt/dx={cx}, dt/dy={cy}"
        ));
    }
    Ok([cx, cy])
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

/// Fill `next`. False if damped water would go too far, see [`within`].
pub(super) fn advance(
    grid: &Grid,
    old: &State,
    next: &mut State,
    x: &Sweep,
    y: &Sweep,
    dt: Real,
    damping: Option<&[Real]>,
) -> Result<bool, String> {
    let dry_depth = grid.dry_depth;
    let ratios = step_ratios(grid, dt)?;
    let [cx, cy] = ratios;
    let far = AtomicBool::new(false);
    // A repeated stencil has bit-identical old state and both pairs
    // of face inputs. Its outflow, dry check and update are identical too.
    let predict = |i, east_west, north_south| -> Result<Cell, String> {
        let a = x.balance(east_west);
        let b = y.balance(north_south);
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
    if let Some(active) = &grid.active
        && grid.repeated.is_none()
    {
        let chunks = (
            next.h.par_chunks_mut(grid.nx),
            next.qx.par_chunks_mut(grid.nx),
            next.qy.par_chunks_mut(grid.nx),
        );
        let error = chunks
            .into_par_iter()
            .with_min_len(3)
            .enumerate()
            .find_map_first(|(row, (h, x, y))| {
                for j in active.cells(row, grid) {
                    let i = row * grid.nx + j;
                    let mut cell = match predict(i, [i + row, i + row + 1], [i, i + grid.nx]) {
                        Ok(cell) => cell.project(dry_depth),
                        Err(error) => return Some(error),
                    };
                    if let Some(n) = damping {
                        (cell.qx, cell.qy) = friction::update(cell, dt, grid.gravity, n[i]);
                    }
                    if too_far(cell, ratios) {
                        far.store(true, Relaxed);
                    }
                    (h[j], x[j], y[j]) = (cell.h, cell.qx, cell.qy);
                }
                None
            });
        if let Some(error) = error {
            return Err(error);
        }
    } else {
        for i in grid.representative_blocks().flatten() {
            let cell = predict(i, grid.faces(i, Axis::X), grid.faces(i, Axis::Y))?;
            next.set(i, cell, dry_depth);
        }
    }
    Ok(!far.into_inner())
}

/// Water at the end of the step would cross more than a cell in that time. Its
/// waves at the start do not show how fast a slope will make it.
fn too_far(cell: Cell, [cx, cy]: [Real; 2]) -> bool {
    cx * cell.qx.abs() + cy * cell.qy.abs() > cell.h
}

pub(super) fn within(grid: &Grid, next: &State, dt: Real) -> Result<bool, String> {
    let ratios = step_ratios(grid, dt)?;
    Ok(!grid
        .representative_blocks()
        .flatten()
        .any(|i| too_far(next.cell(i), ratios)))
}

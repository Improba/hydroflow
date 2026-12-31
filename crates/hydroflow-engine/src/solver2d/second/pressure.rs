//! The pressure step (sheet §2). A bed pressure q, linear in height,
//! enforces h div(u)/2 - u.grad(b) + w = 0 and pushes back with the
//! transpose of that constraint.

use super::{
    super::state::Grid,
    flow::Row,
    geometry::{bed_slope, corners, kinematic, neighbours},
    parallel::Team,
    region::{BROKEN, NONE, Region},
    solve::Stencil,
};
use crate::Real;

/// Share of the step pushed by the new pressure. One half is second order but
/// rings when the region moves. This value damps the ringing by 0.8 per step.
const NEW: Real = 0.55;
/// One pressure per column makes waves too fast. This inertia keeps their
/// frequency within 1.3% of Airy waves up to k h = 2, instead of 2.8%.
const INERTIA: Real = 1.127;

/// Force of the four corner pressures on one cell. Corners are south-west,
/// south-east, north-west, north-east.
#[derive(Clone, Copy, Default)]
struct Push {
    x: [Real; 4],
    y: [Real; 4],
    lightness: Real,
    /// The mean gradient cannot see a checkerboard. This penalty of order dx² can.
    checker: Real,
}

/// Mean depth of the cells around a corner.
fn corner_depth(grid: &Grid, rows: &[Row], k: usize) -> Real {
    let (i, j) = (k % (grid.nx + 1), k / (grid.nx + 1));
    let (mut sum, mut count) = (0.0, 0.0);
    for jj in j.saturating_sub(1)..=j.min(grid.ny - 1) {
        for ii in i.saturating_sub(1)..=i.min(grid.nx - 1) {
            sum += rows[jj * grid.nx + ii][0];
            count += 1.0;
        }
    }
    sum / count
}

fn push(grid: &Grid, rows: &[Row], c: usize) -> Push {
    let n = neighbours(grid, c);
    let slopes = bed_slope(grid, c, &n);
    let depth = corners(grid.nx, c).map(|k| corner_depth(grid, rows, k));
    let h = rows[c][0];
    let mut out = Push {
        lightness: 1.0 / h,
        ..Push::default()
    };
    let mut scale = 0.0;
    if grid.nx > 1 {
        let bed = 0.25 * slopes[0];
        let r = 0.25 / grid.dx;
        out.x = [-r, r, -r, r];
        for (x, depth) in out.x.iter_mut().zip(depth) {
            *x = *x * depth + bed;
        }
        scale += 0.5 * r * r;
    }
    if grid.ny > 1 {
        let bed = 0.25 * slopes[1];
        let r = 0.25 / grid.dy;
        out.y = [-r, -r, r, r];
        for (y, depth) in out.y.iter_mut().zip(depth) {
            *y = *y * depth + bed;
        }
        scale += 0.5 * r * r;
    }
    if grid.nx > 1 && grid.ny > 1 {
        out.checker = 0.25 * scale * h;
    }
    out
}

impl Region {
    /// Push with the rest of the last pressure, on the geometry it acted on.
    /// Returns the share of the step left to the new one, by active corner.
    /// It is one for a corner that has just become active or is fading.
    pub fn push_last(&self, grid: &Grid, old: &[Row], rows: &mut [Row], dt: Real) -> Vec<Real> {
        let part: Vec<Real> = self
            .corner
            .iter()
            .zip(&self.fade)
            .map(|(&k, &fade)| {
                if self.last[k as usize].is_some() && fade == 1.0 {
                    NEW
                } else {
                    1.0
                }
            })
            .collect();
        for &c in &self.list {
            let c = c as usize;
            if old[c][0] <= grid.dry_depth || rows[c][0] <= grid.dry_depth {
                continue;
            }
            let force = push(grid, old, c);
            for (i, k) in corners(grid.nx, c).into_iter().enumerate() {
                let n = self.node[k];
                if n == NONE || part[n as usize] == 1.0 {
                    continue;
                }
                let v = (1.0 - NEW) * dt * self.last[k].unwrap_or(0.0);
                rows[c][1] -= force.x[i] * v;
                rows[c][2] -= force.y[i] * v;
                rows[c][3] += 0.25 * v / INERTIA;
            }
        }
        part
    }

    /// Enforce the constraint. The optional shares scale the first guess,
    /// and the stored pressure is that of the end of the step.
    pub fn project(
        &mut self,
        grid: &Grid,
        rows: &mut [Row],
        dt: Real,
        part: Option<&[Real]>,
        team: Team,
    ) -> Result<(), String> {
        for &c in &self.broken {
            rows[c as usize][3] = 0.0;
        }
        for c in self.near.iter().map(|&c| c as usize) {
            if self.flags[c] & BROKEN == 0 && self.slot[c] == NONE {
                // No equation here for the vertical velocity.
                rows[c][3] = rows[c][0] * kinematic(grid, rows, c);
            }
        }
        let share = |n: usize| part.map_or(1.0, |part| part[n]);
        let mut q: Vec<Real> = self
            .corner
            .iter()
            .enumerate()
            .map(|(n, &k)| self.guess[k as usize] * share(n))
            .collect();
        if !q.is_empty() {
            let pushes = self.assemble(grid, rows, dt, team);
            self.work.solve(&mut q, team)?;
            for (&c, force) in self.list.iter().zip(&pushes) {
                let c = c as usize;
                for (i, k) in corners(grid.nx, c).into_iter().enumerate() {
                    if self.node[k] == NONE {
                        continue;
                    }
                    let v = dt * q[self.node[k] as usize];
                    rows[c][1] -= force.x[i] * v;
                    rows[c][2] -= force.y[i] * v;
                    rows[c][3] += 0.25 * v / INERTIA;
                }
            }
        }
        for &k in &self.guessed {
            self.guess[k as usize] = 0.0;
        }
        self.guessed.clone_from(&self.corner);
        for (n, &k) in self.corner.iter().enumerate() {
            self.guess[k as usize] = q[n] / share(n);
        }
        if part.is_some() {
            for &k in &self.pressed {
                self.last[k as usize] = None;
            }
            self.pressed.clone_from(&self.corner);
            for &k in &self.pressed {
                self.last[k as usize] = Some(self.guess[k as usize]);
            }
        }
        Ok(())
    }

    fn assemble(&mut self, grid: &Grid, rows: &[Row], dt: Real, team: Team) -> Vec<Push> {
        let width = grid.nx + 1;
        let mut pushes = vec![Push::default(); self.list.len()];
        let list = &self.list;
        team.blocks(&mut pushes, |start, out| {
            for (out, &c) in out.iter_mut().zip(&list[start..]) {
                *out = push(grid, rows, c as usize);
            }
        });
        let count = self.corner.len();
        let (slot, node, corner, fade) = (&self.slot, &self.node, &self.corner, &self.fade);
        let work = &mut self.work;
        work.rows.resize(count, Stencil::default());
        work.right.resize(count, 0.0);
        work.inverse.resize(count, 0.0);
        // The cells around a corner, with its place in each of them.
        let around = |k: usize| {
            let (i, j) = (k % width, k / width);
            (0..4).filter_map(move |p| {
                let (x, y) = (i + 1 - p % 2, j + 1 - p / 2);
                (x >= 1 && y >= 1 && x < width && y <= grid.ny)
                    .then(|| ((y - 1) * grid.nx + x - 1, p))
            })
        };
        team.blocks(&mut work.rows, |start, out| {
            for (out, &k) in out.iter_mut().zip(&corner[start..]) {
                *out = Stencil::default();
                for (c, p) in around(k as usize) {
                    let force = &pushes[slot[c] as usize];
                    let light = force.lightness;
                    for (o, other) in corners(grid.nx, c).into_iter().enumerate() {
                        if node[other] == NONE {
                            continue;
                        }
                        // Offset of the other corner from this one, by axis.
                        let place = 4 + (o % 2) + 3 * (o / 2) - (p % 2) - 3 * (p / 2);
                        let sign = if (o % 3 == 0) == (p % 3 == 0) {
                            1.0
                        } else {
                            -1.0
                        };
                        out.at[place] = node[other];
                        out.weight[place] += light
                            * (force.x[p] * force.x[o]
                                + force.y[p] * force.y[o]
                                + 0.0625 / INERTIA)
                            + sign * force.checker;
                    }
                }
            }
        });
        let stencils = &mut work.rows;
        // Fading adds a positive diagonal: the pressure shrinks and energy only falls.
        team.blocks(stencils, |start, out| {
            for (out, fade) in out.iter_mut().zip(&fade[start..]) {
                out.weight[4] /= fade;
            }
        });
        let stencils = &work.rows;
        team.blocks(&mut work.inverse, |start, out| {
            for (out, row) in out.iter_mut().zip(&stencils[start..]) {
                *out = 1.0 / row.weight[4];
            }
        });
        team.blocks(&mut work.right, |start, out| {
            for (out, &k) in out.iter_mut().zip(&corner[start..]) {
                *out = around(k as usize)
                    .map(|(c, p)| {
                        let (force, m) = (&pushes[slot[c] as usize], &rows[c]);
                        (force.x[p] * m[1] + force.y[p] * m[2] - 0.25 * m[3]) * force.lightness / dt
                    })
                    .sum();
            }
        });
        pushes
    }
}

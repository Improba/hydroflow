//! The pressure step (sheet §2). A bed pressure q, linear in height,
//! enforces h div(u)/2 - u.grad(b) + w = 0 and pushes back with the
//! transpose of that constraint.
//!
//! Fields by corner, and forces by cell, lie on the padded grid of `geometry`.

use std::ops::Range;

use super::{
    super::state::Grid,
    assemble::{Push, Scale, Scratch, corner_depth, corners, touched},
    flow::Row,
    geometry::{kinematic, place, width},
    mask::{Mask, runs},
    parallel::{Team, split},
    region::{Region, Water, smooth},
    solve::Work,
};
use crate::Real;

/// Share of the step pushed by the new pressure. One half is second order but
/// rings when the region moves. This value damps the ringing by 0.8 per step.
const NEW: Real = 0.55;
/// One pressure per column makes waves too fast. This inertia keeps their
/// frequency within 1.3% of Airy waves up to k h = 2, instead of 2.8%.
pub(super) const INERTIA: Real = 1.127;
/// Fewest enriched cells worth a worker of their own.
const GRAIN: usize = 500;

/// Everything that belongs to corners.
#[derive(Default)]
pub(super) struct Pressure {
    /// First guess for the next solve and pressure of the last step.
    pub guess: Vec<Real>,
    last: Vec<Real>,
    /// Corners of the last solve, the only ones with a first guess, and those
    /// where the pressure of the last step acted.
    guessed: Mask,
    pressed: Mask,
    /// Share of the pressure kept in thin water.
    pub fade: Vec<Real>,
    /// Mean depth of the cells around.
    pub depth: Vec<Real>,
    /// By cell of the grid, vertical momentum where no pressure acts.
    pub free: Vec<Real>,
    pub work: Work,
    pub scratch: Vec<Scratch>,
}

impl Pressure {
    pub fn new(grid: &Grid) -> Self {
        let rows = grid.ny + 3;
        let field = || vec![0.0; width(grid) * rows];
        let corners = || Mask::new(grid.nx + 1, grid.ny + 1);
        Self {
            guess: field(),
            last: field(),
            guessed: corners(),
            pressed: corners(),
            fade: field(),
            depth: field(),
            free: vec![0.0; grid.nx * grid.ny],
            work: Work::default(),
            scratch: vec![],
        }
    }

    /// Continue from the saved pressure of each corner and where it acted.
    pub fn load(&mut self, grid: &Grid, pressure: &[Real], corners: &[u8]) {
        let n = grid.nx + 1;
        for (at, &q) in pressure.iter().enumerate() {
            let k = place(grid, at % n, at / n);
            (self.guess[k], self.last[k]) = (q, q);
        }
        self.pressed = Mask::from_fn(n, grid.ny + 1, |at| corners[at] != 0);
        self.guessed = self.pressed.clone();
    }

    /// Go back to the first guess of the accepted state.
    pub fn forget(&mut self, grid: &Grid) {
        for (mask, source) in [(&self.guessed, None), (&self.pressed, Some(&self.last))] {
            for j in 0..=grid.ny {
                for i in mask.runs(j).flatten() {
                    let k = place(grid, i, j);
                    self.guess[k] = source.map_or(0.0, |last| last[k]);
                }
            }
        }
        self.guessed.clone_from(&self.pressed);
    }

    pub fn save(&self, grid: &Grid) -> (Vec<Real>, Vec<u8>) {
        let corners = (0..=grid.ny).flat_map(|j| (0..=grid.nx).map(move |i| place(grid, i, j)));
        let pressure = corners.map(|k| self.guess[k]).collect();
        (pressure, self.pressed.flags().map(u8::from).collect())
    }

    /// Share of the step left to the new pressure. It is one for a corner that has
    /// just become active or is fading.
    #[inline(always)]
    pub fn share(&self, i: usize, j: usize, k: usize) -> Real {
        if self.fade[k] == 1.0 && self.pressed.has(i, j) {
            NEW
        } else {
            1.0
        }
    }
}

impl Region {
    /// Find how much of the pressure each corner keeps with this water.
    pub fn weaken(&mut self, grid: &Grid, water: &Water, team: Team) {
        let (nx, ny, wide) = (grid.nx, grid.ny, width(grid));
        let (corners, depths) = (&self.corners, self.fade_depth);
        let bands = team.bands(ny + 1, 4 * GRAIN, |j| corners.load(j));
        let fade = split(&mut self.pressure.fade[wide..], wide, &bands);
        let tasks = bands.iter().cloned().zip(fade).collect();
        team.run(tasks, |(band, fade)| {
            for (j, fade) in band.zip(fade.chunks_mut(wide)) {
                let row = |j: usize| &water.rows[j * nx..(j + 1) * nx];
                let (south, north) = (row(j.max(1) - 1), row(j.min(ny - 1)));
                for i in corners.runs(j).flatten() {
                    let (west, east) = (i.max(1) - 1, i.min(nx - 1));
                    let low = (south[west][0].min(south[east][0]))
                        .min(north[west][0].min(north[east][0]));
                    fade[i + 1] = smooth(low, depths).max(1e-6);
                }
            }
        });
    }

    /// Push a row of cells with the rest of the last pressure, on the geometry it
    /// acted on.
    pub fn push_last(&self, grid: &Grid, old: &[Row], j: usize, rows: &mut [Row], dt: Real) {
        let (scale, wide, p) = (Scale::new(grid), width(grid), &self.pressure);
        for i in self.cells.runs(j).flatten() {
            let c = j * grid.nx + i;
            if old[c][0] <= grid.dry_depth || rows[i][0] <= grid.dry_depth {
                continue;
            }
            let around = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)];
            let depth = around.map(|(i, j)| corner_depth(grid, old, i, j));
            let force = scale.push(self.slopes[c], depth);
            for (at, (x, y)) in around.into_iter().enumerate() {
                let k = place(grid, i, j) + at % 2 + at / 2 * wide;
                if self.corners.has(x, y) && p.share(x, y, k) != 1.0 {
                    Impulse::new((1.0 - NEW) * dt * p.last[k]).act(&mut rows[i], &force, at);
                }
            }
        }
    }

    /// Enforce the constraint. At the end of a step the last pressure has already
    /// pushed for its share, and the new one is stored.
    pub fn project(
        &mut self,
        grid: &Grid,
        rows: &mut [Row],
        dt: Real,
        end: bool,
        team: Team,
    ) -> Result<(), String> {
        let count = self.pressure.work.number(&self.corners, team);
        // The cells around count too: they need a vertical velocity.
        let bands = team.bands(grid.ny + 1, GRAIN, |j| {
            if j < grid.ny { self.near.load(j) } else { 0 }
        });
        self.assemble(grid, rows, dt, end, &bands, team);
        if count > 0 {
            self.pressure.work.solve(team)?;
        }
        self.push(grid, rows, dt, end, &bands, team);
        self.pressure.guessed.clone_from(&self.corners);
        if end {
            self.pressure.pressed.clone_from(&self.corners);
        }
        Ok(())
    }

    /// Cells that follow the pressure but have no equation for their vertical
    /// velocity take that of the bed and surface.
    pub fn release(&self, grid: &Grid, rows: &[Row], j: usize, free: &mut [Real]) {
        for i in self.free(j).flatten() {
            free[i] = rows[j * grid.nx + i][0] * kinematic(grid, &self.slopes, rows, i, j);
        }
    }

    fn free(&self, j: usize) -> impl Iterator<Item = Range<usize>> {
        let (near, cells, broken) = (self.near.row(j), self.cells.row(j), self.broken.row(j));
        runs(near.len(), move |w| near[w] & !cells[w] & !broken[w])
    }

    /// Push the water with the pressure and keep it for the next steps.
    fn push(
        &mut self,
        grid: &Grid,
        rows: &mut [Row],
        dt: Real,
        end: bool,
        bands: &[Range<usize>],
        team: Team,
    ) {
        let (nx, wide, scale) = (grid.nx, width(grid), Scale::new(grid));
        let mut guess = std::mem::take(&mut self.pressure.guess);
        let mut last = std::mem::take(&mut self.pressure.last);
        let mut scratch = std::mem::take(&mut self.pressure.scratch);
        let (this, p) = (&*self, &self.pressure);
        let tasks = bands
            .iter()
            .cloned()
            .zip(&mut scratch)
            .zip(split(rows, nx, bands))
            .zip(split(&mut guess[wide..], wide, bands))
            .zip(split(&mut last[wide..], wide, bands))
            .collect();
        // Impulses at the corners of a row.
        let impulses = |j: usize, out: &mut [Impulse]| {
            for run in touched(&this.cells, j) {
                out[run.start + 1..run.end + 1].fill(Impulse::default());
            }
            let q = &p.work.pressure[p.work.corners[j]..];
            for (i, q) in this.corners.runs(j).flatten().zip(q) {
                out[i + 1] = Impulse::new(dt * q);
            }
        };
        team.run(tasks, |((((band, scratch), rows), guess), last)| {
            let kept = guess.chunks_mut(wide).zip(last.chunks_mut(wide));
            for (j, (guess, last)) in band.clone().zip(kept) {
                for run in p.guessed.runs(j) {
                    guess[run.start + 1..run.end + 1].fill(0.0);
                }
                let q = &p.work.pressure[p.work.corners[j]..];
                for (i, q) in this.corners.runs(j).flatten().zip(q) {
                    let share = if end {
                        p.share(i, j, place(grid, i, j))
                    } else {
                        1.0
                    };
                    guess[i + 1] = q / share;
                    if end {
                        last[i + 1] = guess[i + 1];
                    }
                }
            }
            impulses(band.start, &mut scratch.impulses[1]);
            for (j, rows) in band.zip(rows.chunks_mut(nx)) {
                scratch.impulses.swap(0, 1);
                impulses(j + 1, &mut scratch.impulses[1]);
                for i in this.broken.runs(j).flatten() {
                    rows[i][3] = 0.0;
                }
                for i in this.free(j).flatten() {
                    rows[i][3] = p.free[j * nx + i];
                }
                let [south, north] = &scratch.impulses;
                for run in this.cells.runs(j) {
                    for i in run {
                        let depth = corners(&p.depth, place(grid, i, j), wide);
                        let force = scale.push(this.slopes[j * nx + i], depth);
                        let around = [&south[i + 1], &south[i + 2], &north[i + 1], &north[i + 2]];
                        for (at, impulse) in around.into_iter().enumerate() {
                            impulse.act(&mut rows[i], &force, at);
                        }
                    }
                }
            }
        });
        let p = &mut self.pressure;
        (p.guess, p.last, p.scratch) = (guess, last, scratch);
    }
}

/// Pressure of a corner over a time, with the vertical momentum it gives.
#[derive(Clone, Copy, Default)]
pub(super) struct Impulse {
    value: Real,
    lift: Real,
    on: bool,
}

impl Impulse {
    fn new(value: Real) -> Self {
        Self {
            value,
            lift: 0.25 * value / INERTIA,
            on: true,
        }
    }

    #[inline(always)]
    fn act(&self, row: &mut Row, force: &Push, corner: usize) {
        if self.on {
            row[1] -= force.x[corner] * self.value;
            row[2] -= force.y[corner] * self.value;
            row[3] += self.lift;
        }
    }
}

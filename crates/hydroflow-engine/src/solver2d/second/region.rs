//! Where to enrich (sheet §3): the adaptive rule, breaking fronts and thin water.

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy};

use super::{
    super::state::{Axis, Grid},
    edges::bed_slope,
    flow::Row,
    geometry::{kinematic, neighbours},
    growth::grow,
    mask::{Mask, down, has, runs, set},
    parallel::{Team, split},
    pressure::Pressure,
};
use crate::Real;

/// Smit, Zijlema and Stelling (2013), hydrostatic front approximation: a cell
/// turns hydrostatic when d(eta)/dt > ONSET sqrt(g h), or > SPREAD sqrt(g h)
/// beside such a cell, and returns when d(eta)/dt < 0. These are their values.
const ONSET: Real = 0.6;
const SPREAD: Real = 0.3;
/// Steps between two choices of the region.
const INTERVAL: u8 = 5;
/// Width kept around detected cells, in depths and at least in cells.
const MARGIN: Real = 3.0;
/// Enriched water returns to shallow water below this share of the threshold,
/// so that a wave close to the threshold does not switch at every choice.
const KEEP: Real = 0.5;
/// Fewest cells worth a worker of their own.
const GRAIN: usize = 1000;

/// Flags of a saved cell.
pub(super) const ON: u8 = 1;
const NEAR: u8 = 2;
const BROKEN: u8 = 4;

/// Everything the next step needs beyond depth and discharge.
#[derive(Clone, Debug, PartialEq)]
pub struct EnrichedState {
    /// Depth times mean vertical velocity, by cell, in m²/s.
    pub vertical: Vec<Real>,
    /// Vertical velocity at the last choice of the region, by cell, in m/s.
    pub reference: Vec<Real>,
    /// Bed pressure over density at the end of the last step, by cell corner, in m²/s².
    pub pressure: Vec<Real>,
    /// Sum by cell of 1 when enriched, 2 when vertical momentum is carried and 4 at a breaking front.
    pub cells: Vec<u8>,
    /// One at each corner where the pressure acted, otherwise zero.
    pub corners: Vec<u8>,
    /// Time since the last choice of the region, in seconds.
    pub clock: Real,
    /// Steps since the last choice of the region.
    pub phase: u8,
}

impl EnrichedState {
    pub(in super::super) fn check(&self, study: &HydraulicStudy) -> Result<(), String> {
        let cells = study.bed.len();
        let corners = (study.nx + 1) * (study.ny + 1);
        let sizes = [self.vertical.len(), self.reference.len(), self.cells.len()];
        if sizes != [cells; 3] || [self.pressure.len(), self.corners.len()] != [corners; 2] {
            return Err("restart enrichment has the wrong size".into());
        }
        if [&self.vertical, &self.reference, &self.pressure]
            .into_iter()
            .flatten()
            .any(|v| !v.is_finite())
            || self.cells.iter().any(|&f| f > ON | NEAR | BROKEN)
            || self.corners.iter().any(|&f| f > 1)
            || !self.clock.is_finite()
            || self.clock < 0.0
            || self.phase > INTERVAL
        {
            return Err("invalid restart enrichment".into());
        }
        Ok(())
    }
}

/// Accepted or provisional water, with the cells that hold some and those deep
/// enough to carry pressure. Dry cells are zero throughout.
pub(super) struct Water {
    pub rows: Vec<Row>,
    pub wet: Mask,
    pub deep: Mask,
}

pub(super) struct Region {
    threshold: Real,
    /// Corners fade between these depths and carry no pressure below the first.
    pub fade_depth: (Real, Real),
    /// Corners on an open side stay hydrostatic, and all those of a cell beside a
    /// free side: water can come back there, and pressure would feed on it.
    closed: Mask,
    /// Cells chosen by the rule, and cells at breaking fronts.
    pub on: Mask,
    pub broken: Mask,
    /// Corners that carry pressure and the cells around them.
    pub corners: Mask,
    pub cells: Mask,
    /// Number of these cells.
    pub count: usize,
    /// Cells that carry vertical momentum, and those that joined them at the
    /// last numbering.
    pub near: Mask,
    fresh: Mask,
    /// Slope of the bed in each cell.
    pub slopes: Vec<[Real; 2]>,
    /// Vertical velocity at the last choice.
    reference: Vec<Real>,
    /// Buffers of the next choice: another reference, and reaches that are negative
    /// outside the chosen cells. Then where both references can differ from zero.
    spare: Vec<Real>,
    reach: Vec<Real>,
    moving: [Mask; 2],
    clock: Real,
    phase: u8,
    pub pressure: Pressure,
}

impl Region {
    /// Start from the kinematic vertical velocity. All deep water is enriched
    /// until the first rates of change are known.
    pub fn new(
        grid: &Grid,
        threshold: Real,
        thin: Real,
        water: &mut Water,
        saved: Option<&EnrichedState>,
    ) -> Self {
        let (nx, ny) = (grid.nx, grid.ny);
        // Dry cells carry no momentum, so no pressure may act on them.
        let least = thin.max(grid.dry_depth);
        let open = |axis, high, c| !matches!(grid.boundary(axis, high, c), Boundary::Wall);
        let out = |axis, high, c| matches!(grid.boundary(axis, high, c), Boundary::Outflow);
        let free = |c, i, j| {
            (i == 0 && out(Axis::X, false, c))
                || (i == nx - 1 && out(Axis::X, true, c))
                || (j == 0 && out(Axis::Y, false, c))
                || (j == ny - 1 && out(Axis::Y, true, c))
        };
        let closed = Mask::from_fn(nx + 1, ny + 1, |k| {
            let (i, j) = (k % (nx + 1), k / (nx + 1));
            let (x, y) = ([i.max(1) - 1, i.min(nx - 1)], [j.max(1) - 1, j.min(ny - 1)]);
            let at_x = |high, i: usize| y.iter().any(|j| open(Axis::X, high, j * nx + i));
            let at_y = |high, j: usize| x.iter().any(|i| open(Axis::Y, high, j * nx + i));
            (i == 0 && at_x(false, 0))
                || (i == nx && at_x(true, nx - 1))
                || (j == 0 && at_y(false, 0))
                || (j == ny && at_y(true, ny - 1))
                || y.iter().any(|j| x.iter().any(|i| free(j * nx + i, *i, *j)))
        });
        let slopes = (0..nx * ny).map(|c| bed_slope(grid, c)).collect();
        let empty = || Mask::new(nx, ny);
        let mut region = Self {
            threshold,
            fade_depth: (least, 10.0 * least),
            closed,
            on: empty(),
            broken: empty(),
            corners: Mask::new(nx + 1, ny + 1),
            cells: empty(),
            count: 0,
            near: empty(),
            fresh: empty(),
            slopes,
            reference: vec![],
            spare: vec![0.0; nx * ny],
            reach: vec![-1.0; nx * ny],
            moving: [empty(), empty()],
            clock: 0.0,
            phase: 0,
            pressure: Pressure::new(grid),
        };
        region.measure(grid, water);
        if let Some(saved) = saved {
            let having = |bit: u8| Mask::from_fn(nx, ny, |c| saved.cells[c] & bit != 0);
            (region.on, region.near, region.broken) = (having(ON), having(NEAR), having(BROKEN));
            region.reference.clone_from(&saved.reference);
            region.pressure.load(grid, &saved.pressure, &saved.corners);
            (region.clock, region.phase) = (saved.clock, saved.phase);
            region.corners = Mask::from_fn(nx + 1, ny + 1, |k| saved.corners[k] != 0);
            region.surround();
            if saved.phase == 0 && saved.clock == 0.0 {
                // No step has solved for a pressure yet.
                region.find(grid, water);
            }
            for (row, &w) in water.rows.iter_mut().zip(&saved.vertical) {
                row[3] = w;
            }
        } else {
            region.reference = (0..nx * ny)
                .map(|c| kinematic(grid, &region.slopes, &water.rows, c % nx, c / nx))
                .collect();
            region.on.fill(|_| |_| u64::MAX);
            region.number(grid, water);
        }
        region.moving[0] = Mask::from_fn(nx, ny, |c| region.reference[c] != 0.0);
        region
    }

    /// Mark the deep cells of a state that no step has made.
    fn measure(&self, grid: &Grid, water: &mut Water) {
        let least = self.fade_depth.0;
        water.deep = Mask::from_fn(grid.nx, grid.ny, |c| water.rows[c][0] > least);
    }

    pub fn save(&self, grid: &Grid, rows: &[Row]) -> EnrichedState {
        let flags = self
            .on
            .flags()
            .zip(self.near.flags())
            .zip(self.broken.flags());
        let (pressure, corners) = self.pressure.save(grid);
        EnrichedState {
            vertical: rows.iter().map(|r| r[3]).collect(),
            reference: self.reference.clone(),
            pressure,
            cells: flags
                .map(|((on, near), broken)| {
                    ON * u8::from(on) + NEAR * u8::from(near) + BROKEN * u8::from(broken)
                })
                .collect(),
            corners,
            clock: self.clock,
            phase: self.phase,
        }
    }

    /// Choose again when due, then follow the shore and the breaking fronts.
    pub fn begin(&mut self, grid: &Grid, water: &mut Water, team: Team) {
        if self.phase == INTERVAL {
            self.phase = 0;
            if self.threshold > 0.0 {
                self.choose(grid, water, team);
            }
            self.clock = 0.0;
        }
        self.number(grid, water);
    }

    /// Enrich where the neglected pressure over g h exceeds the threshold.
    fn choose(&mut self, grid: &Grid, water: &Water, team: Team) {
        let (nx, clock, rows) = (grid.nx, self.clock, &water.rows);
        let bands = team.bands(grid.ny, GRAIN, |j| water.wet.load(j));
        let mut speed = std::mem::take(&mut self.spare);
        let before = &self.moving[1];
        let tasks = bands.iter().cloned().zip(split(&mut speed, nx, &bands));
        team.run(tasks.collect(), |(band, out)| {
            for (j, out) in band.zip(out.chunks_mut(nx)) {
                for run in before.runs(j) {
                    out[run].fill(0.0);
                }
                for i in water.wet.runs(j).flatten() {
                    out[i] = kinematic(grid, &self.slopes, rows, i, j);
                }
            }
        });
        let old = &self.reference;
        // Distance still covered around each detected cell, or negative.
        let mut reach = std::mem::take(&mut self.reach);
        for j in 0..grid.ny {
            for run in self.on.runs(j) {
                reach[j * nx + run.start..j * nx + run.end].fill(-1.0);
            }
        }
        let mut found = Mask::new(nx, grid.ny);
        let least = MARGIN * grid.dx.max(grid.dy);
        let words = found.width;
        let tasks = bands
            .iter()
            .cloned()
            .zip(split(&mut reach, nx, &bands))
            .zip(split(&mut found.words, words, &bands));
        team.run(tasks.collect(), |((band, out), found)| {
            let lines = out.chunks_mut(nx).zip(found.chunks_mut(words));
            for (j, (out, found)) in band.zip(lines) {
                for i in water.deep.runs(j).flatten() {
                    let c = j * nx + i;
                    let [h, qx, qy, _] = rows[c];
                    let n = neighbours(grid, i, j).map(|o| {
                        if rows[o][0] > grid.dry_depth {
                            speed[o]
                        } else {
                            speed[c]
                        }
                    });
                    let carried = (qx * (n[1] - n[0]) * 0.5 / grid.dx
                        + qy * (n[3] - n[2]) * 0.5 / grid.dy)
                        / h;
                    let rise = ((speed[c] - old[c]) / clock + carried).abs();
                    let share = if self.on.has(i, j) { KEEP } else { 1.0 };
                    if rise > share * self.threshold * grid.gravity {
                        out[i] = (MARGIN * h).max(least);
                        set(found, i);
                    }
                }
            }
        });
        grow(&mut reach, &mut found, grid);
        self.on = found;
        self.reach = reach;
        self.spare = std::mem::replace(&mut self.reference, speed);
        self.moving.swap(0, 1);
        self.moving[0].clone_from(&water.wet);
    }

    /// Whether no water under pressure crosses more than a cell in a step.
    pub fn within(&self, grid: &Grid, rows: &[Row], dt: Real) -> bool {
        (0..grid.ny).all(|j| {
            self.cells.runs(j).flatten().all(|i| {
                let [h, qx, qy, _] = rows[j * grid.nx + i];
                dt * (qx.abs() / grid.dx + qy.abs() / grid.dy) <= h
            })
        })
    }

    /// Find the corners that carry pressure and the cells around them.
    pub fn number(&mut self, grid: &Grid, water: &mut Water) {
        self.find(grid, water);
        self.follow(grid, water);
    }

    fn find(&mut self, grid: &Grid, water: &Water) {
        let ny = grid.ny;
        // Each corner needs all its cells enriched, unbroken and deep enough.
        // Those missing beyond a side do not count.
        let (on, broken, deep) = (&self.on, &self.broken, &water.deep);
        let mut good = std::mem::take(&mut self.fresh);
        good.fill(|j| {
            let (on, broken, deep) = (on.row(j), broken.row(j), deep.row(j));
            move |w| on[w] & !broken[w] & deep[w]
        });
        let last = (grid.nx / 64, 1_u64 << (grid.nx % 64));
        let closed = &self.closed;
        self.corners.fill(|j| {
            let (south, north) = (good.row(j.max(1) - 1), good.row(j.min(ny - 1)));
            let closed = closed.row(j);
            let both = |w: usize| match (south.get(w), north.get(w)) {
                (Some(a), Some(b)) => a & b,
                _ => 0,
            };
            move |w| {
                let east = both(w) | if w == last.0 { last.1 } else { 0 };
                let west = both(w) << 1 | if w > 0 { both(w - 1) >> 63 } else { 1 };
                east & west & !closed[w]
            }
        });
        self.surround();
        self.fresh = good;
    }

    /// Find the cells around the corners that carry pressure.
    fn surround(&mut self) {
        let corners = &self.corners;
        self.cells.fill(|j| {
            let (south, north) = (corners.row(j), corners.row(j + 1));
            move |w| south[w] | north[w] | down(south, w) | down(north, w)
        });
        self.count = self.cells.count();
    }

    /// Vertical momentum is carried in enriched cells and two cells around.
    fn follow(&mut self, grid: &Grid, water: &mut Water) {
        let mut near = std::mem::take(&mut self.fresh);
        let mut middle = Mask::new(grid.nx, grid.ny);
        middle.spread(&self.cells);
        near.spread(&middle);
        let before = std::mem::replace(&mut self.near, near);
        let near = &self.near;
        middle.fill(|j| {
            let (near, before) = (near.row(j), before.row(j));
            move |w| near[w] & !before[w]
        });
        self.fresh = middle;
        // Not tracked until now: start from the motion of the bed and surface.
        self.seed(grid, &mut water.rows);
        for j in 0..grid.ny {
            let (old, new) = (before.row(j), self.near.row(j));
            for i in runs(old.len(), |w| old[w] & !new[w]).flatten() {
                water.rows[j * grid.nx + i][3] = 0.0;
            }
        }
    }

    /// Kinematic vertical momentum. The surface moves twice as fast as the mean, and
    /// no faster than at the onset of breaking, or joining cells would add energy.
    pub fn lift(&self, grid: &Grid, rows: &[Row], i: usize, j: usize) -> Real {
        let h = rows[j * grid.nx + i][0];
        let most = 0.5 * ONSET * (grid.gravity * h).sqrt();
        h * kinematic(grid, &self.slopes, rows, i, j).clamp(-most, most)
    }

    /// Give the cells that have just joined their kinematic vertical momentum.
    pub fn seed(&self, grid: &Grid, rows: &mut [Row]) {
        for j in 0..grid.ny {
            for i in self.fresh.runs(j).flatten() {
                rows[j * grid.nx + i][3] = self.lift(grid, rows, i, j);
            }
        }
    }

    /// Close an accepted step: keep its pressure, flag breaking fronts and advance the clock.
    pub fn finish(&mut self, grid: &Grid, old: &[Row], water: &Water, dt: Real, team: Team) {
        self.clock += dt;
        self.phase += 1;
        self.pressure.accept(grid);
        let nx = grid.nx;
        let mut broken = Mask::new(nx, grid.ny);
        let words = broken.width;
        let bands = team.bands(grid.ny, 2 * GRAIN, |j| water.deep.load(j));
        let tasks = bands
            .iter()
            .cloned()
            .zip(split(&mut broken.words, words, &bands));
        let last = &self.broken;
        let beside = |i: usize, j: usize| {
            (i > 0 && last.has(i - 1, j))
                || (i + 1 < nx && last.has(i + 1, j))
                || (j > 0 && last.has(i, j - 1))
                || (j + 1 < grid.ny && last.has(i, j + 1))
        };
        team.run(tasks.collect(), |(band, out)| {
            for (j, out) in band.zip(out.chunks_mut(words)) {
                let row = j * nx..(j + 1) * nx;
                let (rows, old, broken) = (&water.rows[row.clone()], &old[row], last.row(j));
                for run in water.deep.runs(j) {
                    for i in run {
                        let h = rows[i][0];
                        let rate = (h - old[i][0]) / dt;
                        let speed = (grid.gravity * h).sqrt();
                        let was = has(broken, i);
                        if (was && rate >= 0.0)
                            || rate > ONSET * speed
                            || (!was && rate > SPREAD * speed && beside(i, j))
                        {
                            set(out, i);
                        }
                    }
                }
            }
        });
        self.broken = broken;
    }
}

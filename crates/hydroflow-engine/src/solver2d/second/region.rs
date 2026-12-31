//! Where to enrich (sheet §3): the adaptive rule, breaking fronts and thin water.

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy};

use super::{
    super::state::{Axis, Grid},
    flow::Row,
    geometry::{corners, kinematic, neighbours},
    parallel::Team,
    solve::Work,
    spans::{Span, join},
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

pub(super) const NONE: u32 = u32::MAX;

pub(super) const ON: u8 = 1;
pub(super) const NEAR: u8 = 2;
pub(super) const BROKEN: u8 = 4;
/// Only while the cells around the region are being updated.
const PAST: u8 = 8;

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

pub(super) struct Region {
    threshold: Real,
    /// Corners fade between these depths and carry no pressure below the first.
    fade_depth: (Real, Real),
    /// Corners on an open side stay hydrostatic.
    closed: Vec<bool>,
    pub flags: Vec<u8>,
    /// Active index of each corner, or NONE, and the corner and fading of each.
    pub node: Vec<u32>,
    pub corner: Vec<u32>,
    pub fade: Vec<Real>,
    /// Active index of each enriched cell, or NONE, and the cells in order.
    pub slot: Vec<u32>,
    pub list: Vec<u32>,
    /// Cells that carry vertical momentum, cells at breaking fronts and the
    /// corners of the last pressure.
    pub near: Vec<u32>,
    /// Cells that joined them at the last numbering.
    fresh: Vec<u32>,
    pub broken: Vec<u32>,
    pub pressed: Vec<u32>,
    /// Corners of the last solve, the only ones with a first guess.
    pub guessed: Vec<u32>,
    /// First guess for the next solve and pressure of the last step, by corner.
    pub guess: Vec<Real>,
    pub last: Vec<Option<Real>>,
    reference: Vec<Real>,
    clock: Real,
    phase: u8,
    pub work: Work,
}

fn smooth(x: Real, (a, b): (Real, Real)) -> Real {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Region {
    /// Start from the kinematic vertical velocity. All deep water is enriched
    /// until the first rates of change are known.
    pub fn new(
        grid: &Grid,
        threshold: Real,
        thin: Real,
        rows: &mut [Row],
        saved: Option<&EnrichedState>,
        team: Team,
    ) -> Self {
        let (nx, ny) = (grid.nx, grid.ny);
        let count = (nx + 1) * (ny + 1);
        // Dry cells carry no momentum, so no pressure may act on them.
        let least = thin.max(grid.dry_depth);
        let mut closed = vec![false; count];
        for c in 0..nx * ny {
            let k = corners(nx, c);
            let edges = [
                (Axis::X, false, c % nx == 0, [k[0], k[2]]),
                (Axis::X, true, c % nx == nx - 1, [k[1], k[3]]),
                (Axis::Y, false, c < nx, [k[0], k[1]]),
                (Axis::Y, true, c >= nx * (ny - 1), [k[2], k[3]]),
            ];
            for (axis, high, edge, touched) in edges {
                if edge && !matches!(grid.boundary(axis, high, c), Boundary::Wall) {
                    for k in touched {
                        closed[k] = true;
                    }
                }
            }
        }
        let mut region = Self {
            threshold,
            fade_depth: (least, 10.0 * least),
            closed,
            flags: vec![0; nx * ny],
            node: vec![NONE; count],
            corner: vec![],
            fade: vec![],
            slot: vec![NONE; nx * ny],
            list: vec![],
            near: vec![],
            fresh: vec![],
            broken: vec![],
            pressed: vec![],
            guessed: vec![],
            guess: vec![0.0; count],
            last: vec![None; count],
            reference: vec![],
            clock: 0.0,
            phase: 0,
            work: Work::default(),
        };
        if let Some(saved) = saved {
            region.flags.clone_from(&saved.cells);
            region.reference.clone_from(&saved.reference);
            region.guess.clone_from(&saved.pressure);
            region.last = saved
                .corners
                .iter()
                .zip(&saved.pressure)
                .map(|(&on, &q)| (on != 0).then_some(q))
                .collect();
            (region.clock, region.phase) = (saved.clock, saved.phase);
            let having = |bit: u8| {
                let cells = 0..saved.cells.len() as u32;
                cells
                    .filter(|&c| saved.cells[c as usize] & bit != 0)
                    .collect()
            };
            (region.near, region.broken) = (having(NEAR), having(BROKEN));
            region.pressed = (0..count as u32)
                .filter(|&k| saved.corners[k as usize] != 0)
                .collect();
            region.guessed.clone_from(&region.pressed);
            for (row, &w) in rows.iter_mut().zip(&saved.vertical) {
                row[3] = w;
            }
        } else {
            region.reference = team.collect(nx * ny, |c| kinematic(grid, rows, c));
            region.flags.fill(ON);
            region.number(grid, rows, &vec![0..nx; ny], team);
        }
        region
    }

    pub fn save(&self, rows: &[Row]) -> EnrichedState {
        EnrichedState {
            vertical: rows.iter().map(|r| r[3]).collect(),
            reference: self.reference.clone(),
            pressure: self.guess.clone(),
            cells: self.flags.clone(),
            corners: self.last.iter().map(|q| u8::from(q.is_some())).collect(),
            clock: self.clock,
            phase: self.phase,
        }
    }

    /// Choose again when due, then follow the shore and the breaking fronts.
    pub fn begin(&mut self, grid: &Grid, rows: &mut [Row], held: &[Span], team: Team) {
        if self.phase == INTERVAL {
            self.phase = 0;
            if self.threshold > 0.0 {
                self.choose(grid, rows, held, team);
            }
            self.clock = 0.0;
        }
        self.number(grid, rows, held, team);
    }

    /// Enrich where the neglected pressure over g h exceeds the threshold.
    fn choose(&mut self, grid: &Grid, rows: &[Row], held: &[Span], team: Team) {
        let (nx, clock) = (grid.nx, self.clock);
        let mut speed = vec![0.0; nx * grid.ny];
        team.chunks(&mut speed, nx, |j, out| {
            for i in held[j].clone() {
                out[i] = kinematic(grid, rows, j * nx + i);
            }
        });
        let old = &self.reference;
        // Distance still covered around each detected cell, or negative.
        let mut reach = vec![-1.0 as Real; nx * grid.ny];
        let least = MARGIN * grid.dx.max(grid.dy);
        team.chunks(&mut reach, nx, |j, out| {
            for i in held[j].clone() {
                let c = j * nx + i;
                let [h, qx, qy, _] = rows[c];
                if h <= self.fade_depth.0 {
                    continue;
                }
                let n = neighbours(grid, c).map(|o| {
                    if rows[o][0] > grid.dry_depth {
                        speed[o]
                    } else {
                        speed[c]
                    }
                });
                let carried =
                    (qx * (n[1] - n[0]) * 0.5 / grid.dx + qy * (n[3] - n[2]) * 0.5 / grid.dy) / h;
                let rise = ((speed[c] - old[c]) / clock + carried).abs();
                let share = if self.flags[c] & ON != 0 { KEEP } else { 1.0 };
                if rise > share * self.threshold * grid.gravity {
                    out[i] = (MARGIN * h).max(least);
                }
            }
        });
        grow(&mut reach, grid, held);
        for (flag, reach) in self.flags.iter_mut().zip(&reach) {
            *flag = (*flag & !ON) | if *reach >= 0.0 { ON } else { 0 };
        }
        self.reference = speed;
    }

    /// Number the corners that carry pressure and the cells around them.
    pub fn number(&mut self, grid: &Grid, rows: &mut [Row], held: &[Span], team: Team) {
        let (nx, ny) = (grid.nx, grid.ny);
        let (flags, closed, depths) = (&self.flags, &self.closed, self.fade_depth);
        // Each corner needs all its cells enriched, unbroken and deep enough.
        let found = team.collect(ny + 1, |j| {
            let mut out = Vec::new();
            let columns = join(&held[j.saturating_sub(1)], &held[j.min(ny - 1)]);
            for i in columns.start..columns.end + 1 {
                let k = j * (nx + 1) + i;
                let mut low = Real::INFINITY;
                let ok = !closed[k]
                    && (j.saturating_sub(1)..=j.min(ny - 1)).all(|jj| {
                        (i.saturating_sub(1)..=i.min(nx - 1)).all(|ii| {
                            let c = jj * nx + ii;
                            low = low.min(rows[c][0]);
                            flags[c] & (ON | BROKEN) == ON && rows[c][0] > depths.0
                        })
                    });
                if ok {
                    out.push((k as u32, smooth(low, depths).max(1e-6)));
                }
            }
            out
        });
        for &k in &self.corner {
            self.node[k as usize] = NONE;
        }
        self.corner.clear();
        self.fade.clear();
        for (k, fade) in found.into_iter().flatten() {
            self.node[k as usize] = self.corner.len() as u32;
            self.corner.push(k);
            self.fade.push(fade);
        }
        for &c in &self.list {
            self.slot[c as usize] = NONE;
        }
        let node = &self.node;
        let cells = team.collect(ny, |j| {
            // Pressure needs water in all cells around, so it adds no column.
            (j * nx + held[j].start..j * nx + held[j].end)
                .filter(|&c| corners(nx, c).iter().any(|&k| node[k] != NONE))
                .map(|c| c as u32)
                .collect::<Vec<_>>()
        });
        self.list = cells.concat();
        for (s, &c) in self.list.iter().enumerate() {
            self.slot[c as usize] = s as u32;
        }
        self.follow(grid, rows);
    }

    /// Vertical momentum is carried in enriched cells and two cells around.
    fn follow(&mut self, grid: &Grid, rows: &mut [Row]) {
        let before = std::mem::take(&mut self.near);
        for &c in &before {
            let flag = &mut self.flags[c as usize];
            *flag = (*flag & !NEAR) | PAST;
        }
        let mut near = self.list.clone();
        for &c in &near {
            self.flags[c as usize] |= NEAR;
        }
        let mut start = 0;
        for _ in 0..2 {
            let end = near.len();
            for at in start..end {
                for o in neighbours(grid, near[at] as usize) {
                    if self.flags[o] & NEAR == 0 {
                        self.flags[o] |= NEAR;
                        near.push(o as u32);
                    }
                }
            }
            start = end;
        }
        let fresh = near.iter().copied();
        self.fresh = fresh
            .filter(|&c| self.flags[c as usize] & PAST == 0)
            .collect();
        // Not tracked until now: start from the motion of the bed and surface.
        self.seed(grid, rows);
        for &c in &before {
            let c = c as usize;
            self.flags[c] &= !PAST;
            if self.flags[c] & NEAR == 0 {
                rows[c][3] = 0.0;
            }
        }
        self.near = near;
    }

    /// Give the cells that have just joined their kinematic vertical momentum.
    pub fn seed(&self, grid: &Grid, rows: &mut [Row]) {
        for &c in &self.fresh {
            let c = c as usize;
            rows[c][3] = rows[c][0] * kinematic(grid, rows, c);
        }
    }

    /// Close an accepted step: flag breaking fronts and advance the clock.
    pub fn finish(
        &mut self,
        grid: &Grid,
        old: &[Row],
        rows: &[Row],
        held: &[Span],
        dt: Real,
        team: Team,
    ) {
        self.clock += dt;
        self.phase += 1;
        let (nx, flags, least) = (grid.nx, &self.flags, self.fade_depth.0);
        let broken = team.collect(grid.ny, |j| {
            let mut out = Vec::new();
            for c in j * nx + held[j].start..j * nx + held[j].end {
                let h = rows[c][0];
                if h <= least {
                    continue;
                }
                let rate = (h - old[c][0]) / dt;
                let speed = (grid.gravity * h).sqrt();
                let was = |c: usize| flags[c] & BROKEN != 0;
                if (was(c) && rate >= 0.0)
                    || rate > ONSET * speed
                    || (!was(c)
                        && rate > SPREAD * speed
                        && neighbours(grid, c).into_iter().any(was))
                {
                    out.push(c as u32);
                }
            }
            out
        });
        for &c in &self.broken {
            self.flags[c as usize] &= !BROKEN;
        }
        self.broken = broken.concat();
        for &c in &self.broken {
            self.flags[c as usize] |= BROKEN;
        }
    }
}

/// Spread each reach to all cells within that distance along both axes.
fn grow(reach: &mut [Real], grid: &Grid, held: &[Span]) {
    let (nx, ny) = (grid.nx, grid.ny);
    // Nothing is detected outside the water: stay near it.
    let far = reach.iter().copied().fold(0.0, Real::max);
    let (dx, dy) = ((far / grid.dx) as usize + 1, (far / grid.dy) as usize + 1);
    let water = held.iter().fold(0..0, |all, span| join(&all, span));
    let columns = water.start.saturating_sub(dx)..(water.end + dx).min(nx);
    let first = held.iter().position(|s| !s.is_empty()).unwrap_or(ny);
    let last = held.iter().rposition(|s| !s.is_empty()).unwrap_or(0);
    let lines = first.saturating_sub(dy)..(last + dy + 1).min(ny);
    let steps = [
        (1, 0, grid.dx),
        (0, 1, grid.dy),
        (1, 1, grid.dx.max(grid.dy)),
        (-1, 1, grid.dx.max(grid.dy)),
    ];
    let mut visit = |i: usize, j: usize, sign: isize| {
        let mut best = reach[j * nx + i];
        for (di, dj, cost) in steps {
            let (x, y) = (i as isize - sign * di, j as isize - sign * dj);
            if x >= 0 && y >= 0 && (x as usize) < nx && (y as usize) < ny {
                // A tiny slack keeps whole numbers of cells whole.
                let left = reach[y as usize * nx + x as usize] - cost * (1.0 - 1e-9);
                best = best.max(if left >= 0.0 { left } else { -1.0 });
            }
        }
        reach[j * nx + i] = best;
    };
    for j in lines.clone() {
        for i in columns.clone() {
            visit(i, j, 1);
        }
    }
    for j in lines.rev() {
        for i in columns.clone().rev() {
            visit(i, j, -1);
        }
    }
}

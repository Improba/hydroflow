//! Updates of the water within a step, row by row. A row reads its neighbours
//! only through fields that the update leaves alone.

use super::{
    super::{
        friction,
        state::{Cell, Grid, State},
    },
    flow::{Flow, Point, Row, Scratch, Speeds, load_row},
    mask::{Mask, has, runs, set},
    parallel::{Team, split},
    region::{Region, Water},
};
use crate::Real;

/// Fewest cells worth a worker of their own.
const GRAIN: usize = 250;

/// What both stages start from.
pub(super) struct Input<'a> {
    pub grid: &'a Grid<'a>,
    /// Cells that carry vertical momentum, if any.
    pub near: Option<&'a Mask>,
    /// Least depth that carries pressure.
    pub least: Real,
    pub now: &'a Water,
    pub rates: &'a [Row],
    pub changing: &'a Mask,
    pub dt: Real,
}

/// Where a stage goes, and the friction that ends it.
pub(super) struct Output<'a> {
    pub water: &'a mut Water,
    pub manning: Option<&'a [Real]>,
}

/// One row of the new water.
struct Line<'a> {
    rows: &'a mut [Row],
    wet: &'a mut [u64],
    deep: &'a mut [u64],
    near: Option<&'a [u64]>,
    manning: Option<&'a [Real]>,
    /// The step ends here, so friction weighs both of its ends.
    last: bool,
    failed: bool,
}

impl Line<'_> {
    /// Dry the cells that held water before and that this stage does not reach.
    fn clear(&mut self, reached: impl Fn(usize) -> u64) {
        for run in runs(self.wet.len(), |w| self.wet[w] & !reached(w)) {
            self.rows[run].fill([0.0; 4]);
        }
        self.wet.fill(0);
        self.deep.fill(0);
    }

    /// Accept the water of a cell and drop what moves in it when dry.
    #[inline(always)]
    fn put(&mut self, input: &Input, i: usize, old: &Row, mut new: Row) {
        // A step is the mean of two plain ones. Both must keep water in the cell, or
        // the mean can hold little water with much momentum.
        if self.last && 2.0 * new[0] - old[0] < -8.0 * Real::EPSILON * old[0] {
            self.failed = true;
        }
        // Rounding alone can leave a drained cell a hair below zero.
        if new[0] < 0.0 && new[0] >= -8.0 * Real::EPSILON * old[0] {
            new[0] = 0.0;
        }
        if self.near.is_none_or(|near| !has(near, i)) {
            new[3] = 0.0;
        }
        let finite = new.iter().sum::<Real>().is_finite();
        if !(new[0] >= 0.0 && finite) {
            self.failed = true;
        }
        if new[0] <= input.grid.dry_depth {
            new = [new[0], 0.0, 0.0, 0.0];
        }
        // Water that crosses more than a cell in a step was pushed for too long.
        let grid = input.grid;
        let crossed = input.dt * (new[1].abs() / grid.dx + new[2].abs() / grid.dy);
        if crossed > new[0] {
            self.failed = true;
        }
        if new[0] != 0.0 {
            set(self.wet, i);
            if new[0] > input.least {
                set(self.deep, i);
            }
        }
        if let Some(manning) = self.manning {
            if self.last {
                settle(input.grid, old, &mut new, manning[i], input.dt);
            } else {
                damp(input.grid, &mut new, manning[i], input.dt);
            }
        }
        self.rows[i] = new;
    }
}

fn damp(grid: &Grid, row: &mut Row, n: Real, dt: Real) {
    let [h, qx, qy, _] = *row;
    (row[1], row[2]) = friction::update(Cell { h, qx, qy }, dt, grid.gravity, n);
}

/// Friction of a whole step. The part at its start is explicit and at most one
/// half, which gives second order. It fades where friction acts faster than the
/// step or could turn the flow around: there the step is implicit.
#[inline(always)]
fn settle(grid: &Grid, old: &Row, row: &mut Row, n: Real, dt: Real) {
    if n == 0.0 || row[0] <= grid.dry_depth {
        return;
    }
    let scale = dt * grid.gravity * n * n;
    let pull = |[h, qx, qy, _]: Row| {
        if h > grid.dry_depth {
            scale * (qx * qx + qy * qy).sqrt() / (h * h * libm::cbrt(h))
        } else {
            0.0
        }
    };
    let (first, last) = (pull(*old), pull(*row));
    // At most half of what moves, so that the flow stops smoothly.
    let size = |r: &Row| (r[1] * r[1] + r[2] * r[2]).sqrt();
    let (pulled, most) = (first * size(old), 0.5 * size(row));
    let mut share = 0.5 / (1.0 + first + last);
    if share * pulled > most {
        share = most / pulled;
    }
    if old[0] <= grid.dry_depth || !(share * first).is_finite() {
        share = 0.0;
    } else {
        row[1] -= share * first * old[1];
        row[2] -= share * first * old[2];
    }
    damp(grid, row, n, (1.0 - share) * dt);
}

/// Set next = now + dt * rates, and the points of the flow if it comes next.
/// Returns false when a cell would hold less than no water.
pub(super) fn first(
    input: &Input,
    output: &mut Output,
    flow: Option<&mut Flow>,
    team: Team,
) -> bool {
    let (nx, dt) = (input.grid.nx, input.dt);
    let words = output.water.wet.width;
    let bands = team.bands(input.grid.ny, GRAIN, |j| input.changing.load(j));
    let manning = output.manning;
    let (points, written) = parts(flow);
    let before = written.as_deref();
    let tasks = bands
        .iter()
        .cloned()
        .zip(split(&mut output.water.rows, nx, &bands))
        .zip(split(&mut output.water.wet.words, words, &bands))
        .zip(split(&mut output.water.deep.words, words, &bands))
        .zip(split(points, nx, &bands))
        .collect();
    let fine = team.run(tasks, |((((band, rows), wet), deep), points)| {
        let mut fine = true;
        let first = band.start;
        for j in band {
            let (row, own) = (j * nx..(j + 1) * nx, (j - first) * nx..(j + 1 - first) * nx);
            let bits = (j - first) * words..(j + 1 - first) * words;
            let mut line = Line {
                rows: &mut rows[own.clone()],
                wet: &mut wet[bits.clone()],
                deep: &mut deep[bits],
                near: input.near.map(|near| near.row(j)),
                manning: manning.map(|n| &n[row.clone()]),
                last: false,
                failed: false,
            };
            let changing = input.changing.row(j);
            line.clear(|w| changing[w]);
            let (now, rates) = (&input.now.rows[row.clone()], &input.rates[row.clone()]);
            for i in input.changing.runs(j).flatten() {
                let (old, rate) = (&now[i], &rates[i]);
                let new = std::array::from_fn(|k| old[k] + dt * rate[k]);
                line.put(input, i, old, new);
            }
            fine &= !line.failed;
            if let Some(before) = before {
                let sets = [&*line.wet, before.row(j)];
                load_row(
                    input.grid,
                    &input.grid.bed[row],
                    line.rows,
                    sets,
                    &mut points[own],
                );
            }
        }
        fine
    });
    if let Some(written) = written {
        written.clone_from(&output.water.wet);
    }
    !fine.contains(&false)
}

/// Set next = now + dt / 2 * (rates + those of the loaded water). Returns the
/// speeds of the loaded water, or nothing when a cell would hold less than no water.
pub(super) fn second(
    input: &Input,
    output: &mut Output,
    flow: &Flow,
    scratch: &mut Vec<Scratch>,
    team: Team,
) -> Result<Option<[Real; 2]>, String> {
    let (nx, dt) = (input.grid.nx, input.dt);
    let words = output.water.wet.width;
    let bands = flow.bands(input.grid, scratch, team);
    let manning = output.manning;
    let tasks = bands
        .iter()
        .cloned()
        .zip(scratch)
        .zip(split(&mut output.water.rows, nx, &bands))
        .zip(split(&mut output.water.wet.words, words, &bands))
        .zip(split(&mut output.water.deep.words, words, &bands))
        .collect();
    let done = team.run(tasks, |((((band, scratch), rows), wet), deep)| {
        let lines = rows
            .chunks_mut(nx)
            .zip(wet.chunks_mut(words))
            .zip(deep.chunks_mut(words));
        let mut lines: Vec<Line> = band
            .clone()
            .zip(lines)
            .map(|(j, ((rows, wet), deep))| Line {
                rows,
                wet,
                deep,
                near: input.near.map(|near| near.row(j)),
                manning: manning.map(|n| &n[j * nx..(j + 1) * nx]),
                last: true,
                failed: false,
            })
            .collect();
        for (j, line) in band.clone().zip(&mut lines) {
            let (first, last) = (input.changing.row(j), flow.active.row(j));
            line.clear(|w| first[w] | last[w]);
            // Cells that only the first stage changed.
            for i in runs(words, |w| first[w] & !last[w]).flatten() {
                let c = j * nx + i;
                line.put(input, i, &input.now.rows[c], mean(input, c, dt, [0.0; 4]));
            }
        }
        let start = band.start;
        let speeds = flow.sweep(input.grid, band, scratch, |j, i, rate| {
            let c = j * nx + i;
            lines[j - start].put(input, i, &input.now.rows[c], mean(input, c, dt, rate));
        });
        (speeds, lines.iter().all(|line| !line.failed))
    });
    let speeds = Speeds::join(done.iter().map(|&(speeds, _)| speeds))?;
    Ok(done.iter().all(|&(_, fine)| fine).then_some(speeds))
}

#[inline(always)]
fn mean(input: &Input, c: usize, dt: Real, last: Row) -> Row {
    let (old, first) = (&input.now.rows[c], &input.rates[c]);
    std::array::from_fn(|k| old[k] + 0.5 * dt * (first[k] + last[k]))
}

/// Push with the rest of the last pressure, then apply friction.
pub(super) fn push(
    grid: &Grid,
    region: &Region,
    old: &[Row],
    water: &mut Water,
    manning: Option<&[Real]>,
    dt: Real,
    team: Team,
) {
    let (nx, wet) = (grid.nx, &water.wet);
    let bands = team.bands(grid.ny, GRAIN, |j| {
        region.cells.load(j) + if manning.is_some() { wet.load(j) } else { 0 }
    });
    let tasks = bands
        .iter()
        .cloned()
        .zip(split(&mut water.rows, nx, &bands));
    team.run(tasks.collect(), |(band, rows)| {
        for (j, rows) in band.zip(rows.chunks_mut(nx)) {
            region.push_last(grid, old, j, rows, dt);
            if let Some(manning) = manning {
                for i in wet.runs(j).flatten() {
                    let c = j * nx + i;
                    settle(grid, &old[c], &mut rows[i], manning[c], dt);
                }
            }
        }
    });
}

/// Copy the accepted water to the fields of the observer, and to the points of the
/// flow if nothing changes them before the next step.
pub(super) fn publish(
    grid: &Grid,
    now: &Water,
    fields: &mut State,
    shown: &mut Mask,
    flow: Option<&mut Flow>,
    team: Team,
) {
    let State { h, qx, qy } = fields;
    let nx = grid.nx;
    let bands = team.bands(grid.ny, 4 * GRAIN, |j| now.wet.load(j));
    let (points, written) = parts(flow);
    let before = written.as_deref();
    let tasks = bands
        .iter()
        .cloned()
        .zip(split(h, nx, &bands))
        .zip(split(qx, nx, &bands))
        .zip(split(qy, nx, &bands))
        .zip(split(points, nx, &bands))
        .collect();
    team.run(tasks, |((((band, h), qx), qy), points)| {
        let first = band.start;
        for j in band {
            let (row, own) = (j * nx..(j + 1) * nx, (j - first) * nx..(j + 1 - first) * nx);
            let (rows, old, new) = (&now.rows[row.clone()], shown.row(j), now.wet.row(j));
            let (h, qx, qy) = (
                &mut h[own.clone()],
                &mut qx[own.clone()],
                &mut qy[own.clone()],
            );
            for run in runs(old.len(), |w| old[w] | new[w]) {
                for i in run {
                    [h[i], qx[i], qy[i], _] = rows[i];
                }
            }
            if let Some(before) = before {
                let sets = [new, before.row(j)];
                load_row(grid, &grid.bed[row], rows, sets, &mut points[own]);
            }
        }
    });
    shown.clone_from(&now.wet);
    if let Some(written) = written {
        written.clone_from(&now.wet);
    }
}

/// Points of the flow and where they hold water, or nothing.
fn parts(flow: Option<&mut Flow>) -> (&mut [Point], Option<&mut Mask>) {
    match flow {
        Some(flow) => (&mut flow.points[..], Some(&mut flow.written)),
        None => (&mut [][..], None),
    }
}

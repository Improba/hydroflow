//! Newton matrix in blocks `(h, u, v)`, scaled by the water and speeds of each cell.

use rayon::prelude::*;

use super::{
    flow::{State, Step, cross_fluxes, upwind},
    frame::{DIAGONAL, G, Kind, NONE, OFFSETS},
    rows::{Motion, Work},
};

/// Row-major 3 x 3 block.
pub(super) type Block = [f64; 9];
pub(super) type Vector = Vec<[f64; 3]>;

/// Scaled linear system `row A col y = row b`, one block row per active block.
#[derive(Default)]
pub(super) struct System {
    pub blocks: Vec<[Block; 10]>,
    pub rhs: Vector,
    /// Column scale: the correction of the unknowns is `col * y`.
    pub col: Vector,
    /// Unknowns with an equation of their own (`rho u = 0`), solved exactly beforehand.
    pub start: Vector,
}

/// Slots of [`OFFSETS`] seen from a face: the block itself (z), then the next (p), second
/// next (pp) and previous (m) blocks along the face normal, the transverse neighbours (tp, tm)
/// and the two transverse neighbours of the next block (ptp, ptm).
struct Slots {
    p: usize,
    pp: usize,
    m: usize,
    tp: usize,
    tm: usize,
    ptp: usize,
    ptm: usize,
}

const SLOTS: [Slots; 2] = [
    Slots {
        p: 4,
        pp: 5,
        m: 2,
        tp: 7,
        tm: 0,
        ptp: 8,
        ptm: 1,
    },
    Slots {
        p: 7,
        pp: 9,
        m: 0,
        tp: 4,
        tm: 2,
        ptp: 8,
        ptm: 6,
    },
];

struct Row<'a> {
    blocks: &'a mut [Block; 10],
    line: usize,
}

impl Row<'_> {
    fn add(&mut self, slot: usize, column: usize, value: f64) {
        self.blocks[slot][3 * self.line + column] += value;
    }

    /// Add `weight` times the derivative of the flux through a face between two slots.
    fn flux(&mut self, weight: f64, d: usize, df: &[f64; 3], low: usize, high: usize) {
        self.add(low, 0, weight * df[0]);
        self.add(high, 0, weight * df[1]);
        self.add(low, 1 + d, weight * df[2]);
    }
}

impl System {
    pub fn build(&mut self, step: &Step, work: &Work, x: &State, deepest: f64) {
        let cells = &step.active.cells;
        self.blocks.resize(cells.len(), [[0.0; 9]; 10]);
        self.col.resize(cells.len(), [0.0; 3]);
        self.rhs.resize(cells.len(), [0.0; 3]);
        self.start.resize(cells.len(), [0.0; 3]);
        self.col
            .par_iter_mut()
            .zip(cells)
            .with_min_len(256)
            .for_each(|(col, &p)| *col = column_scale(step, work, x, p as usize, deepest));
        let col = &self.col;
        self.blocks
            .par_iter_mut()
            .zip(&mut self.rhs)
            .zip(&mut self.start)
            .zip(&step.active.near)
            .zip(cells)
            .with_min_len(128)
            .for_each(|((((blocks, rhs), start), near), &p)| {
                let p = p as usize;
                assemble(step, work, x, p, blocks);
                let row = &work.rows[p];
                *start = [0.0; 3];
                for d in 0..2 {
                    if matches!(row.face[d].motion, Motion::Off | Motion::Stuck) {
                        start[1 + d] = -x.u[p][d] / col[near[DIAGONAL] as usize][1 + d];
                    }
                }
                for (slot, &(di, dj)) in OFFSETS.iter().enumerate() {
                    if near[slot] == NONE {
                        blocks[slot] = [0.0; 9];
                        continue;
                    }
                    let q = p as isize + di + dj * step.frame.w as isize;
                    let mut scale = col[near[slot] as usize];
                    if slot != DIAGONAL && !step.frame.inside(q as usize) {
                        scale[0] = 0.0; // the depth outside a side is given
                    }
                    for line in blocks[slot].as_chunks_mut::<3>().0 {
                        for (value, scale) in line.iter_mut().zip(scale) {
                            *value *= scale;
                        }
                    }
                }
                let residual = [row.mass, row.face[0].r, row.face[1].r];
                let mut top = [1e-300_f64; 3];
                for block in blocks.iter() {
                    for (top, line) in top.iter_mut().zip(block.as_chunks::<3>().0) {
                        for v in line {
                            *top = top.max(v.abs());
                        }
                    }
                }
                let scale = top.map(|top| 1.0 / top);
                for block in blocks.iter_mut() {
                    for (scale, line) in scale.iter().zip(block.as_chunks_mut::<3>().0) {
                        for v in line {
                            *v *= scale;
                        }
                    }
                }
                for line in 0..3 {
                    rhs[line] = -residual[line] * scale[line];
                }
            });
    }
}

/// Natural size of the unknowns of a block: its own water, its own speeds.
fn column_scale(step: &Step, work: &Work, x: &State, p: usize, deepest: f64) -> [f64; 3] {
    let row = &work.rows[p];
    let own = |p: usize| {
        let scale = work.rows[p].mass_scale;
        if step.frame.inside(p) && scale > 1e-260 {
            scale
        } else {
            0.0
        }
    };
    let mut col = [1.0; 3];
    if step.frame.inside(p) {
        col[0] = own(p);
        if col[0] == 0.0 {
            // Dry cell: the water around it.
            let w = step.frame.w;
            col[0] = own(p - 1).max(own(p + 1)).max(own(p - w)).max(own(p + w));
        }
        if col[0] == 0.0 {
            col[0] = deepest;
        }
    }
    for d in 0..2 {
        if row.face[d].motion != Motion::Off {
            let speed =
                x.u[p][d].abs() + step.old.u[p][d].abs() + step.lam * step.slope(x, p, d).abs();
            if speed > 1e-200 {
                col[1 + d] = speed;
            }
        }
    }
    col
}

fn assemble(step: &Step, work: &Work, x: &State, p: usize, blocks: &mut [Block; 10]) {
    *blocks = [[0.0; 9]; 10];
    let (lam, z, w) = (step.lam, DIAGONAL, step.frame.w);
    let df = |p: usize, d: usize| &work.rows[p].face[d].df;
    let mut row = Row { blocks, line: 0 };
    row.add(z, 0, 1.0);
    if step.frame.inside(p) {
        for (d, s) in [(0, 1), (1, w)] {
            row.flux(lam, d, df(p, d), z, SLOTS[d].p);
            row.flux(-lam, d, df(p - s, d), SLOTS[d].m, z);
        }
    }
    for (d, at) in SLOTS.iter().enumerate() {
        row.line = 1 + d;
        let face = &work.rows[p].face[d];
        if matches!(face.motion, Motion::Off | Motion::Stuck) {
            row.add(z, 1 + d, face.rho);
            continue;
        }
        let e = 1 - d;
        let (s, t) = (step.frame.stride(d), step.frame.stride(e));
        let u = x.u[p][d];
        // Transport along the flow, through the high cell then the low cell.
        let high = &work.transport[p + s][d];
        row.flux(lam * high.fm, d, df(p, d), z, at.p);
        if high.fp != 0.0 {
            row.flux(lam * high.fp, d, df(p + s, d), at.p, at.pp);
        }
        row.add(z, 1 + d, lam * high.um);
        row.add(at.p, 1 + d, lam * high.up);
        row.add(z, 0, lam * high.hl);
        row.add(at.p, 0, lam * high.hk);
        row.add(at.pp, 0, lam * high.hr);
        let low = &work.transport[p][d];
        if low.fm != 0.0 {
            row.flux(-lam * low.fm, d, df(p - s, d), at.m, z);
        }
        row.flux(-lam * low.fp, d, df(p, d), z, at.p);
        row.add(at.m, 1 + d, -lam * low.um);
        row.add(z, 1 + d, -lam * low.up);
        row.add(at.m, 0, -lam * low.hl);
        row.add(z, 0, -lam * low.hk);
        row.add(at.p, 0, -lam * low.hr);
        // Transverse transport.
        let (above, below) = cross_fluxes(&work.flux, p, s, t, e);
        let slope = 0.5 * lam * upwind(above, u, x.u[p + t][d]).1;
        row.flux(slope, e, df(p, e), z, at.tp);
        row.flux(slope, e, df(p + s, e), at.p, at.ptp);
        row.add(z, 1 + d, lam * above.max(0.0));
        row.add(at.tp, 1 + d, lam * above.min(0.0));
        let slope = -0.5 * lam * upwind(below, x.u[p - t][d], u).1;
        row.flux(slope, e, df(p - t, e), at.tm, z);
        row.flux(slope, e, df(p + s - t, e), at.ptm, at.p);
        row.add(at.tm, 1 + d, -lam * below.max(0.0));
        row.add(z, 1 + d, -lam * below.min(0.0));
        // Inertia, pressure with c = theta or c = a, and friction.
        let (hl, hr) = (x.h[p], x.h[p + s]);
        let theta = 0.5 * (hl + hr);
        let press = step.slope(x, p, d);
        let weight = match step.frame.kind[p][d] {
            Kind::Free(_) => 0.0,
            _ => G,
        };
        let forward = face.motion == Motion::Forward;
        let (c, cl, cr) = if forward && press < 0.0 && hr > hl {
            (hl, 1.0, 0.0)
        } else if !forward && press >= 0.0 && hl > hr {
            (hr, 0.0, 1.0)
        } else {
            (theta, 0.5, 0.5)
        };
        let friction = face.kf * face.speed * u / (6.0 * theta);
        row.add(z, 0, 0.5 * u + lam * (cl * press - c * weight) - friction);
        row.add(
            at.p,
            0,
            0.5 * u + lam * (cr * press + c * weight) - friction,
        );
        row.add(z, 1 + d, theta);
        if face.speed > 0.0 {
            row.add(z, 1 + d, face.kf * (face.speed + u * u / face.speed));
            // Through the weighted mean of the transverse velocities.
            let cross = step.cross(x, p, d);
            if cross.total > 0.0 {
                let pull = face.kf * u * face.cross / (face.speed * cross.total);
                // For each transverse face: its low cell, which owns it, then its high cell.
                let slots = [(z, at.tp), (at.tm, z), (at.p, at.ptp), (at.ptm, at.p)];
                for ((v, weight, slope), (low, high)) in cross.faces.into_iter().zip(slots) {
                    if weight > 0.0 {
                        row.add(low, 1 + e, pull * weight);
                        for slot in [low, high] {
                            row.add(slot, 0, pull * (0.5 * (v - cross.mean) + weight * slope));
                        }
                    }
                }
            }
        }
    }
}

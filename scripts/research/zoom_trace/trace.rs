//! Disposable trace of the version-pinned D1 integration on a flat strip.

use std::{
    cell::RefCell,
    fs::{File, OpenOptions},
    io::{BufWriter, Write},
    path::Path,
};

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy};

use super::{
    boundary::{OpenFaces, Side},
    state::{Axis, Cell, Grid, State},
    sweep::Sweep,
};
use crate::Real;

struct Config {
    file: File,
    run: String,
    study: String,
    origin: [Real; 2],
}

thread_local! {
    static CONFIG: RefCell<Option<Config>> = const { RefCell::new(None) };
}

/// Remove the worker's one-shot trace configuration when leaving hydraulic integration.
pub struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        CONFIG.with(|config| config.borrow_mut().take());
    }
}

/// Configure tracing in the dedicated single-worker process.
pub fn configure(path: &Path, run: &str, study: &str, origin: [Real; 2]) -> Result<Guard, String> {
    let file = OpenOptions::new().write(true).create_new(true).open(path).map_err(io_error)?;
    CONFIG.with(|config| {
        *config.borrow_mut() = Some(Config { file, run: run.into(), study: study.into(), origin });
    });
    Ok(Guard)
}

fn io_error(error: std::io::Error) -> String {
    format!("zoom trace: {error}")
}

pub(super) struct Session {
    output: BufWriter<File>,
    payload: Vec<u8>,
    cuts: Vec<(u32, usize)>,
}

impl Session {
    pub fn start(grid: &Grid, unsupported: bool) -> Result<Option<Self>, String> {
        let Some(config) = CONFIG.with(|config| config.borrow_mut().take()) else {
            return Ok(None);
        };
        let [x0, y0] = config.origin;
        let [west, east] = grid.sides(Axis::X);
        let [south, north] = grid.sides(Axis::Y);
        if unsupported
            || y0 != 0.0
            || grid.dy * grid.ny as Real != 8.0
            || grid.bed.iter().any(|z| z.to_bits() != 0)
            || !matches!((south, north), (Boundary::Wall, Boundary::Wall))
            || matches!(west, Boundary::Periodic { .. } | Boundary::Partition { .. })
            || matches!(east, Boundary::Periodic { .. } | Boundary::Partition { .. })
        {
            return Err("zoom trace requires the frictionless flat strip, one worker and fresh start".into());
        }
        let mut cuts = Vec::new();
        for cut in [128, 160] {
            let x = (Real::from(cut) - x0) / grid.dx;
            if x > 0.0 && x < grid.nx as Real {
                if x.fract() != 0.0 {
                    return Err(format!("zoom cut {cut} is off the grid"));
                }
                cuts.push((cut, x as usize));
            }
        }
        let mut session = Self {
            output: BufWriter::with_capacity(256 * 1024, config.file),
            payload: b"HFZOOM1\0".to_vec(),
            cuts,
        };
        let bytes = &mut session.payload;
        uint(bytes, grid.nx);
        uint(bytes, grid.ny);
        reals(bytes, &[grid.dx, grid.dy, x0, y0, grid.gravity, grid.dry_depth]);
        bytes.extend([boundary_word(west), boundary_word(east)]);
        string(bytes, &config.run);
        string(bytes, &config.study);
        bytes.push(session.cuts.len() as u8);
        for &(cut, _) in &session.cuts {
            uint(bytes, cut as usize);
        }
        session.flush_record()?;
        Ok(Some(session))
    }

    pub fn accepted(
        &mut self,
        index: u64,
        clock: [Real; 3],
        grid: &Grid,
        state: &State,
        x: &Sweep,
        y: &Sweep,
        open: &OpenFaces,
        guard: Option<(Real, usize, Option<Axis>)>,
    ) -> Result<(), String> {
        // With no wave speed the stationary clock advance applies zero flux.
        let (headroom, cell, repeated) = guard.unwrap_or((0.0, 0, None));
        self.payload.push(b'S');
        self.payload.extend(index.to_le_bytes());
        reals(&mut self.payload, &clock);
        reals(&mut self.payload, &[headroom]);
        uint(&mut self.payload, cell);
        encode_state(&mut self.payload, grid, state);
        self.x_faces(grid, state, open, Some((x, repeated, guard.is_some())))?;
        self.walls(grid, y, guard.is_some());
        self.flush_record()
    }

    pub fn finish(
        &mut self,
        index: u64,
        time: Real,
        grid: &Grid,
        state: &State,
        study: &HydraulicStudy,
        open: &mut OpenFaces,
        failure: Option<&str>,
    ) -> Result<(), String> {
        let refusal = open.zoom_refusal().copied();
        open.zoom_final(study, time, state);
        self.payload.push(b'F');
        self.payload.extend(index.to_le_bytes());
        reals(&mut self.payload, &[time]);
        encode_state(&mut self.payload, grid, state);
        self.x_faces(grid, state, open, None)?;
        if let Some(reason) = failure {
            self.payload.push(b'R');
            if let Some((side, cell, value)) = refusal {
                self.payload.push(side as u8);
                uint(&mut self.payload, cell);
                reals(&mut self.payload, &conserved(value));
            } else {
                self.payload.push(255);
            }
            string(&mut self.payload, reason);
        } else {
            self.payload.push(b'C');
        }
        self.flush_record()?;
        self.output.flush().map_err(io_error)
    }

    fn flush_record(&mut self) -> Result<(), String> {
        self.output.write_all(&self.payload).map_err(io_error)?;
        self.payload.clear();
        Ok(())
    }

    fn x_faces(
        &mut self,
        grid: &Grid,
        state: &State,
        open: &OpenFaces,
        applied: Option<(&Sweep, Option<Axis>, bool)>,
    ) -> Result<(), String> {
        let positions = [0].into_iter().chain(self.cuts.iter().map(|&(_, i)| i)).chain([grid.nx]);
        for i in positions {
            let side = match i {
                0 => Some(Side::West),
                i if i == grid.nx => Some(Side::East),
                _ => None,
            };
            let wall = side.is_some_and(|s| {
                let j = if s.high() { grid.nx - 1 } else { 0 };
                matches!(grid.boundary(Axis::X, s.high(), j), Boundary::Wall)
            });
            let read = |j| {
                let index = j * grid.nx + i;
                let left = (i != 0).then(|| state.cell(index - 1));
                let right = (i != grid.nx).then(|| state.cell(index));
                let mut traces = [left, right].map(|c| c.map(|c| projected(c, grid)));
                if let Some(s) = side {
                    let exterior = usize::from(s.high());
                    let cell = if s.high() { index - 1 } else { index };
                    if wall {
                        traces[exterior] = Some(projected(state.cell(cell).mirror(Axis::X), grid));
                    } else {
                        traces[exterior] = open.zoom_face(s, cell);
                        traces[1 - exterior] = None;
                    }
                }
                let flux = applied.map(|(x, repeated, waves)| {
                    if !waves {
                        return [0.0; 4];
                    }
                    // Interior and walls use the same representative input as D1.
                    // Open boundaries are actually prepared and budgeted for each row.
                    let row = if repeated == Some(Axis::Y) && (wall || side.is_none()) { 0 } else { j };
                    x.zoom_flux(row * (grid.nx + 1) + i)
                });
                XFace { states: [left.map(conserved), right.map(conserved)], traces, flux }
            };
            let first = read(0);
            let one = (1..grid.ny).all(|j| first.same_bits(&read(j)));
            if !one && applied.is_some_and(|(_, axis, _)| axis == Some(Axis::Y)) && !wall && side.is_some() {
                return Err("repeated D1 update has an unproved open face".into());
            }
            uint(&mut self.payload, if one { 1 } else { grid.ny });
            first.encode(&mut self.payload);
            if !one {
                for j in 1..grid.ny {
                    read(j).encode(&mut self.payload);
                }
            }
        }
        Ok(())
    }

    fn walls(&mut self, grid: &Grid, y: &Sweep, applied: bool) {
        let south = y.zoom_fields(0, grid.nx);
        let north = y.zoom_fields(grid.ny * grid.nx, grid.nx);
        let all: Vec<_> = south.into_iter().chain(north).collect();
        for (i, values) in all.iter().enumerate() {
            if !applied {
                self.payload.push(1);
                reals(&mut self.payload, &[0.0]);
            } else if let Some(previous) = all[..i].iter().position(|old| same(values, old)) {
                self.payload.push(2);
                self.payload.push(previous as u8);
            } else {
                field(&mut self.payload, values);
            }
        }
    }
}

struct XFace {
    states: [Option<[Real; 3]>; 2],
    traces: [Option<[Real; 3]>; 2],
    flux: Option<[Real; 4]>,
}

impl XFace {
    fn same_bits(&self, other: &Self) -> bool {
        self.states.iter().zip(&other.states)
            .chain(self.traces.iter().zip(&other.traces))
            .all(|(a, b)| same_option(a, b)) && same_option(&self.flux, &other.flux)
    }

    fn encode(&self, bytes: &mut Vec<u8>) {
        for row in self.states.iter().chain(&self.traces) {
            option(bytes, row);
        }
        option(bytes, &self.flux);
    }
}

fn conserved(cell: Cell) -> [Real; 3] {
    [cell.h, cell.qx, cell.qy]
}

fn projected(cell: Cell, grid: &Grid) -> [Real; 3] {
    // All beds are +0. On this stencil both hydrostatic depth cuts are
    // exact zero in D1 reconstruction. The emergent-dry branch has no
    // velocity trace; its projected state has the same zero velocity.
    let (u, v) = cell.velocity(grid.dry_depth);
    [cell.h, u, v]
}

fn boundary_word(boundary: &Boundary) -> u8 {
    match boundary {
        Boundary::Wall => 0,
        Boundary::Outflow => 1,
        Boundary::SupercriticalInflow { .. } => 2,
        Boundary::Discharge { .. } => 3,
        Boundary::Level { .. } => 4,
        _ => unreachable!("checked flat strip sides"),
    }
}

fn same(a: &[Real], b: &[Real]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.to_bits() == b.to_bits())
}

fn same_option<const N: usize>(a: &Option<[Real; N]>, b: &Option<[Real; N]>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => same(a, b),
        (None, None) => true,
        _ => false,
    }
}

fn option<const N: usize>(bytes: &mut Vec<u8>, values: &Option<[Real; N]>) {
    bytes.push(u8::from(values.is_some()));
    if let Some(values) = values {
        reals(bytes, values);
    }
}

fn field(bytes: &mut Vec<u8>, values: &[Real]) {
    let bits = values[0].to_bits();
    let constant = values[1..].iter().all(|v| v.to_bits() == bits);
    bytes.push(u8::from(constant));
    reals(bytes, if constant { &values[..1] } else { values });
}

fn encode_state(bytes: &mut Vec<u8>, grid: &Grid, state: &State) {
    let rows = if Axis::Y.repeated_state(grid, state) { 1 } else { grid.ny };
    uint(bytes, rows);
    for j in 0..rows {
        let r = j * grid.nx..(j + 1) * grid.nx;
        for values in [&state.h, &state.qx, &state.qy] {
            field(bytes, &values[r.clone()]);
        }
    }
}

fn uint(bytes: &mut Vec<u8>, value: usize) {
    bytes.extend((value as u32).to_le_bytes());
}

fn string(bytes: &mut Vec<u8>, value: &str) {
    uint(bytes, value.len());
    bytes.extend(value.as_bytes());
}

fn reals(bytes: &mut Vec<u8>, values: &[Real]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

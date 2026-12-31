//! D1 boundary conditions and clock for an external interior solver.

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy, MAX_STEPS, Stop};

use super::{
    BoundaryBalance, OpenFaces, Restart,
    boundary::{Moment, Side, uses_rivers},
    flux::{Face, Flux},
    reconstruction::{BedStep, BedSteps},
    restart,
    state::{Axis, Cell, Grid},
    step::{first_order_limit, step_ratios},
};

type Row = [f64; 4];

struct Wall {
    side: Side,
    cell: usize,
    input: usize,
    output: usize,
}

struct OpenInput {
    cell: usize,
    inward: usize,
    output: usize,
}

struct Prepared {
    dt: f64,
    end: f64,
    has_waves: bool,
    balance: BoundaryBalance,
}

/// One integration clock and its physical boundary faces. The caller owns the
/// interior state, transport, friction, dry projection and numerical checks.
/// A new perimeter must be bound to the same study and absolute output period
/// as its restart, when supplied. This adapter does not support periodic seams.
pub struct Perimeter<'a> {
    study: &'a HydraulicStudy,
    grid: Grid<'a>,
    period_s: Option<u32>,
    stop: Stop,
    step: u64,
    time: f64,
    restored: Option<Vec<Row>>,
    bed: [BedSteps; 2],
    open: OpenFaces,
    open_inputs: Vec<OpenInput>,
    walls: Vec<Wall>,
    indices: Vec<u32>,
    fluxes: Vec<Row>,
    pending: Option<Prepared>,
}

impl<'a> Perimeter<'a> {
    /// Validate the study and optional restart, and precompute the perimeter
    /// layout and bed differences. There are no interior sweeps during steps.
    pub fn new(
        study: &'a HydraulicStudy,
        saved: Option<&Restart>,
        period_s: Option<u32>,
    ) -> Result<Self, String> {
        if period_s == Some(0) {
            return Err("output period must be positive".into());
        }
        study.validate().map_err(|why| why.to_string())?;
        if study.is_second_order() {
            return Err("the external solver supports only the first-order scheme".into());
        }
        if uses_rivers(study) {
            return Err(
                "the external solver does not support river inlets, river levels, normal-depth outlets or their segments"
                    .into(),
            );
        }
        if let Some(saved) = saved {
            saved.check(study, period_s)?;
        }
        let grid = Grid::new(study);
        if [Axis::X, Axis::Y]
            .into_iter()
            .flat_map(|axis| grid.sides(axis))
            .any(|side| matches!(side, Boundary::Periodic { .. }))
        {
            return Err("the external solver does not support periodic boundaries".into());
        }
        u32::try_from(grid.bed.len() - 1)
            .map_err(|_| "the grid exceeds the external cell index range")?;

        let bed = [
            BedSteps::new(&grid, Axis::X)?,
            BedSteps::new(&grid, Axis::Y)?,
        ];
        let mut open = OpenFaces::new(study, &grid);
        let mut indices = Vec::new();
        let mut walls = Vec::new();
        for side in Side::ALL {
            for cell in side_cells(&grid, side) {
                if matches!(
                    grid.boundary(side.axis(), side.high(), cell),
                    Boundary::Wall
                ) {
                    indices.push(cell as u32);
                    walls.push((side, cell));
                }
            }
        }
        for (_, [cell, inward]) in open.inputs() {
            indices.extend([cell as u32, inward as u32]);
        }
        indices.sort_unstable();
        indices.dedup();
        let slot = |cell| {
            indices
                .binary_search(&(cell as u32))
                .expect("all perimeter input cells are indexed")
        };
        let walls = walls
            .into_iter()
            .map(|(side, cell)| Wall {
                side,
                cell,
                input: slot(cell),
                output: face_slot(&grid, side, cell),
            })
            .collect();
        let open_inputs = open
            .inputs()
            .map(|(side, [cell, inward])| OpenInput {
                cell: slot(cell),
                inward: slot(inward),
                output: face_slot(&grid, side, cell),
            })
            .collect();
        let (step, time, restored) = saved.map_or((0, 0.0, None), |saved| {
            open.balance = saved.balance;
            let rows = saved
                .h
                .iter()
                .zip(&saved.qx)
                .zip(&saved.qy)
                .map(|((&h, &qx), &qy)| [h, qx, qy, 0.0])
                .collect();
            (saved.step, saved.time, Some(rows))
        });
        let fluxes = vec![[0.0; 4]; 2 * (grid.nx + grid.ny)];
        Ok(Self {
            study,
            grid,
            period_s,
            stop: study.stop,
            step,
            time,
            restored,
            bed,
            open,
            open_inputs,
            walls,
            indices,
            fluxes,
            pending: None,
        })
    }

    /// Southwest-first rows `[h, qx, qy, 0]` at construction, after dry projection.
    pub fn initial(&self) -> Vec<Row> {
        if let Some(rows) = &self.restored {
            return rows.clone();
        }
        self.study
            .h
            .iter()
            .zip(&self.study.qx)
            .zip(&self.study.qy)
            .map(|((&h, &qx), &qy)| {
                let cell = Cell { h, qx, qy }.project(self.study.dry_depth);
                [cell.h, cell.qx, cell.qy, 0.0]
            })
            .collect()
    }

    /// Southwest-first rows containing the raw and limited bed differences of
    /// the east and north faces, in the order `[dz_x, db_x, dz_y, db_y]`.
    pub fn bed(&self) -> Vec<Row> {
        (0..self.grid.bed.len())
            .map(|i| {
                let x = self.bed[0].get(i);
                let y = self.bed[1].get(i);
                [x.dz, x.db, y.dz, y.db]
            })
            .collect()
    }

    /// Ascending unique cell indices for the compact gather in `prepare`.
    pub fn indices(&self) -> &[u32] {
        &self.indices
    }

    /// Volumes and warning times from accepted steps.
    pub fn balance(&self) -> BoundaryBalance {
        self.open.balance
    }

    /// Prepare a step at the current accepted time and return its duration,
    /// exact end time, and whether the caller needs to perform transport.
    ///
    /// The caller must reduce the D1 center speeds over the same state as the
    /// gathered rows, reject invalid arithmetic and provide the true maxima of
    /// `abs(u) + sqrt(g*h)` and `abs(v) + sqrt(g*h)`. A zero pair means
    /// wholly dry. Gathered rows follow `indices()` and use the `initial()`
    /// layout. Only the gathered state can be checked here.
    pub fn prepare(
        &mut self,
        time: f64,
        cell_speeds: [f64; 2],
        edges: &[Row],
    ) -> Result<(f64, f64, bool), String> {
        self.pending = None;
        if time.to_bits() != self.time.to_bits() {
            return Err(format!("expected accepted time {}, got {time}", self.time));
        }
        let finished = match self.stop {
            Stop::Steps(count) => self.step >= count,
            Stop::Time(target) => time >= target,
        };
        if finished || self.step >= MAX_STEPS {
            return Err(format!(
                "no remaining steps at step {}, t={time}",
                self.step
            ));
        }
        let [ax, ay] = cell_speeds;
        if !ax.is_finite() || !ay.is_finite() || ax < 0.0 || ay < 0.0 || (ax == 0.0) != (ay == 0.0)
        {
            return Err(format!("invalid center CFL speeds {cell_speeds:?}"));
        }
        if edges.len() != self.indices.len() {
            return Err(format!(
                "expected {} gathered cells, got {}",
                self.indices.len(),
                edges.len()
            ));
        }
        for (&index, &[h, qx, qy, flag]) in self.indices.iter().zip(edges) {
            if !h.is_finite()
                || h < 0.0
                || !qx.is_finite()
                || !qy.is_finite()
                || flag != 0.0
                || (h <= self.study.dry_depth && (qx.to_bits() != 0 || qy.to_bits() != 0))
            {
                return Err(format!(
                    "invalid gathered state at cell {index}: {h}, {qx}, {qy}, {flag}"
                ));
            }
            let (u, v) = Cell { h, qx, qy }.velocity(self.study.dry_depth);
            let c = (self.study.gravity * h).sqrt();
            if (h > 0.0 && c == 0.0) || u.abs() + c > ax || v.abs() + c > ay {
                return Err(format!(
                    "invalid center CFL speeds {cell_speeds:?} at cell {index}"
                ));
            }
        }

        let accepted_balance = self.balance();
        let fluxes = &mut self.fluxes;
        let inputs = &self.open_inputs;
        let limits = self.open.prepare_with(
            self.study,
            Moment::At(time),
            |i, _| (cell(edges[inputs[i].cell]), edges[inputs[i].inward][0]),
            |i, _, _, flow| fluxes[inputs[i].output] = row(flow),
        );
        let proposed_balance = self.balance();
        self.open.balance = accepted_balance;
        let limits = limits?;
        let limit = first_order_limit(
            &self.grid,
            self.study.cfl,
            [ax.max(limits.speeds[0]), ay.max(limits.speeds[1])],
        )?;
        let (dt, end) = restart::window(time, self.stop, self.period_s, limits.next_knot, limit);
        if !dt.is_finite() || dt <= 0.0 || !end.is_finite() || end <= time {
            return Err(format!("time failed to advance from t={time} with dt={dt}"));
        }
        let has_waves = limit.is_some();
        if has_waves {
            step_ratios(&self.grid, dt)?;
            for wall in &self.walls {
                let axis = wall.side.axis();
                let high = wall.side.high();
                let here = cell(edges[wall.input]);
                let bed = if high {
                    self.bed[usize::from(axis == Axis::Y)].get(wall.cell)
                } else {
                    BedStep::default()
                };
                let face = Face {
                    gravity: self.study.gravity,
                    dry_depth: self.study.dry_depth,
                    bed,
                };
                let flow = face.wall_flux(here, axis, high).map_err(|why| {
                    format!(
                        "{why} at {:?} wall, cell {}: {here:?}",
                        wall.side, wall.cell
                    )
                })?;
                self.fluxes[wall.output] = row(flow);
            }
        }
        self.pending = Some(Prepared {
            dt,
            end,
            has_waves,
            balance: proposed_balance,
        });
        Ok((dt, end, has_waves))
    }

    /// Rows `[mass, normal_left, normal_right, tangent]` for the prepared
    /// transport. Sides are west, east (south to north), then south, north
    /// (west to east). Each face normal points east or north.
    pub fn fluxes(&self) -> &[Row] {
        &self.fluxes
    }

    /// Commit the prepared duration and boundary diagnostics after the caller
    /// has accepted the interior update, or after a stationary clock advance.
    pub fn accept(&mut self, dt: f64) -> Result<(), String> {
        let pending = self.pending.as_ref().ok_or("no prepared step to accept")?;
        if pending.dt.to_bits() != dt.to_bits() {
            return Err(format!(
                "expected prepared duration {}, got {dt}",
                pending.dt
            ));
        }
        let accepted = self.balance();
        self.open.balance = pending.balance;
        if pending.has_waves
            && let Err(why) = self.open.accumulate(dt)
        {
            self.open.balance = accepted;
            return Err(why);
        }
        self.time = pending.end;
        self.step += 1;
        self.pending = None;
        Ok(())
    }

    /// Start a new time interval with the same default closed grid once the
    /// current interval is complete. Keep the final state in the caller's
    /// interior solver and supply its gathered cells and speeds again.
    pub fn continue_closed(&mut self, duration: f64) -> Result<(), String> {
        if self.study.boundaries.is_some()
            || self.period_s.is_some()
            || !matches!(self.stop, Stop::Time(target) if target == self.time)
        {
            return Err("continuation requires a completed interval with default walls and no output period".into());
        }
        if !duration.is_finite() || duration <= 0.0 {
            return Err("continuation duration must be finite and positive".into());
        }
        self.stop = Stop::Time(duration);
        self.step = 0;
        self.time = 0.0;
        self.open.balance = BoundaryBalance::default();
        Ok(())
    }
}

fn side_cells(grid: &Grid, side: Side) -> impl Iterator<Item = usize> {
    let (start, count, stride) = match side {
        Side::West => (0, grid.ny, grid.nx),
        Side::East => (grid.nx - 1, grid.ny, grid.nx),
        Side::South => (0, grid.nx, 1),
        Side::North => ((grid.ny - 1) * grid.nx, grid.nx, 1),
    };
    (0..count).map(move |i| start + i * stride)
}

fn face_slot(grid: &Grid, side: Side, cell: usize) -> usize {
    match side {
        Side::West => cell / grid.nx,
        Side::East => grid.ny + cell / grid.nx,
        Side::South => 2 * grid.ny + cell % grid.nx,
        Side::North => 2 * grid.ny + grid.nx + cell % grid.nx,
    }
}

fn cell([h, qx, qy, _]: Row) -> Cell {
    Cell { h, qx, qy }
}

fn row(flow: Flux) -> Row {
    [flow.mass, flow.normal_left, flow.normal_right, flow.tangent]
}

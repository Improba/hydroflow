//! The staggered scheme on a grid divided in places. The observer receives the means over each
//! starting cell, and the fine depths beside them. See docs/contracts/fine-zones.md.

use hydroflow_model::hydraulic::{Boundary, Division, HydraulicStudy, mean, parts};

use super::{
    Exchange, Observer, Start, Stepper, conditions, end_of, is_fast, is_slow, sides_at, window,
};
use crate::{
    Real,
    base::Grid,
    divided::{Divided, Mesh, Setup, SideFace, StepInfo},
    solver2d::{BoundaryBalance, Enriched, Restart, state::State},
};

/// What a restart needs beyond the means.
#[derive(Clone, Debug, PartialEq)]
pub struct FineState {
    /// Depths in the order of the study's division.
    pub h: Vec<Real>,
    /// Speeds in the order of the faces of the divided grid.
    pub speeds: Vec<Real>,
}

impl FineState {
    pub(in crate::solver2d) fn check(
        &self,
        study: &HydraulicStudy,
        division: &Division,
        means: &[Real],
    ) -> Result<(), String> {
        let starts = division.starts([study.nx, study.ny]);
        let same =
            |k: usize| mean(&self.h[starts[k]..starts[k + 1]]).to_bits() == means[k].to_bits();
        if self.h.len() != division.h.len()
            || self.h.iter().any(|h| !(*h >= 0.0 && h.is_finite()))
            || self.speeds.iter().any(|u| !u.is_finite())
            || !(0..means.len()).all(same)
        {
            return Err("restart fine cells do not match the grid or its means".into());
        }
        Ok(())
    }
}

pub(super) struct Run<'a> {
    study: &'a HydraulicStudy,
    engine: Divided,
    /// Place of each cell of the engine in the division.
    order: Vec<usize>,
    starts: Vec<usize>,
    /// Depth and discharges of the fine cells, in the order of the division.
    fine: [Vec<Real>; 3],
    /// Their means, as the observer sees them.
    fields: State,
    balance: BoundaryBalance,
    /// Side faces where a river enters.
    rivers: Vec<SideFace>,
}

/// Value of a side face, positive when it enters.
fn inward(at: &SideFace, values: &[Real]) -> Real {
    let value = values[at.face];
    if at.side.is_multiple_of(2) {
        value
    } else {
        -value
    }
}

/// Put values given in the order of the division in that of the engine.
fn sorted(order: &[usize], values: &[Real]) -> Vec<Real> {
    order.iter().map(|&k| values[k]).collect()
}

/// Place in the division of each cell of the mesh.
pub(super) fn order(mesh: &Mesh, division: &Division, starts: &[usize]) -> Vec<usize> {
    let Grid { nx, ny, .. } = mesh.grid();
    let deepest = division.levels.iter().max().map_or(0, |level| *level);
    let span = parts([nx, ny], deepest);
    let place = |cell: &crate::divided::Cell| {
        let [i, j] = [0, 1].map(|d| cell.corner[d] / span[d]);
        let [x, y] = [0, 1].map(|d| cell.corner[d] % span[d] / cell.size[d]);
        starts[j * nx + i] + y * (span[0] / cell.size[0]) + x
    };
    mesh.cells().iter().map(place).collect()
}

impl<'a> Run<'a> {
    pub fn new(study: &'a HydraulicStudy, saved: Option<&Restart>) -> Result<Self, String> {
        let division = (study.division.as_ref()).ok_or("the study has no fine cells")?;
        let count = [study.nx, study.ny];
        let grid = Grid {
            nx: study.nx,
            ny: study.ny,
            dx: study.dx,
        };
        let mesh = Mesh::new(grid, &division.levels, [false; 2])?;
        let starts = division.starts(count);
        let order = order(&mesh, division, &starts);
        let rough = study.resolved_manning().map_err(|why| why.to_string())?;
        let mut manning = vec![0.0; division.bed.len()];
        for (k, n) in rough.iter().flatten().enumerate() {
            manning[starts[k]..starts[k + 1]].fill(*n);
        }
        let state = saved.and_then(|saved| saved.fine.as_ref());
        let depths = state.map_or(&division.h, |state| &state.h);
        let bed = sorted(&order, &division.bed);
        let h = sorted(&order, depths);
        let speeds = match (saved, state) {
            (Some(_), None) => return Err("restart without fine cells".into()),
            (_, Some(state)) => state.speeds.clone(),
            _ => {
                let q = [&division.qx, &division.qy].map(|q| sorted(&order, q));
                face_speeds(&mesh, study.dry_depth, &bed, &h, &q)
            }
        };
        let setup = Setup {
            mesh,
            bed,
            manning: sorted(&order, &manning),
            sides: sides_at(study, saved.map_or(0.0, |saved| saved.time))?,
        };
        let mut engine = Divided::new(setup, h, Some(speeds))?;
        engine.set_share(study.cfl)?;
        let (mesh, sides) = (engine.mesh(), conditions(study));
        let enters = |at: &&SideFace| {
            let along = mesh.start(at.cell)[1 - at.side / 2];
            matches!(sides[at.side].at(along), Boundary::RiverInflow { .. })
        };
        let rivers = mesh.sides().iter().filter(enters).copied().collect();
        Ok(Self {
            study,
            engine,
            order,
            starts,
            fine: [depths.clone(), division.qx.clone(), division.qy.clone()],
            fields: saved.map_or_else(|| State::initial(study), Restart::state),
            balance: saved.map_or_else(BoundaryBalance::default, |saved| saved.balance),
            rivers,
        })
    }

    /// Add the volumes of a step, side by side, from its face discharges.
    fn settle(&mut self, time: Real, info: StepInfo, start: Start) -> Result<(), String> {
        let (mesh, fluxes) = (self.engine.mesh(), self.engine.fluxes());
        let torrent = start.is_torrent(self.rivers.iter().map(|at| inward(at, fluxes)));
        let mut exchange = Exchange::default();
        for at in mesh.sides() {
            let flow = inward(at, fluxes) * mesh.length(&mesh.faces()[at.face]);
            exchange.add(at.side, mesh.start(at.cell)[1 - at.side / 2], flow);
        }
        let volumes = [info.dt * exchange.entered, info.dt * exchange.left];
        debug_assert!(
            (volumes[0] - volumes[1] - info.inflow).abs() <= 1e-9 * (volumes[0] + volumes[1]),
            "face discharges and step report disagree"
        );
        let seen = [start.slow, torrent, start.fast];
        exchange.record(self.study, &mut self.balance, time, info.dt, seen)
    }

    /// Whether water stands at a free face without leaving faster than its waves.
    fn slow_outlet(&self) -> bool {
        let (mesh, conditions) = (self.engine.mesh(), conditions(self.study));
        mesh.sides().iter().any(|at| {
            let along = mesh.start(at.cell)[1 - at.side / 2];
            matches!(conditions[at.side].at(along), Boundary::Outflow)
                && is_slow(
                    self.study,
                    self.engine.h()[at.cell],
                    inward(at, self.engine.speeds()),
                )
        })
    }

    /// Whether water enters faster than its waves under the level of a river.
    fn fast_level(&self, time: Real) -> bool {
        let (mesh, division) = (self.engine.mesh(), self.study.division.as_ref());
        mesh.sides().iter().any(|at| {
            let along = mesh.start(at.cell)[1 - at.side / 2];
            let speed = inward(at, self.engine.speeds());
            division.is_some_and(|division| {
                let bed = division.bed[self.order[at.cell]];
                is_fast(self.study, time, [at.side, along], bed, speed)
            })
        })
    }

    /// Depths, and discharges as the mean of the two sides of each fine cell, then their means.
    fn publish(&mut self) {
        let dry_depth = self.study.dry_depth;
        let Self {
            engine,
            order,
            starts,
            fine: [h, qx, qy],
            fields,
            ..
        } = self;
        let mesh = engine.mesh();
        for (&place, depth) in order.iter().zip(engine.h()) {
            h[place] = *depth;
        }
        let mut discharges = [qx, qy];
        for q in &mut discharges {
            q.fill(0.0);
        }
        for (face, flux) in mesh.faces().iter().zip(engine.fluxes()) {
            for cell in face.cells.into_iter().filter(|cell| *cell < order.len()) {
                // Two small faces on one side share it by length.
                let side = mesh.cells()[cell].size[1 - face.axis];
                let share = 0.5 * (face.length as Real / side as Real);
                let place = order[cell];
                if h[place] > dry_depth {
                    discharges[face.axis][place] += share * flux;
                }
            }
        }
        let [qx, qy] = discharges;
        for k in 0..fields.h.len() {
            let cells = starts[k]..starts[k + 1];
            fields.h[k] = mean(&h[cells.clone()]);
            let wet = fields.h[k] > dry_depth;
            fields.qx[k] = if wet { mean(&qx[cells.clone()]) } else { 0.0 };
            fields.qy[k] = if wet { mean(&qy[cells]) } else { 0.0 };
        }
    }
}

impl Stepper for Run<'_> {
    fn advance(&mut self, time: Real, period_s: Option<u32>) -> Result<Real, String> {
        self.engine.set_sides(&sides_at(self.study, time)?)?;
        let (most, end) = window(self.study, time, period_s, self.engine.h());
        let start = Start {
            slow: self.slow_outlet(),
            fast: self.fast_level(time),
            rivers: (self.rivers.iter())
                .map(|at| self.engine.h()[at.cell])
                .collect(),
        };
        let info = self.engine.step(most)?;
        let end = end_of(time, info.dt, most, end)?;
        self.settle(time, info, start)?;
        self.publish();
        Ok(end)
    }

    fn balance(&self) -> BoundaryBalance {
        self.balance
    }

    fn show(&self, step: u64, time: Real, observer: &mut impl Observer) -> Result<bool, String> {
        let extra = Enriched::with_fine(&self.fine[0], self.engine.speeds());
        observer(step, time, self.fields.fields(), self.balance, extra)
    }
}

/// Mean discharge over mean depth on each face, each cell counting for the water that it gives
/// to it. A side face takes its only cell. No water crosses a bank, as on a whole grid.
fn face_speeds(
    mesh: &Mesh,
    dry_depth: Real,
    bed: &[Real],
    h: &[Real],
    q: &[Vec<Real>; 2],
) -> Vec<Real> {
    let cells = mesh.cells();
    let speed = |face: &crate::divided::Face| {
        let inside = |cell: usize, other: usize| if cell < cells.len() { cell } else { other };
        let [a, b] = face.cells;
        let (a, b) = (inside(a, b), inside(b, a));
        let bank = |dry: usize, wet: usize| h[dry] == 0.0 && bed[dry] >= bed[wet] + h[wet];
        if h[a] + h[b] == 0.0 || bank(a, b) || bank(b, a) {
            return 0.0;
        }
        let [wa, wb] = [a, b].map(|k| cells[k].size[face.axis] as Real);
        let moved = |k: usize| {
            if h[k] > dry_depth {
                q[face.axis][k]
            } else {
                0.0
            }
        };
        (wa * moved(a) + wb * moved(b)) / (wa * h[a] + wb * h[b])
    };
    mesh.faces().iter().map(speed).collect()
}

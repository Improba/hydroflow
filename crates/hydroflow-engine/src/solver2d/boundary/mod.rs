//! Open faces use physical fluxes, never a Riemann problem with a ghost cell.
//! Walls and periodic seams use the ordinary face sweep.

mod balance;
mod fit;
mod river;
mod trace;

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy, Signal};

use super::{
    flux::Flux,
    reconstruction::minmod,
    state::{Axis, Cell, Grid, State},
    sweep::Sweep,
};
use crate::Real;
pub use balance::BoundaryBalance;
use river::River;
pub(super) use river::uses_rivers;
use trace::Trace;

#[derive(Default)]
pub(super) struct Limits {
    pub speeds: [Real; 2],
    pub next_knot: Option<Real>,
}

#[derive(Clone, Copy, Debug)]
enum Forcing {
    Closed,
    Outflow,
    Level { stage: Real, tangent: Real },
    Discharge { q: Real, tangent: Real },
    SupercriticalInflow { h: Real, q: Real, tangent: Real },
    RiverInflow { total: Real },
    RiverLevel { stage: Real },
    NormalDepth { root: Real },
}

impl Forcing {
    fn at(side: &Boundary, time: Real, limits: &mut Limits) -> Self {
        let mut read = |s: &Signal| {
            if let Some(t) = s.next_knot(time) {
                limits.next_knot = Some(limits.next_knot.map_or(t, |old| old.min(t)));
            }
            s.value_at(time)
        };
        match side {
            Boundary::Wall | Boundary::Periodic { .. } => Self::Closed,
            // Only the open faces of a partition enter this loop.
            Boundary::Outflow | Boundary::Partition { .. } => Self::Outflow,
            Boundary::Level {
                stage_m,
                tangent_m_s,
            } => Self::Level {
                stage: read(stage_m),
                tangent: read(tangent_m_s),
            },
            Boundary::Discharge {
                inflow_m2_s,
                tangent_m_s,
            } => Self::Discharge {
                q: read(inflow_m2_s),
                tangent: read(tangent_m_s),
            },
            Boundary::SupercriticalInflow {
                depth_m,
                inflow_m2_s,
                tangent_m_s,
            } => Self::SupercriticalInflow {
                h: read(depth_m),
                q: read(inflow_m2_s),
                tangent: read(tangent_m_s),
            },
            Boundary::RiverInflow { discharge_m3_s } => Self::RiverInflow {
                total: read(discharge_m3_s),
            },
            Boundary::RiverLevel { stage_m } => Self::RiverLevel {
                stage: read(stage_m),
            },
            Boundary::NormalDepth { slope } => Self::NormalDepth { root: slope.sqrt() },
            Boundary::Segments { .. } => unreachable!("each segment has its own forcing"),
        }
    }

    /// What to do when a strict condition refuses the flow.
    fn advice(self) -> &'static str {
        match self {
            Self::Level { .. } => {
                ". Use river_level, which accepts dry cells and supercritical outflow, or move the side"
            }
            Self::Discharge { .. } => {
                ". Use river_inflow, which accepts dry cells and every regime, or move the side"
            }
            _ => "",
        }
    }

    fn is_river(self) -> bool {
        matches!(
            self,
            Self::RiverInflow { .. } | Self::RiverLevel { .. } | Self::NormalDepth { .. }
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Side {
    West,
    East,
    South,
    North,
}

/// How the bed beside a face pushes at first order.
#[derive(Clone, Copy)]
enum Rise {
    /// The last difference of the bed, even if it is a step.
    Step,
    /// Rise of a smooth bed over one cell. A step would push a film with its whole
    /// height.
    Slope(Real),
    /// The same beside a level.
    Calm(Real),
}

struct OpenFace {
    side: Side,
    cell: usize,
    inward: usize,
    index: usize,
    width: Real,
    outward_flux: Real,
    free: bool,
    /// Condition in [`OpenFaces::parts`].
    part: usize,
    rough: Real,
    rise: Rise,
    /// Share of a river and the water beside the face, kept to try later data.
    unit: Real,
    seen: Input,
    /// The face is a wall for now.
    shut: bool,
}

impl Side {
    pub const ALL: [Self; 4] = [Self::West, Self::East, Self::South, Self::North];

    pub fn axis(self) -> Axis {
        match self {
            Self::West | Self::East => Axis::X,
            Self::South | Self::North => Axis::Y,
        }
    }

    pub fn high(self) -> bool {
        matches!(self, Self::East | Self::North)
    }
}

/// Push beside a level, from the plain push and the rise of the bed that bounds it.
/// The plain push amplifies ripples of a lake at rest. This one vanishes faster
/// there and agrees in uniform flow.
pub(super) fn calm(push: Real, rise: Real) -> Real {
    if push.abs() < rise.abs() {
        push * (push / rise)
    } else {
        push
    }
}

/// Water beside an open face, and the rise towards it that pushes on the cell.
#[derive(Clone, Copy)]
struct Input {
    cell: Cell,
    push: Real,
}

impl Input {
    const DRY: Self = Self {
        cell: Cell {
            h: 0.0,
            qx: 0.0,
            qy: 0.0,
        },
        push: 0.0,
    };
}

/// One condition on one side.
#[derive(Clone, Copy)]
struct Part {
    side: Side,
    index: usize,
}

impl Part {
    fn condition(self, study: &HydraulicStudy) -> &Boundary {
        let b = study
            .boundaries
            .as_ref()
            .expect("open sides have a prescription");
        let sides = [&b.west, &b.east, &b.south, &b.north];
        &sides[self.side as usize].parts()[self.index]
    }
}

#[derive(Default)]
pub(super) struct OpenFaces {
    faces: Vec<OpenFace>,
    parts: Vec<Part>,
    rivers: Vec<River>,
    units: Vec<Real>,
    pub balance: BoundaryBalance,
}

impl OpenFaces {
    pub fn new(study: &HydraulicStudy, grid: &Grid) -> Self {
        let mut result = Self::default();
        let mut starts = [0; 4];
        for side in Side::ALL {
            starts[side as usize] = result.parts.len();
            let boundary = grid.sides(side.axis())[usize::from(side.high())];
            let parts = 0..boundary.parts().len();
            result.parts.extend(parts.map(|index| Part { side, index }));
        }
        let [west, east] = grid.sides(Axis::X);
        let [south, north] = grid.sides(Axis::Y);
        let active = [west, east, south, north]
            .map(|s| !matches!(s, Boundary::Wall | Boundary::Periodic { .. }));
        if !active.contains(&true) {
            return result;
        }
        for cell in grid.blocks().flatten() {
            for side in Side::ALL {
                if !active[side as usize] {
                    continue;
                }
                let axis = side.axis();
                let (pos, len, stride) = grid.line(cell, axis);
                let high = side.high();
                if pos != (if high { len - 1 } else { 0 }) {
                    continue;
                }
                let boundary = grid.boundary(axis, high, cell);
                if matches!(boundary, Boundary::Wall) {
                    continue;
                }
                let inward = if len == 1 {
                    cell
                } else if high {
                    cell - stride
                } else {
                    cell + stride
                };
                let index = grid.faces(cell, axis)[high as usize];
                let width = match axis {
                    Axis::X => grid.dy,
                    Axis::Y => grid.dx,
                };
                let free = matches!(boundary, Boundary::Outflow);
                let along = match axis {
                    Axis::X => cell / grid.nx,
                    Axis::Y => cell % grid.nx,
                };
                let whole = grid.sides(axis)[usize::from(high)];
                let smooth = || {
                    if len < 3 {
                        return 0.0;
                    }
                    let next = if high {
                        inward - stride
                    } else {
                        inward + stride
                    };
                    let bed = &study.bed;
                    minmod(bed[cell] - bed[inward], bed[inward] - bed[next])
                };
                let rise = match boundary {
                    Boundary::RiverLevel { .. } => Rise::Calm(smooth()),
                    river if river.is_river() => Rise::Slope(smooth()),
                    _ => Rise::Step,
                };
                result.faces.push(OpenFace {
                    side,
                    cell,
                    inward,
                    index,
                    width,
                    free,
                    outward_flux: 0.0,
                    part: starts[side as usize] + whole.part_at(along),
                    rough: study.roughness_at(cell),
                    rise,
                    unit: 0.0,
                    seen: Input::DRY,
                    shut: false,
                });
            }
        }
        for (part, place) in result.parts.iter().enumerate() {
            if matches!(place.condition(study), Boundary::RiverInflow { .. }) {
                let slots = (0..result.faces.len())
                    .filter(|&slot| result.faces[slot].part == part)
                    .collect();
                let river = River::new(study, part, slots, &result.faces);
                result.rivers.push(river);
            }
        }
        result
    }

    pub fn prepare(
        &mut self,
        study: &HydraulicStudy,
        state: &State,
        time: Real,
        x: &mut Sweep,
        y: &mut Sweep,
    ) -> Result<Limits, String> {
        self.prepare_with(
            study,
            time,
            |_, [i, j]| (state.cell(i), state.h[j]),
            |_, axis, index, flow| match axis {
                Axis::X => x.store(index, flow),
                Axis::Y => y.store(index, flow),
            },
        )
    }

    /// Faces that are walls since the last preparation, by axis, side and cell.
    pub fn shut(&self) -> impl Iterator<Item = (Axis, bool, usize)> + '_ {
        let shut = self.faces.iter().filter(|face| face.shut);
        shut.map(|face| (face.side.axis(), face.side.high(), face.cell))
    }

    /// State cells used by each open face, in the reduction order.
    pub fn inputs(&self) -> impl Iterator<Item = (Side, [usize; 2])> + '_ {
        self.faces
            .iter()
            .map(|face| (face.side, [face.cell, face.inward]))
    }

    pub fn prepare_with(
        &mut self,
        study: &HydraulicStudy,
        time: Real,
        read: impl Fn(usize, [usize; 2]) -> (Cell, Real),
        store: impl FnMut(usize, Axis, usize, Flux),
    ) -> Result<Limits, String> {
        let input = |slot, face: &OpenFace| {
            let (i, j) = (face.cell, face.inward);
            let (cell, inward_depth) = read(slot, [i, j]);
            let d = study.bed[i] - study.bed[j];
            let rise = (cell.h - inward_depth) + d;
            let push = |d: Real| {
                if d.is_finite() && rise.is_finite() {
                    d.min(rise).max(0.0)
                } else {
                    Real::NAN
                }
            };
            let push = match face.rise {
                Rise::Step => push(d),
                Rise::Slope(d) => push(d),
                Rise::Calm(d) => calm(push(d), d),
            };
            Input { cell, push }
        };
        self.visit(study, time, input, store)
    }

    /// As [`Self::prepare_with`], from the cell beside each face and the rise of
    /// its water over the last half cell.
    pub fn prepare_faces(
        &mut self,
        study: &HydraulicStudy,
        time: Real,
        read: impl Fn(usize, Axis, bool) -> (Cell, Real),
        mut store: impl FnMut(Axis, usize, Flux),
    ) -> Result<Limits, String> {
        let input = |_, face: &OpenFace| {
            let (cell, push) = read(face.cell, face.side.axis(), face.side.high());
            Input { cell, push }
        };
        self.visit(study, time, input, |_, axis, index, flow| {
            store(axis, index, flow);
        })
    }

    fn visit(
        &mut self,
        study: &HydraulicStudy,
        time: Real,
        input: impl Fn(usize, &OpenFace) -> Input,
        mut store: impl FnMut(usize, Axis, usize, Flux),
    ) -> Result<Limits, String> {
        let mut limits = Limits::default();
        if self.faces.is_empty() {
            return Ok(limits);
        }
        let forcing: Vec<_> = self
            .parts
            .iter()
            .map(|part| Forcing::at(part.condition(study), time, &mut limits))
            .collect();
        for river in &self.rivers {
            let Forcing::RiverInflow { total } = forcing[river.part] else {
                unreachable!("only river inlets share a discharge");
            };
            for &slot in &river.slots {
                let seen = input(slot, &self.faces[slot]);
                self.faces[slot].seen = seen;
            }
            river.assign(study.gravity, total, &mut self.faces, &mut self.units);
        }
        for (slot, face) in self.faces.iter_mut().enumerate() {
            let side = face.side;
            let axis = side.axis();
            let sign = if side.high() { 1.0 } else { -1.0 };
            let i = face.cell;
            let input = input(slot, face);
            let Input { cell, push, .. } = input;
            let data = forcing[face.part];
            let error = |why: String| {
                format!(
                    "{side:?} boundary at cell {i}, {cell:?}, bed={}, {data:?}: {why}",
                    study.bed[i]
                )
            };
            if !push.is_finite() {
                return Err(error("nonfinite open face slope".into()));
            }
            // On a dry free outlet the interior velocity is (+0,+0).
            // Preserve the outward sign and refresh the prefilled face even
            // if the previous state was wet. Slope errors still take precedence.
            if face.free && cell.h.to_bits() == 0 {
                face.outward_flux = sign * 0.0;
                let flow = Flux {
                    mass: 0.0,
                    normal_left: 0.0,
                    normal_right: 0.0,
                    tangent: 0.0,
                };
                store(slot, axis, face.index, flow);
                continue;
            }
            if data.is_river() {
                face.seen = input;
                let (flow, speeds, loose) = face.close(study, input, data).map_err(error)?;
                store(slot, axis, face.index, flow);
                for (bound, speed) in limits.speeds.iter_mut().zip(speeds) {
                    *bound = bound.max(speed);
                }
                if loose && face.outward_flux > 0.0 {
                    self.balance.first_loose_level_s.get_or_insert(time);
                }
                continue;
            }
            let trace = Trace::new(study, i, cell, axis, sign, data)
                .map_err(|why| error(format!("{why}{}", data.advice())))?;
            let flow = trace
                .flux(sign, study.gravity, cell.h, push)
                .map_err(error)?;
            store(slot, axis, face.index, flow);
            let normal = trace.un.abs() + trace.c;
            let tangent = trace.ut.abs() + trace.c;
            let speeds = match axis {
                Axis::X => [normal, tangent],
                Axis::Y => [tangent, normal],
            };
            for (bound, speed) in limits.speeds.iter_mut().zip(speeds) {
                if !speed.is_finite() {
                    return Err(error(format!("unrepresentable CFL speed for {trace:?}")));
                }
                *bound = bound.max(speed);
            }
            face.outward_flux = trace.f;
            if face.free {
                if trace.h > 0.0 && trace.un.abs() <= trace.c {
                    self.balance.first_approximate_outflow_s.get_or_insert(time);
                }
                if trace.f < 0.0 {
                    self.balance.first_backflow_s.get_or_insert(time);
                }
            }
        }
        Ok(limits)
    }
}

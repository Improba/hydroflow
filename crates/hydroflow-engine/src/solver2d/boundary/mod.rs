//! Open faces use physical fluxes, never a Riemann problem with a ghost cell.
//! Walls and periodic seams use the ordinary face sweep.

mod trace;

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy, Signal};

use super::{
    flux::Flux,
    state::{Axis, Cell, Grid, State},
    sweep::Sweep,
};
use crate::Real;
use trace::Trace;

/// Cumulative physical boundary volumes. Inflow includes free outlet returns.
/// Warning times are the start of the first affected Euler step, in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundaryBalance {
    pub inflow_m3: Real,
    pub outflow_m3: Real,
    pub backflow_m3: Real,
    pub first_backflow_s: Option<Real>,
    pub first_approximate_outflow_s: Option<Real>,
}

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
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Side {
    West,
    East,
    South,
    North,
}

struct OpenFace {
    side: Side,
    cell: usize,
    inward: usize,
    index: usize,
    width: Real,
    outward_flux: Real,
    free: bool,
}

impl OpenFace {
    fn volume(&self, dt: Real) -> Real {
        let amount = self.outward_flux * dt;
        if amount.is_normal() || self.outward_flux == 0.0 {
            return amount * self.width;
        }
        // An extreme face width can bring a product back into range.
        let (f, ef) = libm::frexp(self.outward_flux);
        let (t, et) = libm::frexp(dt);
        let (w, ew) = libm::frexp(self.width);
        libm::scalbn(f * t * w, ef + et + ew)
    }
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

/// Water beside an open face, and the rise towards it that pushes on the cell.
struct Input {
    cell: Cell,
    push: Real,
}

#[derive(Default)]
pub(super) struct OpenFaces {
    faces: Vec<OpenFace>,
    pub balance: BoundaryBalance,
}

impl OpenFaces {
    pub fn new(grid: &Grid) -> Self {
        let mut result = Self::default();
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
                result.faces.push(OpenFace {
                    side,
                    cell,
                    inward,
                    index,
                    width,
                    free,
                    outward_flux: 0.0,
                });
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
            let push = if d.is_finite() && rise.is_finite() {
                d.min(rise).max(0.0)
            } else {
                Real::NAN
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

    /// Outward unit fluxes of the last preparation.
    pub fn fluxes(&self) -> Vec<Real> {
        self.faces.iter().map(|face| face.outward_flux).collect()
    }

    /// Account for a step whose two stages weigh the same. Each counts by itself,
    /// so that water which enters in one and leaves in the other shows as both.
    pub fn settle(
        &mut self,
        mut before: BoundaryBalance,
        first: &[Real],
        time: Real,
        dt: Real,
    ) -> Result<(), String> {
        let returns = |face: &OpenFace, flux: Real| face.free && flux < 0.0;
        if (self.faces.iter().zip(first))
            .any(|(face, &first)| returns(face, first) || returns(face, face.outward_flux))
        {
            before.first_backflow_s.get_or_insert(time);
        }
        if self.balance.first_approximate_outflow_s.is_some() {
            before.first_approximate_outflow_s.get_or_insert(time);
        }
        self.balance = before;
        self.accumulate(0.5 * dt)?;
        for (face, &first) in self.faces.iter_mut().zip(first) {
            face.outward_flux = first;
        }
        self.accumulate(0.5 * dt)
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
        let b = study
            .boundaries
            .as_ref()
            .expect("open sides have a prescription");
        let forcing =
            [&b.west, &b.east, &b.south, &b.north].map(|side| Forcing::at(side, time, &mut limits));
        for (slot, face) in self.faces.iter_mut().enumerate() {
            let side = face.side;
            let axis = side.axis();
            let sign = if side.high() { 1.0 } else { -1.0 };
            let i = face.cell;
            let Input { cell, push } = input(slot, face);
            let data = forcing[side as usize];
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
            let trace = Trace::new(study, i, cell, axis, sign, data).map_err(error)?;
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

    /// Reduce in ascending cell blocks and west, east, south, north order at corners.
    pub fn accumulate(&mut self, dt: Real) -> Result<(), String> {
        for block in self
            .faces
            .chunk_by(|a, b| a.cell / Grid::BLOCK == b.cell / Grid::BLOCK)
        {
            let mut inflow = 0.0;
            let mut outflow = 0.0;
            let mut backflow = 0.0;
            for face in block {
                let v = face.volume(dt);
                if !v.is_finite() || (v == 0.0 && face.outward_flux != 0.0) {
                    return Err(format!(
                        "unrepresentable {:?} volume at cell {}, f={}, dt={dt}, width={}",
                        face.side, face.cell, face.outward_flux, face.width
                    ));
                }
                if v < 0.0 {
                    inflow -= v;
                    if face.free {
                        backflow -= v;
                    }
                } else {
                    outflow += v;
                }
            }
            self.balance.inflow_m3 += inflow;
            self.balance.outflow_m3 += outflow;
            self.balance.backflow_m3 += backflow;
        }
        if !self.balance.inflow_m3.is_finite() || !self.balance.outflow_m3.is_finite() {
            return Err(format!(
                "nonfinite cumulative boundary volumes: {:?}",
                self.balance
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{OpenFace, Side};

    #[test]
    fn volume_preserves_a_representable_product_in_either_scaling_direction() {
        for p in [-600, 600] {
            let flux = libm::scalbn(1.0, p);
            let face = OpenFace {
                side: Side::West,
                cell: 0,
                inward: 0,
                index: 0,
                width: libm::scalbn(1.0, -p),
                outward_flux: -flux,
                free: true,
            };
            assert_eq!(face.volume(flux), -flux);
        }
    }
}

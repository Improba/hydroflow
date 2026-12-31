//! River inlets, levels and normal-depth outlets that accept dry cells (§6.3).

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy};

use super::{
    super::{
        flux::{Face, Flux},
        reconstruction::BedStep,
        state::Axis,
    },
    Forcing, Input, OpenFace, OpenFaces,
    trace::{Trace, subcritical_depth, wave},
};
use crate::Real;

/// Water of a cell in the outward normal frame, with its bed and roughness.
#[derive(Clone, Copy, Debug)]
pub(super) struct Inside {
    pub dry: Real,
    pub h: Real,
    pub un: Real,
    pub ut: Real,
    pub c: Real,
    pub wet: bool,
    pub bed: Real,
    pub rough: Real,
}

impl Inside {
    /// The interior state itself: every wave leaves.
    fn leave(self) -> Trace {
        Trace {
            h: self.h,
            un: self.un,
            ut: self.ut,
            c: self.c,
            f: self.h * self.un,
        }
    }

    /// Speed carried outward by the characteristic un + 2c.
    fn outgoing(self) -> Real {
        self.un + 2.0 * self.c
    }
}

/// What a face does with the water beside it.
pub(super) enum Closure {
    /// Exactly a mirror wall.
    Closed,
    Open(Trace),
    /// Water leaves without obeying the prescribed level.
    Loose(Trace),
}

/// Water retreats faster than it can spread: none is left at the face.
const PARTED: Trace = Trace {
    h: 0.0,
    un: 0.0,
    ut: 0.0,
    c: 0.0,
    f: 0.0,
};

/// Close one face. `unit` is its share of a river, in m²/s.
pub(super) fn close(g: Real, inside: Inside, data: Forcing, unit: Real) -> Result<Closure, String> {
    match data {
        Forcing::RiverInflow { .. } => inflow(g, inside, unit),
        Forcing::RiverLevel { stage } => level(g, inside, stage - inside.bed),
        Forcing::NormalDepth { root } => normal(g, inside, root / inside.rough),
        _ => unreachable!("only river conditions use this closure"),
    }
}

/// The prescribed mass always enters. The interior only sets its depth.
fn inflow(g: Real, inside: Inside, q: Real) -> Result<Closure, String> {
    if q <= 0.0 {
        return Ok(Closure::Closed);
    }
    let critical = critical_depth(g, q);
    let j = inside.outgoing();
    let mut h = critical;
    // Without a subcritical root the inlet is a control section.
    if inside.wet && j > (g * critical).sqrt() {
        h = subcritical_depth(g, j, q, inside.h).unwrap_or(critical);
    }
    Ok(Closure::Open(Trace {
        h,
        un: -q / h,
        ut: 0.0,
        c: wave(g, h)?,
        f: -q,
    }))
}

pub(super) fn critical_depth(g: Real, q: Real) -> Real {
    let cq = libm::cbrt(q);
    cq * (cq / libm::cbrt(g))
}

/// Exact wave relations towards the depth outside, within critical flow.
fn level(g: Real, inside: Inside, outside: Real) -> Result<Closure, String> {
    let Inside {
        h, un, ut, c, wet, ..
    } = inside;
    if !wet && outside <= inside.dry {
        return Ok(Closure::Closed);
    }
    if wet && un >= c {
        // A level below the conjugate depth cannot push a bore back inside.
        let fr = un / c;
        if outside <= 0.5 * h * ((1.0 + 8.0 * fr * fr).sqrt() - 1.0) {
            return Ok(Closure::Loose(inside.leave()));
        }
    }
    let j = inside.outgoing();
    // Below this depth the outflow is critical and no longer sees the level.
    let fall = j.max(0.0) / 3.0;
    let loose = wet && un < c && fall * fall / g > outside;
    let hb = if loose { fall * fall / g } else { outside };
    if hb <= 0.0 {
        return Ok(Closure::Open(PARTED));
    }
    let cb = wave(g, hb)?;
    let speed = if hb <= h {
        j - 2.0 * cb
    } else if wet {
        un - (hb - h) * (0.5 * g * (1.0 / hb + 1.0 / h)).sqrt()
    } else {
        -cb
    };
    let speed = speed.max(-cb);
    let trace = Trace {
        h: hb,
        un: speed,
        ut: if speed < 0.0 { 0.0 } else { ut },
        c: cb,
        f: hb * speed,
    };
    Ok(if loose {
        Closure::Loose(trace)
    } else {
        Closure::Open(trace)
    })
}

/// Manning flow at the depth that also carries the outgoing characteristic.
/// `k` is the square root of the slope over the roughness.
fn normal(g: Real, inside: Inside, k: Real) -> Result<Closure, String> {
    if !inside.wet {
        return Ok(Closure::Closed);
    }
    if inside.un >= inside.c {
        return Ok(Closure::Open(inside.leave()));
    }
    let j = inside.outgoing();
    if j <= 0.0 {
        return Ok(Closure::Open(PARTED));
    }
    let manning = |h: Real| {
        let r = libm::cbrt(h);
        k * r * r
    };
    let fall = j / 3.0;
    let (mut h, mut un) = (fall * fall / g, fall);
    if manning(h) < fall {
        // 2 c + k h^(2/3) = j grows and is convex in c, so Newton closes in
        // from above. Uniform flow starts at its root.
        h = inside.h;
        let mut c = inside.c;
        for _ in 0..50 {
            un = manning(h);
            let excess = (2.0 * c - j) + un;
            if excess.abs() <= 4.0 * Real::EPSILON * j {
                break;
            }
            c = (c - excess / (2.0 + 4.0 / 3.0 * un / c)).max(fall);
            h = c * c / g;
        }
    }
    if !(h > 0.0 && un.is_finite()) {
        return Err(format!("no normal depth for {inside:?}"));
    }
    Ok(Closure::Open(Trace {
        h,
        un,
        ut: inside.ut,
        c: wave(g, h)?,
        f: h * un,
    }))
}

/// Faces of one inlet, with what never changes about their cells.
pub(super) struct River {
    pub part: usize,
    pub slots: Vec<usize>,
    width: Real,
    /// Bed above the lowest cell, then the same in ascending order.
    bed: Vec<Real>,
    sorted: Vec<Real>,
    /// Inverse of the roughness.
    ease: Vec<Real>,
}

impl River {
    pub fn new(study: &HydraulicStudy, part: usize, slots: Vec<usize>, faces: &[OpenFace]) -> Self {
        let cells = || slots.iter().map(|&slot| faces[slot].cell);
        let low = cells()
            .map(|i| study.bed[i])
            .fold(Real::INFINITY, Real::min);
        let bed: Vec<_> = cells().map(|i| study.bed[i] - low).collect();
        let mut sorted = bed.clone();
        sorted.sort_unstable_by(Real::total_cmp);
        let mut ease: Vec<_> = cells().map(|i| 1.0 / study.roughness_at(i)).collect();
        if ease.iter().any(|e| !e.is_finite()) {
            // Conveyance needs friction everywhere. Depth alone shares the rest.
            ease.fill(1.0);
        }
        Self {
            part,
            width: slots.first().map_or(1.0, |&slot| faces[slot].width),
            slots,
            bed,
            sorted,
            ease,
        }
    }

    /// Level that holds as much water above the bed as the cells do now. Unlike
    /// the highest cell level, a film on a bank hardly moves it.
    fn still(&self, depths: Real) -> Real {
        let mut below = 0.0;
        for (count, (i, &bed)) in (1..).zip(self.sorted.iter().enumerate()) {
            below += bed;
            let level = (depths + below) / Real::from(count);
            if self.sorted.get(i + 1).is_none_or(|&next| level <= next) {
                return level;
            }
        }
        0.0
    }

    /// Level at which critical flow over the whole segment carries `q`, in m²/s
    /// summed over the faces. The sum of powers 3/2 is convex, so Newton comes
    /// down from the level of a single cell that carries everything.
    fn critical(&self, g: Real, q: Real) -> Real {
        let mut level = critical_depth(g, q);
        for _ in 0..60 {
            let (mut flow, mut slope) = (0.0, 0.0);
            for &bed in self.sorted.iter().take_while(|&&bed| bed < level) {
                let c = (g * (level - bed)).sqrt();
                flow += (level - bed) * c;
                slope += 1.5 * c;
            }
            let step = (flow - q) / slope;
            if step <= 1e-12 * level {
                break;
            }
            level -= step;
        }
        level
    }

    /// Unit discharge of each face, summing to the total of the river.
    pub fn share(&self, g: Real, total: Real, depths: Real, units: &mut Vec<Real>) {
        units.clear();
        let q = total / self.width;
        if q <= 0.0 {
            units.resize(self.bed.len(), 0.0);
            return;
        }
        let level = self.still(depths).max(self.critical(g, q));
        units.extend(self.bed.iter().zip(&self.ease).map(|(&bed, &ease)| {
            let depth = (level - bed).max(0.0);
            let r = libm::cbrt(depth);
            depth * r * r * ease
        }));
        let sum: Real = units.iter().sum();
        for unit in units {
            let part = *unit / sum;
            // Such a share is lost to rounding anyway.
            *unit = if part < 1e-30 { 0.0 } else { q * part };
        }
    }
}

impl River {
    /// Share a discharge among the faces from the water they saw.
    pub fn assign(&self, g: Real, total: Real, faces: &mut [OpenFace], units: &mut Vec<Real>) {
        let depths = self.slots.iter().map(|&slot| faces[slot].seen.cell.h).sum();
        self.share(g, total, depths, units);
        for (&slot, &unit) in self.slots.iter().zip(units.iter()) {
            faces[slot].unit = unit;
        }
    }
}

impl OpenFace {
    /// Flux and signal speeds on both axes for a river condition, and whether
    /// water leaves without obeying a level.
    pub fn close(
        &mut self,
        study: &HydraulicStudy,
        input: Input,
        data: Forcing,
    ) -> Result<(Flux, [Real; 2], bool), String> {
        let Input {
            cell,
            push,
            wall_push,
            level_push,
        } = input;
        let (g, dry) = (study.gravity, study.dry_depth);
        let (axis, high) = (self.side.axis(), self.side.high());
        let sign = if high { 1.0 } else { -1.0 };
        let (u, v) = cell.velocity(dry);
        let (un, ut) = match axis {
            Axis::X => (sign * u, v),
            Axis::Y => (sign * v, u),
        };
        let inside = Inside {
            dry,
            h: cell.h,
            un,
            ut,
            c: wave(g, cell.h)?,
            wet: cell.h > dry,
            bed: study.bed[self.cell],
            rough: self.rough,
        };
        let (trace, loose) = match close(g, inside, data, self.unit)? {
            Closure::Closed => {
                let face = Face {
                    gravity: g,
                    dry_depth: dry,
                    bed: BedStep::default(),
                };
                let mut flow = face.wall_flux(cell, axis, high)?;
                flow.normal_left += g * cell.h * wall_push;
                flow.normal_right += g * cell.h * wall_push;
                self.outward_flux = 0.0;
                return Ok((flow, axis_speeds(axis, inside.leave())?, false));
            }
            Closure::Open(trace) => (trace, false),
            Closure::Loose(trace) => (trace, true),
        };
        let push = match data {
            Forcing::RiverLevel { .. } => level_push,
            _ => push,
        };
        let flow = trace.flux(sign, g, cell.h, push)?;
        self.outward_flux = trace.f;
        Ok((flow, axis_speeds(axis, trace)?, loose))
    }
}

fn axis_speeds(axis: Axis, trace: Trace) -> Result<[Real; 2], String> {
    let normal = trace.un.abs() + trace.c;
    let tangent = trace.ut.abs() + trace.c;
    if !(normal + tangent).is_finite() {
        return Err(format!("unrepresentable CFL speed for {trace:?}"));
    }
    Ok(match axis {
        Axis::X => [normal, tangent],
        Axis::Y => [tangent, normal],
    })
}

impl OpenFaces {
    /// Shorten a step until the water that rivers bring during it obeys the
    /// Courant limit, even onto dry ground. A step takes the mean of the
    /// discharges at its start and end, so linear series and holds enter exactly.
    /// With `store`, the river faces are set to that mean. Heun steps reach it
    /// from their two stages.
    pub fn fit(
        &mut self,
        study: &HydraulicStudy,
        time: Real,
        mut limit: Option<Real>,
        window: impl Fn(Option<Real>) -> (Real, Real),
        courant: impl Fn([Real; 2]) -> Result<Option<Real>, String>,
        mut store: Option<&mut dyn FnMut(Axis, usize, Flux)>,
    ) -> Result<(Option<Real>, Real, Real), String> {
        let (mut dt, mut end) = window(limit);
        for round in 0.. {
            let mut speeds = [0.0 as Real; 2];
            for river in &self.rivers {
                let Boundary::RiverInflow { discharge_m3_s } =
                    self.parts[river.part].condition(study)
                else {
                    unreachable!("only river inlets share a discharge");
                };
                // A discharge that jumps at the end still has its value before it.
                let last = discharge_m3_s.value_at(end.next_down());
                let total = if store.is_some() {
                    0.5 * discharge_m3_s.value_at(time) + 0.5 * last
                } else {
                    last
                };
                river.assign(study.gravity, total, &mut self.faces, &mut self.units);
                for &slot in &river.slots {
                    let face = &mut self.faces[slot];
                    let kept = face.outward_flux;
                    let data = Forcing::RiverInflow { total };
                    let (flow, fast, _) = face.close(study, face.seen, data)?;
                    speeds = [speeds[0].max(fast[0]), speeds[1].max(fast[1])];
                    match &mut store {
                        Some(store) => store(face.side.axis(), face.index, flow),
                        None => face.outward_flux = kept,
                    }
                }
            }
            let Some(bound) = courant(speeds)? else { break };
            limit = Some(limit.map_or(bound, |limit| limit.min(bound)));
            if bound >= dt {
                break;
            }
            if round > 8 {
                limit = Some(bound.min(0.5 * dt));
            }
            (dt, end) = window(limit);
        }
        Ok((limit, dt, end))
    }
}

/// Unsupported cases of solvers other than the CPU ones.
pub(in super::super) fn uses_rivers(study: &HydraulicStudy) -> bool {
    study.boundaries.as_ref().is_some_and(|b| {
        [&b.west, &b.east, &b.south, &b.north]
            .iter()
            .any(|side| matches!(side, Boundary::Segments { .. }) || side.is_river())
    })
}

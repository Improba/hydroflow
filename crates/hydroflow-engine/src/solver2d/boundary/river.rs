//! River inlets, levels and normal-depth outlets that accept dry cells (§6.3).

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy};

use super::{
    super::{
        flux::{Face, Flux},
        reconstruction::BedStep,
        state::{Axis, Cell},
    },
    Forcing, Input, OpenFace,
    trace::{Trace, subcritical_depth, wave},
};
use crate::Real;

/// Froude number below which a flow counts as nearly stopped by its side.
const SLOW: Real = 0.01;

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

    /// Part of the slope beside a face that acts on the cell when `f` crosses the
    /// face. In uniform flow this is all of it. Behind an almost closed face the
    /// water cannot fall, and the slope would create energy.
    fn passes(self, f: Real) -> Real {
        let own = self.h * self.un.abs().max(SLOW * self.c);
        if f.abs() < own { f.abs() / own } else { 1.0 }
    }

    /// How far a face that lets `f` through differs from a wall. An inlet or outlet
    /// that lets almost nothing through behaves almost as one.
    fn gap(self, f: Real) -> Real {
        let least = SLOW * self.h * self.c;
        if f.abs() < least {
            f.abs() / least
        } else {
            1.0
        }
    }

    /// Depth outside below which a level has no effect.
    pub fn least_level(self, g: Real) -> Real {
        if !self.wet {
            return self.dry;
        }
        if self.un >= self.c {
            // A level below the conjugate depth cannot push a bore back inside.
            let fr = self.un / self.c;
            return 0.5 * self.h * ((1.0 + 8.0 * fr * fr).sqrt() - 1.0);
        }
        // The outflow is critical.
        let fall = self.outgoing().max(0.0) / 3.0;
        fall * fall / g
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
        Forcing::RiverLevel { stage } => level(g, inside, stage[1] - inside.bed),
        Forcing::NormalDepth { root } => normal(g, inside, root / inside.rough),
        _ => unreachable!("only river conditions use this closure"),
    }
}

/// The prescribed mass always enters. The interior only sets its depth.
fn inflow(g: Real, inside: Inside, q: Real) -> Result<Closure, String> {
    if q <= 0.0 {
        return Ok(Closure::Closed);
    }
    // Without a subcritical root the inlet is a control section.
    let critical = critical_depth(g, q);
    let mut h = critical;
    if inside.wet {
        let entering = q / inside.h;
        let closing = inside.un + entering;
        if closing > 8.0 * Real::EPSILON * (inside.un.abs() + entering + inside.c) {
            h = bore_depth(g, inside, q, critical);
        } else if inside.outgoing() > (g * critical).sqrt() {
            h = subcritical_depth(g, inside.outgoing(), q, inside.h).unwrap_or(critical);
        }
    }
    Ok(Closure::Open(Trace {
        h,
        un: -q / h,
        ut: 0.0,
        c: wave(g, h)?,
        f: -q,
    }))
}

/// Outward velocity behind a bore that runs into the cell and raises it to `h`.
fn behind_bore(g: Real, inside: Inside, h: Real) -> Real {
    inside.un - (h - inside.h) * (0.5 * g * (1.0 / h + 1.0 / inside.h)).sqrt()
}

/// Depth, at least critical, at which a discharge enters against the water of the
/// cell. The smooth relation would pile up water far above this under a fast flow.
fn bore_depth(g: Real, inside: Inside, q: Real, critical: Real) -> Real {
    let excess = |h: Real| behind_bore(g, inside, h) + q / h;
    let mut low = critical.max(inside.h);
    let most = excess(low);
    if most <= 0.0 {
        return low;
    }
    // The excess falls with depth, and at least at this rate.
    let mut high = inside.h.max(low) + (inside.un + q / low) / (0.5 * g / inside.h).sqrt();
    for _ in 0..200 {
        let middle = 0.5 * (low + high);
        if middle <= low || middle >= high {
            break;
        }
        if excess(middle) > 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    high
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
    let j = inside.outgoing();
    let least = inside.least_level(g);
    if wet && un >= c && outside <= least {
        return Ok(Closure::Loose(inside.leave()));
    }
    let loose = wet && un < c && least > outside;
    let hb = if loose { least } else { outside };
    if hb <= 0.0 {
        return Ok(Closure::Open(PARTED));
    }
    let cb = wave(g, hb)?;
    let speed = if hb <= h {
        j - 2.0 * cb
    } else if wet {
        behind_bore(g, inside, hb)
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
    /// The cell beside the face as its closure sees it.
    pub fn inside(&self, study: &HydraulicStudy, cell: Cell) -> Result<Inside, String> {
        let (g, dry) = (study.gravity, study.dry_depth);
        let sign = if self.side.high() { 1.0 } else { -1.0 };
        let (u, v) = cell.velocity(dry);
        let (un, ut) = match self.side.axis() {
            Axis::X => (sign * u, v),
            Axis::Y => (sign * v, u),
        };
        Ok(Inside {
            dry,
            h: cell.h,
            un,
            ut,
            c: wave(g, cell.h)?,
            wet: cell.h > dry,
            bed: study.bed[self.cell],
            rough: self.rough,
        })
    }

    /// Flux and signal speeds on both axes for a river condition, and whether
    /// water leaves without obeying a level.
    pub fn close(
        &mut self,
        study: &HydraulicStudy,
        input: Input,
        data: Forcing,
    ) -> Result<(Flux, [Real; 2], bool), String> {
        let Input { cell, push } = input;
        let (g, dry) = (study.gravity, study.dry_depth);
        let (axis, high) = (self.side.axis(), self.side.high());
        let sign = if high { 1.0 } else { -1.0 };
        let inside = self.inside(study, cell)?;
        let wall = Face {
            gravity: g,
            dry_depth: dry,
            bed: BedStep::default(),
        };
        let (trace, loose) = match close(g, inside, data, self.unit)? {
            Closure::Closed => {
                self.gap = 0.0;
                self.outward_flux = 0.0;
                // The waves of the cell itself count elsewhere.
                return Ok((wall.wall_flux(cell, axis, high)?, [0.0; 2], false));
            }
            Closure::Open(trace) => (trace, false),
            Closure::Loose(trace) => (trace, true),
        };
        self.gap = match data {
            Forcing::RiverLevel { .. } => 1.0,
            _ => inside.gap(trace.f),
        };
        // A slope that opposes an inlet or outlet has no uniform flow to keep.
        let held = matches!(data, Forcing::RiverLevel { .. }) || push * trace.f < 0.0;
        let push = if held {
            push * inside.passes(trace.f)
        } else {
            0.0
        };
        let mut flow = trace.flux(sign, g, cell.h, push)?;
        if self.gap < 1.0 {
            let wall = wall.wall_flux(cell, axis, high)?;
            flow.normal_left += (1.0 - self.gap) * (wall.normal_left - flow.normal_left);
            flow.normal_right += (1.0 - self.gap) * (wall.normal_right - flow.normal_right);
        }
        self.outward_flux = trace.f;
        // Water at rest on a slope would fall for as long as its own waves allow.
        let fall = if inside.wet { g * push.abs() } else { 0.0 };
        Ok((
            flow,
            axis_speeds(axis, inside, (trace, self.gap), fall.sqrt())?,
            loose,
        ))
    }
}

/// Speeds of a face and of the cell beside it, which may have no other face to
/// count them. An almost closed face adds little to that cell. `fall` is what the slope there can give to water at rest.
fn axis_speeds(
    axis: Axis,
    inside: Inside,
    (trace, gap): (Trace, Real),
    fall: Real,
) -> Result<[Real; 2], String> {
    let most = |outside: Real, own: Real| {
        let own = own.abs() + inside.c;
        own + gap * (outside.abs() + trace.c - own).max(0.0)
    };
    let (normal, tangent) = (
        most(trace.un, inside.un).max(fall),
        most(trace.ut, inside.ut),
    );
    if !(normal + tangent).is_finite() {
        return Err(format!("unrepresentable CFL speed for {trace:?}"));
    }
    Ok(match axis {
        Axis::X => [normal, tangent],
        Axis::Y => [tangent, normal],
    })
}

/// Unsupported cases of solvers other than the CPU ones.
pub(in super::super) fn uses_rivers(study: &HydraulicStudy) -> bool {
    study.boundaries.as_ref().is_some_and(|b| {
        [&b.west, &b.east, &b.south, &b.north]
            .iter()
            .any(|side| matches!(side, Boundary::Segments { .. }) || side.is_river())
    })
}

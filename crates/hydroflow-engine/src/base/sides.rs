//! Conditions of the side faces, and the ghost values that make these faces obey the interior
//! formulas. Each face has its own condition: neither a whole side nor a portion is special.

use std::collections::BTreeMap;

use super::{
    Entering, Inlet, River, Sides,
    frame::{
        Bound, DUALS, Duals, Edge, FLUX, Frame, G, MASS, MOMENTUM, SLOPE, SPEEDS, State, slot,
    },
};

/// Condition of one face of a side of the domain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Wall,
    /// Unit discharge `q >= 0` entering, m2/s. Without a speed, the water enters at `min(q / h, (g q)^(1/3))`, at most critical.
    Discharge {
        q: f64,
        speed: Option<f64>,
    },
    /// Imposed water level, m; `speed > 0` enters and serves only entering water.
    Level {
        eta: f64,
        speed: f64,
    },
    /// Outflow without pressure. Water leaves by its own speed and none enters.
    Free,
    /// As [`Self::Free`], with the weight of the water on the slope of the river after the side.
    /// Needs friction in the cell.
    Normal {
        slope: f64,
    },
    /// Level of a river, m. As [`Self::Level`], but the water that enters has the speed of the face.
    RiverLevel {
        eta: f64,
    },
    /// Torrent of unit discharge `q`, m2/s, and of this depth, m, below its critical one. A step
    /// fails where the cell inside starts it deeper than the conjugate depth: the jump would climb
    /// to the face.
    Supercritical {
        q: f64,
        depth: f64,
    },
    /// River of this number, one on a side: its faces share its discharge at each step as
    /// [`share`] does.
    River {
        river: u32,
        /// Slope of the river before the side. Without it, the level is the critical one.
        slope: Option<f64>,
        /// At the start of the step, m3/s.
        discharge: f64,
        /// How fast it changes during the step, in a straight line, m3/s2.
        rate: f64,
    },
}

impl Side {
    /// Whether the face has a speed and an equation of its own.
    pub(crate) fn moves(&self) -> bool {
        self.level().is_some() || self.drains()
    }

    /// Whether water leaves without any pressure from outside, and none enters.
    pub(crate) fn drains(&self) -> bool {
        matches!(self, Self::Free | Self::Normal { .. })
    }

    /// Level imposed beyond the face, and the speed of the water there. That of a river comes from
    /// the face.
    pub(crate) fn level(&self) -> Option<(f64, Option<f64>)> {
        match *self {
            Self::Level { eta, speed } => Some((eta, Some(speed))),
            Self::RiverLevel { eta } => Some((eta, None)),
            _ => None,
        }
    }

    /// Refuse a cell of depth `h` where an imposed torrent drowns. `along` counts the starting
    /// cells of the side. A fixed jump with one discharge on both sides, on a flat bed without
    /// friction, gives the conjugate depth.
    pub(crate) fn drowned(&self, h: f64, side: usize, along: usize) -> Result<(), String> {
        let Self::Supercritical { q, depth } = *self else {
            return Ok(());
        };
        let froude = q / depth / (G * depth).sqrt();
        let conjugate = 0.5 * depth * ((1.0 + 8.0 * froude * froude).sqrt() - 1.0);
        if h <= conjugate {
            return Ok(());
        }
        let name = ["west", "east", "south", "north"][side];
        let from = if side < 2 { "south" } else { "west" };
        Err(format!(
            "Drowned inlet, {name} side, cell {} from the {from}. {h:.4} m deep, conjugate depth \
             {conjugate:.4} m. The given depth cannot hold. Use river_inflow or move the inlet.",
            along + 1
        ))
    }

    /// Discharge imposed on the face. That of a river is not known yet.
    pub(crate) fn entering(&self) -> Option<Entering> {
        match *self {
            Self::Discharge { q, speed } => Some(Entering::new(q, speed)),
            Self::Supercritical { q, depth } => Some(Entering::new(q, Some(q / depth))),
            Self::River { .. } => Some(Entering::default()),
            _ => None,
        }
    }
}

/// Refuse a normal depth without friction to set it.
pub(crate) fn braked<'a>(mut faces: impl Iterator<Item = (&'a Side, Inlet)>) -> Result<(), String> {
    if faces.any(|(side, inlet)| matches!(side, Side::Normal { .. }) && inlet.manning <= 0.0) {
        return Err("a normal depth needs a Manning coefficient in the cells beside it".into());
    }
    Ok(())
}

/// Share of `g n^2` that brakes a free outflow. Nothing stands outside, so the face moves half the
/// depth `h` of its cell, yet that water is `h` deep: its friction term is `g n^2 |V| / (2 h^(1/3))`.
/// The passes divide by the cube root of `h / 2`, whence `2^(-4/3)`.
pub(crate) fn half_mass() -> f64 {
    0.5 * libm::cbrt(0.5)
}

/// Sign of the inward normal of a side.
pub(crate) fn inward(side: usize) -> f64 {
    if side.is_multiple_of(2) { 1.0 } else { -1.0 }
}

/// Refuse sides without a meaning. `[nx, ny]` counts the starting cells.
pub(crate) fn check([nx, ny]: [usize; 2], sides: &Sides) -> Result<(), String> {
    if sides.each_ref().map(Vec::len) != [ny, ny, nx, nx] {
        return Err("each side needs one condition per cell beside it".into());
    }
    let valid = |side: &Side| match *side {
        Side::Wall | Side::Free => true,
        Side::Discharge { q, speed } => {
            q >= 0.0 && q.is_finite() && speed.is_none_or(f64::is_finite)
        }
        Side::Level { eta, speed } => eta.is_finite() && speed.is_finite(),
        Side::RiverLevel { eta } => eta.is_finite(),
        Side::Supercritical { q, depth } => {
            depth > 0.0 && q.is_finite() && q > (G * depth).sqrt() * depth
        }
        Side::Normal { slope } => slope > 0.0 && slope.is_finite(),
        Side::River {
            slope,
            discharge,
            rate,
            ..
        } => {
            discharge >= 0.0
                && discharge.is_finite()
                && rate.is_finite()
                && slope.is_none_or(|slope| slope > 0.0 && slope.is_finite())
        }
    };
    if !sides.iter().flatten().all(valid) {
        return Err(
            "a side needs finite values, a discharge must enter and a torrent be one".into(),
        );
    }
    let mut rivers = BTreeMap::new();
    for (k, side) in sides.iter().enumerate() {
        for face in side {
            if let Side::River { river, .. } = face
                && *rivers.entry(river).or_insert((k, face)) != (k, face)
            {
                return Err("the faces of a river need one side and the same values".into());
            }
        }
    }
    Ok(())
}

/// Refuse new sides unless they are valid and each face keeps its kind.
pub(crate) fn check_change<'a>(
    count: [usize; 2],
    new: &Sides,
    old: impl Iterator<Item = &'a Side>,
) -> Result<(), String> {
    check(count, new)?;
    let same = |new: &Side, old: &Side| match (new, old) {
        (Side::Normal { slope: a }, Side::Normal { slope: b }) => a == b,
        (
            Side::River {
                river: a, slope: s, ..
            },
            Side::River {
                river: b, slope: t, ..
            },
        ) => a == b && s == t,
        _ => std::mem::discriminant(new) == std::mem::discriminant(old),
    };
    if !(new.iter().flatten().zip(old)).all(|(new, old)| same(new, old)) {
        return Err("a side face cannot change its kind during a run".into());
    }
    Ok(())
}

/// Wave speed counted by condition (C3), over `sqrt(g h)`. The fastest wave of the grid turns at
/// `2 sqrt(d g h) / dx`, and three passes follow it up to `sqrt(3) / dt`. Waves run along the `d`
/// directions in which a pressure acts somewhere: between two cells, or between a cell and a level.
pub(crate) fn wave([nx, ny]: [usize; 2], sides: &Sides) -> f64 {
    let level = |side: usize| (sides[side].iter()).any(|face| face.level().is_some());
    let along = |cells: usize, d: usize| cells > 1 || level(2 * d) || level(2 * d + 1);
    let directions = u8::from(along(nx, 0)) + u8::from(along(ny, 1));
    2.0 * (f64::from(directions) / 3.0).sqrt()
}

impl Frame {
    /// New values on faces of the same kinds. Returns whether any changes.
    pub fn replace_sides(&mut self, sides: &Sides) -> Result<bool, String> {
        let old = self.bounds.iter().map(|bound| &bound.condition);
        check_change([self.nx, self.ny], sides, old)?;
        let mut changed = false;
        for (bound, new) in self.bounds.iter_mut().zip(sides.iter().flatten()) {
            changed |= bound.condition != *new;
            bound.condition = *new;
            bound.entering = new.entering();
        }
        for river in &mut self.rivers {
            river.replace(|k| &self.bounds[k].condition);
        }
        self.set_rivers(0.0)?;
        Ok(changed)
    }

    /// Whether a river changes during the next step.
    pub fn varies(&self) -> bool {
        self.rivers.iter().any(River::varies)
    }

    /// Share the rivers between their faces for a step of `dt`.
    pub fn set_rivers(&mut self, dt: f64) -> Result<(), String> {
        for river in &self.rivers {
            river.enter(dt, |k, entering| self.bounds[k].entering = Some(entering))?;
        }
        Ok(())
    }

    /// Outside depths and speeds of the imposed levels.
    pub fn set_outside(&self, x: &mut State) {
        for bound in &self.bounds {
            if let Some((eta, speed)) = bound.condition.level() {
                let Edge { ghost, outer, .. } = bound.edge;
                x.h[ghost] = (eta - self.bed[ghost]).max(0.0);
                x.ended[ghost] = x.h[ghost];
                x.u[slot(self.w, SPEEDS, bound.axis(), outer)] =
                    bound.inward() * speed.unwrap_or(0.0);
            }
        }
    }

    /// Water of a river stands beyond its level with the speed of the face, known once the pass
    /// that gives `x` has ended.
    pub fn carry_levels(&self, x: &mut State) {
        for bound in &self.bounds {
            if matches!(bound.condition, Side::RiverLevel { .. }) {
                let at = |p: usize| slot(self.w, SPEEDS, bound.axis(), p);
                x.u[at(bound.edge.outer)] = x.u[at(bound.edge.face)];
            }
        }
    }

    /// Refuse a step that starts with a drowned torrent.
    pub fn drowned(&self, x: &State) -> Result<(), String> {
        self.bounds.iter().try_for_each(|bound| {
            let p = bound.edge.inside;
            let along = [p / self.w, p % self.w][bound.axis()] - 2;
            bound.condition.drowned(x.h[p], bound.side, along)
        })
    }

    /// Clear the speeds of the level faces that a new level leaves dry.
    pub fn stop_dry_levels(&self, x: &mut State) {
        for bound in &self.bounds {
            let Edge { ghost, inside, .. } = bound.edge;
            if bound.condition.level().is_some() && x.h[ghost] + x.h[inside] == 0.0 {
                x.u[slot(self.w, SPEEDS, bound.axis(), bound.edge.face)] = 0.0;
            }
        }
    }

    /// Level the ghost of a free outflow with the water inside: no pressure on that face. Lower it
    /// by the slope of the river for a normal depth: the pressure is then the weight of the water.
    pub fn set_outlets(&mut self, x: &State) {
        for bound in &self.bounds {
            let fall = match bound.condition {
                Side::Free => 0.0,
                Side::Normal { slope } => slope * self.dx,
                _ => continue,
            };
            let Edge { ghost, inside, .. } = bound.edge;
            self.bed[ghost] = x.h[inside] + self.bed[inside] - fall;
        }
    }

    /// Discharges beyond the side faces, and those imposed on them. A face without equation has
    /// no slope of its own, though its zero speed counts in those of its neighbours.
    pub fn set_discharges(&self, x: &State, q: &mut Duals) {
        for bound in &self.bounds {
            let Edge {
                inside,
                outer,
                face,
                ..
            } = bound.edge;
            let d = bound.axis();
            let at = |f: usize, p: usize| slot(self.w, DUALS, f, p);
            if bound.condition.moves() {
                q.data[at(FLUX + d, outer)] = q.data[at(FLUX + d, face)];
            } else {
                q.data[at(SLOPE + 2 * (1 - d) + d, face)] = 0.0;
            }
            if let Some(entering) = bound.entering {
                let sign = bound.inward();
                let speed = entering.speed_into(x.h[inside]);
                q.data[at(FLUX + d, face)] = sign * entering.q;
                q.data[at(MOMENTUM + d, face)] = sign * speed * q.data[at(MASS + d, face)];
            }
        }
    }

    /// Speed that the water of an imposed discharge carries to the opposite face. The speed of
    /// the side face stays zero. Only the opposite face reads this field, as half a slope along
    /// the axis, which a side face never has: it adds it from a low side and takes it away from
    /// a high one, so the value needs no sign.
    pub fn set_entries(&self, x: &State, q: &mut Duals) {
        for bound in &self.bounds {
            if let Some(entering) = bound.entering {
                let entry = entering.q;
                let (d, edge) = (bound.axis(), &bound.edge);
                let inner = bound.inward() * q.data[slot(self.w, DUALS, FLUX + d, edge.inner)];
                let mean = 0.5 * (entry + inner);
                let share = if mean > entry { entry / mean } else { 1.0 };
                q.data[slot(self.w, DUALS, SLOPE + 2 * d + d, edge.face)] =
                    entering.speed_into(x.h[edge.inside]) * share.sqrt();
            }
        }
    }

    /// Largest speed that the sides add to condition (C3).
    pub fn side_rate(&self, x: &State) -> f64 {
        let mut rate = 0.0_f64;
        for bound in &self.bounds {
            if let Some(entering) = bound.entering {
                rate = rate.max(entering.rate());
            }
            if let Some((_, speed)) = bound.condition.level() {
                let Edge { ghost, face, .. } = bound.edge;
                if x.h[ghost] > 0.0 {
                    let u = x.u[slot(self.w, SPEEDS, bound.axis(), face)];
                    let c = (G * x.h[ghost]).sqrt();
                    rate = rate.max(u.abs().max(speed.unwrap_or(0.0).abs()) + self.wave * c);
                }
            }
        }
        rate
    }

    /// Largest speed of the water entering through a face with an imposed discharge.
    pub fn entry_limit(&self, bound: usize) -> f64 {
        self.bounds[bound]
            .entering
            .map_or(0.0, |entering| entering.limit())
    }

    /// Unit discharges entering through the sides, summed over their faces.
    pub fn entering(&self, q: &Duals) -> f64 {
        self.bounds.iter().fold(0.0, |total, bound: &Bound| {
            let face = slot(self.w, DUALS, FLUX + bound.axis(), bound.edge.face);
            total + bound.inward() * q.data[face]
        })
    }
}

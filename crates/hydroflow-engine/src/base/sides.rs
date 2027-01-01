//! Conditions of the side faces, and the ghost values that make these faces obey the interior
//! formulas. Each face has its own condition: neither a whole side nor a portion is special.

use super::{
    Side, Sides,
    frame::{
        Bound, DUALS, Duals, Edge, FLUX, Frame, G, MASS, MOMENTUM, SLOPE, SPEEDS, State, slot,
    },
};

impl Side {
    /// Whether the face has a speed and an equation of its own.
    pub(crate) fn moves(&self) -> bool {
        matches!(self, Self::Level { .. } | Self::Free)
    }
}

/// Speed of the entering water, towards the inside.
pub(crate) fn entry_speed(q: f64, speed: Option<f64>, depth: f64) -> f64 {
    // `min` drops the undefined 0 / 0 of a zero discharge into a dry cell.
    speed.unwrap_or_else(|| (q / depth).min(libm::cbrt(G * q)))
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
    };
    if !sides.iter().flatten().all(valid) {
        return Err("a side needs finite values, and a discharge must enter".into());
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
    let kind = std::mem::discriminant::<Side>;
    if (new.iter().flatten().zip(old)).any(|(new, old)| kind(new) != kind(old)) {
        return Err("a side face cannot change its kind during a run".into());
    }
    Ok(())
}

/// Wave speed counted by condition (C3), over `sqrt(g h)`. The fastest wave of the grid turns at
/// `2 sqrt(d g h) / dx`, and three passes follow it up to `sqrt(3) / dt`. Waves run along the `d`
/// directions in which a pressure acts somewhere: between two cells, or between a cell and a level.
pub(crate) fn wave([nx, ny]: [usize; 2], sides: &Sides) -> f64 {
    let level = |side: usize| (sides[side].iter()).any(|face| matches!(face, Side::Level { .. }));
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
        }
        Ok(changed)
    }

    /// Outside depths and speeds of the imposed levels.
    pub fn set_outside(&self, x: &mut State) {
        for bound in &self.bounds {
            if let Side::Level { eta, speed } = bound.condition {
                let Edge { ghost, outer, .. } = bound.edge;
                x.h[ghost] = (eta - self.bed[ghost]).max(0.0);
                x.ended[ghost] = x.h[ghost];
                x.u[slot(self.w, SPEEDS, bound.axis(), outer)] = bound.inward() * speed;
            }
        }
    }

    /// Clear the speeds of the level faces that a new level leaves dry.
    pub fn stop_dry_levels(&self, x: &mut State) {
        for bound in &self.bounds {
            let Edge { ghost, inside, .. } = bound.edge;
            if matches!(bound.condition, Side::Level { .. }) && x.h[ghost] + x.h[inside] == 0.0 {
                x.u[slot(self.w, SPEEDS, bound.axis(), bound.edge.face)] = 0.0;
            }
        }
    }

    /// Level the ghost of a free outflow with the water inside: no pressure on that face.
    pub fn set_outlets(&mut self, x: &State) {
        for bound in &self.bounds {
            if bound.condition == Side::Free {
                let Edge { ghost, inside, .. } = bound.edge;
                self.bed[ghost] = x.h[inside] + self.bed[inside];
            }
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
            if let Side::Discharge { q: entry, speed } = bound.condition {
                let sign = bound.inward();
                let speed = entry_speed(entry, speed, x.h[inside]);
                q.data[at(FLUX + d, face)] = sign * entry;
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
            if let Side::Discharge { q: entry, speed } = bound.condition {
                let (d, edge) = (bound.axis(), &bound.edge);
                let inner = bound.inward() * q.data[slot(self.w, DUALS, FLUX + d, edge.inner)];
                let mean = 0.5 * (entry + inner);
                let share = if mean > entry { entry / mean } else { 1.0 };
                q.data[slot(self.w, DUALS, SLOPE + 2 * d + d, edge.face)] =
                    entry_speed(entry, speed, x.h[edge.inside]) * share.sqrt();
            }
        }
    }

    /// Largest speed that the sides add to condition (C3).
    pub fn side_rate(&self, x: &State) -> f64 {
        let mut rate = 0.0_f64;
        for bound in &self.bounds {
            match bound.condition {
                Side::Wall | Side::Free => {}
                Side::Discharge { q, speed } => {
                    rate = rate
                        .max(2.0 * libm::cbrt(G * q))
                        .max(speed.unwrap_or(0.0).abs());
                }
                Side::Level { speed, .. } => {
                    let Edge { ghost, face, .. } = bound.edge;
                    if x.h[ghost] > 0.0 {
                        let u = x.u[slot(self.w, SPEEDS, bound.axis(), face)];
                        let c = (G * x.h[ghost]).sqrt();
                        rate = rate.max(u.abs().max(speed.abs()) + self.wave * c);
                    }
                }
            }
        }
        rate
    }

    /// Largest speed of the water entering through a face with an imposed discharge.
    pub fn entry_limit(&self, bound: usize) -> f64 {
        match self.bounds[bound].condition {
            Side::Discharge { q, speed } => speed.map_or_else(|| libm::cbrt(G * q), f64::abs),
            _ => 0.0,
        }
    }

    /// Unit discharges entering through the sides, summed over their faces.
    pub fn entering(&self, q: &Duals) -> f64 {
        self.bounds.iter().fold(0.0, |total, bound: &Bound| {
            let face = slot(self.w, DUALS, FLUX + bound.axis(), bound.edge.face);
            total + bound.inward() * q.data[face]
        })
    }
}

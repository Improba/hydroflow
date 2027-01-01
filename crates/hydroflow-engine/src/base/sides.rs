//! Ghost values that make the side faces obey the interior formulas.

use super::frame::DUALS;
use super::{
    Side,
    frame::{Duals, Edge, FLUX, Frame, G, MASS, MOMENTUM, SPEEDS, State, slot},
};

/// Speed of the entering water, towards the inside.
pub(crate) fn entry_speed(q: f64, speed: Option<f64>, depth: f64) -> f64 {
    // `min` drops the undefined 0 / 0 of a zero discharge into a dry cell.
    speed.unwrap_or_else(|| (q / depth).min(libm::cbrt(G * q)))
}

/// Direction of a side and sign of its inward normal.
fn axis(side: usize) -> (usize, f64) {
    (side / 2, if side.is_multiple_of(2) { 1.0 } else { -1.0 })
}

impl Frame {
    /// Outside depths and speeds of the imposed levels.
    pub fn set_outside(&self, x: &mut State) {
        for side in 0..4 {
            if let Side::Level { eta, speed } = self.sides[side] {
                let (d, sign) = axis(side);
                for Edge { ghost, outer, .. } in self.edges(side) {
                    x.h[ghost] = (eta - self.bed[ghost]).max(0.0);
                    x.ended[ghost] = x.h[ghost];
                    x.u[slot(self.w, SPEEDS, d, outer)] = sign * speed;
                }
            }
        }
    }

    /// Clear the speeds of the level faces that a new level leaves dry.
    pub fn stop_dry_levels(&self, x: &mut State) {
        for side in 0..4 {
            if let Side::Level { .. } = self.sides[side] {
                for Edge {
                    ghost,
                    inside,
                    face,
                    ..
                } in self.edges(side)
                {
                    if x.h[ghost] + x.h[inside] == 0.0 {
                        x.u[slot(self.w, SPEEDS, side / 2, face)] = 0.0;
                    }
                }
            }
        }
    }

    /// Level the ghost of a free outflow with the water inside: no pressure on that face.
    pub fn set_outlets(&mut self, x: &State) {
        for side in 0..4 {
            if self.sides[side] == Side::Free {
                for Edge { ghost, inside, .. } in self.edges(side) {
                    self.bed[ghost] = x.h[inside] + self.bed[inside];
                }
            }
        }
    }

    /// Discharges beyond the side faces, and those imposed on them.
    pub fn set_discharges(&self, x: &State, q: &mut Duals) {
        for side in 0..4 {
            let (d, sign) = axis(side);
            let at = |f: usize, p: usize| slot(self.w, DUALS, f + d, p);
            match self.sides[side] {
                Side::Wall => {}
                Side::Discharge { q: entry, speed } => {
                    for Edge { inside, face, .. } in self.edges(side) {
                        let speed = entry_speed(entry, speed, x.h[inside]);
                        q.data[at(FLUX, face)] = sign * entry;
                        q.data[at(MOMENTUM, face)] = sign * speed * q.data[at(MASS, face)];
                    }
                }
                Side::Level { .. } | Side::Free => {
                    for Edge { outer, face, .. } in self.edges(side) {
                        q.data[at(FLUX, outer)] = q.data[at(FLUX, face)];
                    }
                }
            }
        }
    }

    /// Speed carried into the first cell by an imposed discharge. It replaces the zero speed of
    /// that face once the step limit is known.
    pub fn set_entries(&self, x: &mut State, q: &Duals) {
        for side in 0..4 {
            if let Side::Discharge { q: entry, speed } = self.sides[side] {
                let (d, sign) = axis(side);
                for edge in self.edges(side) {
                    let inner = sign * q.data[slot(self.w, DUALS, FLUX + d, edge.inner)];
                    let mean = 0.5 * (entry + inner);
                    let share = if mean > entry { entry / mean } else { 1.0 };
                    x.u[slot(self.w, SPEEDS, d, edge.face)] =
                        sign * entry_speed(entry, speed, x.h[edge.inside]) * share.sqrt();
                }
            }
        }
    }

    /// Largest speed that the sides add to condition (C3).
    pub fn side_rate(&self, x: &State, wave: f64) -> f64 {
        let mut rate = 0.0_f64;
        for side in 0..4 {
            match self.sides[side] {
                Side::Wall | Side::Free => {}
                Side::Discharge { q, speed } => {
                    rate = rate
                        .max(2.0 * libm::cbrt(G * q))
                        .max(speed.unwrap_or(0.0).abs());
                }
                Side::Level { speed, .. } => {
                    for Edge { ghost, face, .. } in self.edges(side) {
                        if x.h[ghost] > 0.0 {
                            let u = x.u[slot(self.w, SPEEDS, side / 2, face)];
                            let c = (G * x.h[ghost]).sqrt();
                            rate = rate.max(u.abs().max(speed.abs()) + wave * c);
                        }
                    }
                }
            }
        }
        rate
    }

    /// Unit discharges entering through the sides, summed over their faces.
    pub fn entering(&self, q: &Duals) -> f64 {
        let mut total = 0.0;
        for side in 0..4 {
            let (d, sign) = axis(side);
            for edge in self.edges(side) {
                total += sign * q.data[slot(self.w, DUALS, FLUX + d, edge.face)];
            }
        }
        total
    }
}

//! Energy and water balance of one step, added term by term, never as a difference of energies.

use super::{
    Side,
    flow::{State, Step, cross_fluxes, entry_speed, upwind},
    frame::{G, Kind},
    rows::Work,
};

/// Per unit of cell area, like the energy: `E - E^n + loss = work`, `sum(h - h^n) = inflow`.
#[derive(Clone, Copy, Default)]
pub(super) struct Balance {
    pub loss: f64,
    pub work: f64,
    pub inflow: f64,
}

pub(super) fn balance(step: &Step, work: &Work, x: &State) -> Balance {
    let mut total = Balance::default();
    // Rows are added in order: the sum does not depend on the number of threads.
    for range in step.active.rows.windows(2) {
        let mut row = Balance::default();
        for &p in &step.active.cells[range[0]..range[1]] {
            let p = p as usize;
            for d in 0..2 {
                step.face_balance(work, x, p, d, &mut row);
            }
            if step.frame.inside(p) {
                row.loss += 0.5 * G * (x.h[p] - step.old.h[p]).powi(2);
                for d in 0..2 {
                    let (um, up) = (x.u[p - step.frame.stride(d)][d], x.u[p][d]);
                    let carried = &work.transport[p][d];
                    row.loss += step.lam * (um - up) * (carried.t - 0.5 * carried.g * (um + up));
                }
            }
        }
        total.loss += row.loss;
        total.work += row.work;
        total.inflow += row.inflow;
    }
    for side in 0..4 {
        for (ghost, inside) in step.frame.side_cells(side) {
            step.side_balance(work, x, side, ghost, inside, &mut total);
        }
    }
    total
}

impl Step<'_> {
    /// Losses on a face: inertia, friction, blocked pressure and transverse transport.
    fn face_balance(&self, work: &Work, x: &State, p: usize, d: usize, sum: &mut Balance) {
        if !self.frame.kind[p][d].moves() {
            return;
        }
        let (s, t, e) = (self.frame.stride(d), self.frame.stride(1 - d), 1 - d);
        let (u, before) = (x.u[p][d], self.old.u[p][d]);
        let old_mass = 0.5 * (self.old.h[p] + self.old.h[p + s]);
        sum.loss += 0.5 * old_mass * (u - before).powi(2);
        let face = &work.rows[p].face[d];
        sum.loss += face.kf * face.speed * u * u;
        if !matches!(self.frame.kind[p][d], Kind::Free(_)) {
            let lack = 0.5 * (x.h[p] + x.h[p + s]) - work.flux[p][d].a;
            sum.loss += self.lam * lack * (u * self.slope(x, p, d)).max(0.0);
        }
        let (above, below) = cross_fluxes(&work.flux, p, s, t, e);
        // Each edge between two aligned faces is counted once, from its low side.
        let next = x.u[p + t][d];
        if self.frame.kind[p + t][d].moves() {
            sum.loss += 0.5 * self.lam * above.abs() * (next - u).powi(2);
        } else {
            self.edge(above, u, sum);
        }
        if !self.frame.kind[p - t][d].moves() {
            self.edge(-below, u, sum);
        }
    }

    /// Water crossing a side leaves with its tangential velocity and enters without any.
    fn edge(&self, outward: f64, u: f64, sum: &mut Balance) {
        if outward > 0.0 {
            sum.work -= 0.5 * self.lam * upwind(outward, u, 0.0).0 * u;
        } else {
            sum.loss -= 0.5 * self.lam * outward * u * u;
        }
    }

    fn side_balance(
        &self,
        work: &Work,
        x: &State,
        side: usize,
        ghost: usize,
        inside: usize,
        sum: &mut Balance,
    ) {
        let (d, face) = (side / 2, ghost.min(inside));
        let u = x.u[face][d];
        let sign = if side % 2 == 1 { 1.0 } else { -1.0 };
        let out = sign * work.flux[face][d].f;
        let bed = self.frame.bed[inside];
        let (head, speed) = match self.frame.sides[side] {
            Side::Wall => return,
            Side::Free => (G * (x.h[inside] + bed), u),
            Side::Discharge { q, speed } => {
                let speed = entry_speed(q, speed, x.h[inside]).0;
                sum.loss -= 0.5 * self.lam * out * speed * speed;
                (G * (x.h[inside] + bed), speed)
            }
            Side::Level { speed, .. } => {
                let given = -sign * speed;
                let head = G * (x.h[ghost] + bed);
                if out < 0.0 {
                    sum.loss -= 0.5 * self.lam * out * (u - given).powi(2);
                    (head, given)
                } else {
                    (head, u)
                }
            }
        };
        sum.work -= self.lam * out * (head + 0.5 * speed * speed);
        sum.inflow -= self.lam * out;
    }
}

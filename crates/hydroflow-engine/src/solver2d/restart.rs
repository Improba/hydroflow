//! Accepted solver state, independent of the checkpoint storage format.

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy, MAX_STEPS, Scheme, Stop};

use super::{BoundaryBalance, EnrichedState, FineState, OpeningState, state::State};
use crate::Real;

/// A snapshot at an observation boundary. Discharges include the dry projection.
/// The caller binds the snapshot to the same study, build and output period.
#[derive(Clone, Debug, PartialEq)]
pub struct Restart {
    pub step: u64,
    pub time: Real,
    pub h: Vec<Real>,
    pub qx: Vec<Real>,
    pub qy: Vec<Real>,
    pub balance: BoundaryBalance,
    /// Present exactly when the study asks for enrichment.
    pub enriched: Option<EnrichedState>,
    /// Speeds on the faces crossed by x, then by y. Present exactly with the staggered scheme.
    pub faces: Option<[Vec<Real>; 2]>,
    /// Present exactly when the study declares structures.
    pub openings: Option<OpeningState>,
    /// Present exactly when the grid is divided, in place of `faces`.
    pub fine: Option<FineState>,
}

impl Restart {
    /// Check the study and the invariants of an unfinished run. This does
    /// not authenticate the snapshot or replay the preceding trajectory.
    pub fn validate(&self, study: &HydraulicStudy, period_s: Option<u32>) -> Result<(), String> {
        study.validate().map_err(|error| error.to_string())?;
        self.check(study, period_s)
    }

    pub(super) fn check(
        &self,
        study: &HydraulicStudy,
        period_s: Option<u32>,
    ) -> Result<(), String> {
        let finished = match study.stop {
            Stop::Steps(count) => self.step >= count,
            Stop::Time(target) => self.time >= target,
        };
        if self.step >= MAX_STEPS || finished {
            return Err(format!(
                "restart has no remaining steps at step {}, t={}",
                self.step, self.time
            ));
        }
        // Each update must advance by at least one representable time and
        // cannot cross an output time. Only step zero may have time zero.
        if !self.time.is_finite()
            || self.time.is_sign_negative()
            || self.time.to_bits() < self.step
            || (self.step == 0 && self.time != 0.0)
            || period_s.is_some_and(|p| p == 0 || self.time > self.step as Real * Real::from(p))
        {
            return Err(format!(
                "invalid restart clock at step {}, t={}, period={period_s:?}",
                self.step, self.time
            ));
        }
        self.check_balance(study)?;
        self.check_fields(study)?;
        self.check_faces(study)?;
        match (&self.fine, &study.division) {
            (Some(state), Some(division)) => state.check(study, division, &self.h)?,
            (None, None) => {}
            _ => return Err("restart fine cells differ from the study".into()),
        }
        match &self.openings {
            Some(state) if !study.structures.is_empty() => {
                state.check(study, self.step, self.time)?
            }
            None if study.structures.is_empty() => {}
            _ => return Err("restart structures differ from the study".into()),
        }
        let wanted = study.scheme.as_ref().and_then(|s| s.enrichment()).is_some();
        match &self.enriched {
            Some(state) if wanted => state.check(study),
            None if !wanted => Ok(()),
            _ => Err("restart enrichment differs from the study".into()),
        }
    }

    fn check_faces(&self, study: &HydraulicStudy) -> Result<(), String> {
        let wanted = matches!(study.scheme, Some(Scheme::Staggered {})) && study.division.is_none();
        let Some([u, v]) = &self.faces else {
            return if wanted {
                Err("restart of the staggered scheme needs its face speeds".into())
            } else {
                Ok(())
            };
        };
        let (nx, ny) = (study.nx, study.ny);
        if !wanted {
            return Err("restart face speeds differ from the study".into());
        }
        if u.len() != (nx + 1) * ny || v.len() != nx * (ny + 1) {
            return Err("restart face speeds do not match the grid".into());
        }
        if u.iter().chain(v).any(|speed| !speed.is_finite()) {
            return Err("restart face speeds must be finite".into());
        }
        Ok(())
    }

    fn check_balance(&self, study: &HydraulicStudy) -> Result<(), String> {
        let b = self.balance;
        let mut free = false;
        let mut inlet = false;
        let mut level = false;
        let mut river = false;
        let mut stage = false;
        let mut normal = false;
        if let Some(sides) = &study.boundaries {
            let sides = [&sides.west, &sides.east, &sides.south, &sides.north];
            for side in sides.into_iter().flat_map(|side| side.parts()) {
                free |= matches!(side, Boundary::Outflow);
                inlet |= matches!(
                    side,
                    Boundary::Discharge { .. } | Boundary::SupercriticalInflow { .. }
                );
                level |= matches!(side, Boundary::Level { .. });
                river |= matches!(side, Boundary::RiverInflow { .. });
                stage |= matches!(side, Boundary::RiverLevel { .. });
                normal |= matches!(side, Boundary::NormalDepth { .. });
            }
        }
        let volumes = [b.inflow_m3, b.outflow_m3, b.backflow_m3];
        let late = |t: Real| {
            !t.is_finite() || t.is_sign_negative() || t >= self.time || (self.step == 1 && t != 0.0)
        };
        let warnings = [b.first_backflow_s, b.first_approximate_outflow_s];
        if volumes
            .iter()
            .any(|v| !v.is_finite() || v.is_sign_negative())
            || b.backflow_m3 > b.inflow_m3
            || (b.backflow_m3 > 0.0) != b.first_backflow_s.is_some()
            || (self.step == 0 && b != BoundaryBalance::default())
            || (!inlet && !level && !river && !stage && b.inflow_m3 != b.backflow_m3)
            || (inlet && self.step > 0 && b.inflow_m3 == 0.0)
            || (!free && !level && !stage && !normal && b.outflow_m3 != 0.0)
            || warnings.into_iter().flatten().any(|t| !free || late(t))
            || b.first_loose_level_s.is_some_and(|t| !stage || late(t))
            || b.torrential_inflow_s.is_some_and(|[first, last]| {
                let staggered = matches!(study.scheme, Some(Scheme::Staggered {}));
                !(staggered && river && first <= last) || late(first) || late(last)
            })
            || b.first_torrential_level_s.is_some_and(|t| {
                !(stage && matches!(study.scheme, Some(Scheme::Staggered {}))) || late(t)
            })
            || !self.meetings_fit(study, late)
        {
            return Err(format!(
                "invalid restart boundary balance at t={}: {b:?}",
                self.time
            ));
        }
        Ok(())
    }

    /// Whether each meeting of inflow and outflow could have been recorded before this state.
    fn meetings_fit(&self, study: &HydraulicStudy, late: impl Fn(Real) -> bool) -> bool {
        let b = self.balance;
        let staggered = matches!(study.scheme, Some(Scheme::Staggered {}));
        let crossed = b.inflow_m3 > 0.0 && b.outflow_m3 > 0.0;
        let sides = study.boundaries.as_ref();
        let sides = sides.map(|b| [&b.west, &b.east, &b.south, &b.north]);
        (b.first_meetings.iter().enumerate()).all(|(side, meeting)| {
            meeting.is_none_or(|meeting| {
                let count = sides.map_or(0, |sides| sides[side].parts().len());
                let parts = match meeting.parts {
                    Some(parts) => count > 1 && parts.iter().all(|&part| (part as usize) < count),
                    None => count == 1,
                };
                let within = |volume: Real, total| (0.0..=total).contains(&volume);
                let [entered, left] = meeting.volumes_m3;
                let volumes = within(entered, b.inflow_m3) && within(left, b.outflow_m3);
                staggered && crossed && parts && volumes && !late(meeting.time_s)
            })
        })
    }

    fn check_fields(&self, study: &HydraulicStudy) -> Result<(), String> {
        let cells = study.bed.len();
        for (name, values) in [("h", &self.h), ("qx", &self.qx), ("qy", &self.qy)] {
            if values.len() != cells {
                return Err(format!(
                    "restart {name} must have {cells} values, found {}",
                    values.len()
                ));
            }
        }
        for i in 0..cells {
            let (h, x, y) = (self.h[i], self.qx[i], self.qy[i]);
            if !h.is_finite() || h < 0.0 || !x.is_finite() || !y.is_finite() {
                return Err(format!(
                    "invalid restart state at cell {i}: h={h}, qx={x}, qy={y}"
                ));
            }
            if h <= study.dry_depth && (x.to_bits() != 0 || y.to_bits() != 0) {
                return Err(format!(
                    "restart discharges must be positive zero at inactive cell {i}"
                ));
            }
            if h > study.dry_depth && (!(x / h).is_finite() || !(y / h).is_finite()) {
                return Err(format!("invalid restart velocity at cell {i}"));
            }
            if self.step == 0
                && (h.to_bits() != study.h[i].to_bits()
                    || (h > study.dry_depth
                        && (x.to_bits() != study.qx[i].to_bits()
                            || y.to_bits() != study.qy[i].to_bits())))
            {
                return Err(format!(
                    "restart step zero differs from the initial state at cell {i}"
                ));
            }
        }
        Ok(())
    }

    pub(super) fn state(&self) -> State {
        State {
            h: self.h.clone(),
            qx: self.qx.clone(),
            qy: self.qy.clone(),
        }
    }
}

/// Clip an update to the next absolute event. Keep the CFL step itself
/// when unclipped, and use the exact event time when shortening a step.
pub(super) fn window(
    time: Real,
    stop: Stop,
    period_s: Option<u32>,
    knot: Option<Real>,
    limit: Option<Real>,
) -> (Real, Real) {
    // With no wave speed the stationary clock advances to a time target,
    // or by one second for a steps-only request.
    let (mut target, stationary_dt) = match stop {
        Stop::Time(t) => (t, Real::INFINITY),
        Stop::Steps(_) => (Real::INFINITY, 1.0),
    };
    if let Some(t) = knot {
        target = target.min(t);
    }
    if let Some(period) = period_s {
        // MAX_STEPS times any u32 period is less than 2^53. Integer
        // division avoids rounding up a time one ulp below an output.
        let p = u64::from(period);
        let next = (time as u64 / p + 1) * p;
        target = target.min(next as Real);
    }
    let dt = limit.unwrap_or(stationary_dt);
    if target - time <= dt {
        (target - time, target)
    } else {
        (dt, time + dt)
    }
}

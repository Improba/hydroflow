//! Face states and admissible regimes in the outward normal frame (§6.1).

use super::super::{flux::Flux, state::Cell};
use super::{Axis, Forcing, HydraulicStudy};
use crate::Real;

#[derive(Debug)]
pub(super) struct Trace {
    pub h: Real,
    pub un: Real,
    pub ut: Real,
    pub c: Real,
    pub f: Real,
}

pub(super) fn wave(g: Real, h: Real) -> Result<Real, String> {
    let c = (g * h).sqrt();
    if !c.is_finite() || (h > 0.0 && c == 0.0) {
        return Err(format!("invalid wave speed {c} at h={h}"));
    }
    Ok(c)
}

impl Trace {
    pub fn new(
        study: &HydraulicStudy,
        i: usize,
        cell: Cell,
        axis: Axis,
        sign: Real,
        data: Forcing,
    ) -> Result<Self, String> {
        let g = study.gravity;
        let (u, v) = cell.velocity(study.dry_depth);
        let (w, t) = match axis {
            Axis::X => (sign * u, v),
            Axis::Y => (sign * v, u),
        };
        let c = wave(g, cell.h)?;
        if !w.is_finite() || !t.is_finite() {
            return Err(format!("invalid interior velocity un={w}, ut={t}"));
        }
        if matches!(data, Forcing::Outflow) {
            return Ok(Self {
                h: cell.h,
                un: w,
                ut: t,
                c,
                f: cell.h * w,
            });
        }
        let active = |h: Real| {
            if h.is_finite() && h > study.dry_depth {
                Ok(())
            } else {
                Err(format!(
                    "requires active depth h={h} > dry_depth={}",
                    study.dry_depth
                ))
            }
        };
        active(cell.h).map_err(|why| format!("interior {why}"))?;
        let supercritical = matches!(data, Forcing::SupercriticalInflow { .. });
        let regime = |un: Real, c: Real| {
            if supercritical {
                if !un.is_finite() || un >= -c {
                    return Err(format!("requires supercritical inflow, un={un}, c={c}"));
                }
            } else if !un.is_finite() || un.abs() >= c {
                return Err(format!("requires subcritical flow, un={un}, c={c}"));
            }
            Ok(())
        };
        regime(w, c).map_err(|why| format!("interior {why}"))?;
        let j = w + 2.0 * c;
        let inlet = |h: Real, q: Real, tangent: Real| {
            active(h)?;
            let un = -q / h;
            if un >= 0.0 {
                return Err(format!("invalid inflow velocity un={un} at h={h}"));
            }
            Ok(Self {
                h,
                c: wave(g, h)?,
                un,
                ut: tangent,
                f: -q,
            })
        };
        let result = match data {
            Forcing::Level { stage, tangent } => {
                let h = stage - study.bed[i];
                active(h)?;
                let c = wave(g, h)?;
                let un = j - 2.0 * c;
                Self {
                    h,
                    c,
                    un,
                    ut: if un < 0.0 { tangent } else { t },
                    f: h * un,
                }
            }
            Forcing::Discharge { q, tangent } => {
                inlet(subcritical_depth(g, j, q, cell.h)?, q, tangent)?
            }
            Forcing::SupercriticalInflow { h, q, tangent } => inlet(h, q, tangent)?,
            _ => unreachable!("only prescribed open faces use this closure"),
        };
        regime(result.un, result.c).map_err(|why| format!("trace {result:?} {why}"))?;
        Ok(result)
    }

    /// The grid face orientation reverses mass and tangential flux at
    /// low sides. The normal momentum flux includes two sign changes.
    pub fn flux(&self, sign: Real, g: Real, interior: Real, rise: Real) -> Result<Flux, String> {
        let mass = sign * self.f;
        let normal = self.f * self.un + 0.5 * g * self.h * self.h + g * interior * rise;
        let tangent = mass * self.ut;
        if !mass.is_finite()
            || !normal.is_finite()
            || !tangent.is_finite()
            || (mass == 0.0 && self.un != 0.0)
        {
            return Err(format!(
                "unrepresentable physical flux for {self:?}, rise={rise}"
            ));
        }
        Ok(Flux {
            mass,
            normal_left: normal,
            normal_right: normal,
            tangent,
        })
    }
}

/// Solve 2 sqrt(g h) - q/h = J. The residual is strictly increasing.
/// Start at the interior depth to preserve uniform flow without iteration.
pub(super) fn subcritical_depth(g: Real, j: Real, q: Real, interior: Real) -> Result<Real, String> {
    let cq = libm::cbrt(q);
    let critical = cq * (cq / libm::cbrt(g));
    let mut hi = (j / g) * j;
    if !hi.is_finite() || hi <= critical || j <= (g * critical).sqrt() || q / hi >= j {
        return Err(format!(
            "no representable subcritical inflow bracket for J={j}, q={q}, h_critical={critical}, upper={hi}"
        ));
    }
    // A positive discharge implies c > J/2. This lower bound keeps
    // the bracket within a factor of four even for tiny inflows.
    let mut lo = critical.max(0.25 * hi);
    let mut h = interior.clamp(lo, hi);
    for _ in 0..64 {
        let c = wave(g, h)?;
        let speed = q / h;
        let residual = (2.0 * c - j) - speed;
        if !residual.is_finite() {
            return Err(format!("invalid discharge residual at h={h}, J={j}, q={q}"));
        }
        // Allow roundoff of g h, sqrt, division and the two subtractions.
        let roundoff = 5.0 * Real::EPSILON * (2.0 * c + j + speed);
        if h > critical && speed < c && residual.abs() <= roundoff {
            return Ok(h);
        }
        if residual < 0.0 {
            lo = h;
        } else {
            hi = h;
        }
        let next = h - h * (residual / (c + speed));
        h = if lo < next && next < hi {
            next
        } else {
            lo + 0.5 * (hi - lo)
        };
    }
    Err(format!(
        "failed discharge solve for J={j}, q={q}, bracket=[{lo}, {hi}]"
    ))
}

#[cfg(test)]
mod tests {
    use super::subcritical_depth;

    #[test]
    fn newton_recovers_an_inlet_deeper_than_the_interior() {
        // At h = 25/16, c = 5/2 and q/h = 1 give J = 4.
        let h = subcritical_depth(4.0, 4.0, 25.0 / 16.0, 1.0).unwrap();
        assert_eq!(h, 25.0 / 16.0);
    }

    #[test]
    fn near_critical_inflow_requires_a_strictly_subcritical_trace() {
        // At g=4 and J=4 the critical discharge is 16. Both sides
        // of the limit remain distinct at this binary64 spacing.
        let delta = libm::scalbn(1.0, -40);
        let q = 16.0 - delta;
        let h = subcritical_depth(4.0, 4.0, q, 1.0).unwrap();
        assert!(q / h < (4.0 * h).sqrt());
        assert!(subcritical_depth(4.0, 4.0, 16.0 + delta, 1.0).is_err());
    }
}

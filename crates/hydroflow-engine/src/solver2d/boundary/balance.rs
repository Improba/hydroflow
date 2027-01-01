//! Volumes that cross the open faces and first times of what a reader must know.

use super::{super::state::Grid, OpenFace, OpenFaces};
use crate::Real;

/// Cumulative physical boundary volumes. Inflow includes free outlet returns.
/// Warning times are the start of the first affected Euler step, in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundaryBalance {
    pub inflow_m3: Real,
    pub outflow_m3: Real,
    pub backflow_m3: Real,
    pub first_backflow_s: Option<Real>,
    pub first_approximate_outflow_s: Option<Real>,
    /// Water left over a [`Boundary::RiverLevel`] without obeying it.
    pub first_loose_level_s: Option<Real>,
    /// First and last steps that started with water shallower than the critical depth of what
    /// enters by a [`Boundary::RiverInflow`], with the staggered scheme.
    pub torrential_inflow_s: Option<[Real; 2]>,
    /// First step that started with water entering faster than its waves under a
    /// [`Boundary::RiverLevel`], with the staggered scheme, which then sets the discharge alone.
    pub first_torrential_level_s: Option<Real>,
    /// First meeting on the west, east, south and north sides, with the staggered scheme.
    pub first_meetings: [Option<Meeting>; 4],
}

/// Water that entered through a face and left through the next one on the same side, by their mean
/// discharges over one step. These are the discharges that the volumes add up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meeting {
    /// Start of the step, s.
    pub time_s: Real,
    /// Entering then leaving position in [`Boundary::parts`], on a side with several conditions.
    pub parts: Option<[u32; 2]>,
    /// Volumes that entered by one face and left by the other in this step.
    pub volumes_m3: [Real; 2],
}

impl OpenFace {
    /// Volume of a flux through this face, with its sign.
    fn volume(&self, flux: Real, dt: Real) -> Real {
        let amount = flux * dt;
        if amount.is_normal() || flux == 0.0 {
            return amount * self.width;
        }
        // An extreme face width can bring a product back into range.
        let (f, ef) = libm::frexp(flux);
        let (t, et) = libm::frexp(dt);
        let (w, ew) = libm::frexp(self.width);
        libm::scalbn(f * t * w, ef + et + ew)
    }
}

impl OpenFaces {
    /// Outward unit fluxes of the last preparation, each with the part that went
    /// the other way, which is not negative.
    pub fn fluxes(&self) -> Vec<[Real; 2]> {
        let fluxes = self.faces.iter();
        fluxes
            .map(|face| [face.outward_flux, face.turned])
            .collect()
    }

    /// Account for a step whose two stages weigh the same. Each counts by itself,
    /// so that water which enters in one and leaves in the other shows as both.
    pub fn settle(
        &mut self,
        mut before: BoundaryBalance,
        first: &[[Real; 2]],
        time: Real,
        dt: Real,
    ) -> Result<(), String> {
        let returns = |face: &OpenFace, flux: Real| face.free && flux < 0.0;
        if (self.faces.iter().zip(first))
            .any(|(face, &[first, _])| returns(face, first) || returns(face, face.outward_flux))
        {
            before.first_backflow_s.get_or_insert(time);
        }
        if self.balance.first_approximate_outflow_s.is_some() {
            before.first_approximate_outflow_s.get_or_insert(time);
        }
        if self.balance.first_loose_level_s.is_some() {
            before.first_loose_level_s.get_or_insert(time);
        }
        self.balance = before;
        self.accumulate(0.5 * dt)?;
        for (face, &first) in self.faces.iter_mut().zip(first) {
            [face.outward_flux, face.turned] = first;
        }
        self.accumulate(0.5 * dt)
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
                let v = face.volume(face.outward_flux, dt);
                let turned = face.volume(face.turned, dt);
                // The last trace of water that dries out has no volume to count.
                let lost = v == 0.0 && face.outward_flux.is_normal();
                if !(v.is_finite() && turned.is_finite()) || lost {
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
                // The level first lets it in and then out, or the reverse.
                inflow += turned;
                outflow += turned;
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
    use super::super::{Input, OpenFace, OpenFaces, Side};
    use crate::{
        Real,
        solver2d::{state::Grid, tests::basin},
    };
    use hydroflow_model::hydraulic::{Boundaries, Boundary};

    #[test]
    fn a_vanishing_flux_has_no_volume_and_a_normal_one_may_not_get_lost() {
        let mut study = basin(1, 1);
        study.boundaries = Some(Boundaries {
            west: Boundary::Outflow,
            ..Default::default()
        });
        let mut open = OpenFaces::new(&study, &Grid::new(&study));
        open.faces[0].outward_flux = -Real::from_bits(1);
        assert!(open.accumulate(1e-3).is_ok());
        open.faces[0].outward_flux = -Real::MIN_POSITIVE;
        assert!(open.accumulate(1e-30).is_err());
    }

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
                turned: 0.0,
                free: true,
                part: 0,
                rough: 0.0,
                rise: super::super::Rise::Step,
                unit: 0.0,
                seen: Input::DRY,
                begun: Input::DRY,
                gap: 1.0,
            };
            assert_eq!(face.volume(-flux, flux), -flux);
        }
    }
}

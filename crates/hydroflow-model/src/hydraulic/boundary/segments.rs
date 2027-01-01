//! Conditions that share a side, and checks against the cells beside it.

use std::fmt;

use super::{Boundaries, Boundary, Signal, validate_value};
use crate::{
    contract::ContractError,
    hydraulic::{HydraulicStudy, Scheme},
};

impl Boundary {
    /// Conditions on this side, one entry for a condition that covers it all.
    pub fn parts(&self) -> &[Boundary] {
        match self {
            Self::Segments { parts, .. } => parts,
            Self::Partition { .. } => &[Self::Wall, Self::Outflow],
            whole => std::slice::from_ref(whole),
        }
    }

    /// Position in [`Self::parts`] of the condition at a face.
    pub fn part_at(&self, along: usize) -> usize {
        match self {
            Self::Segments { faces, .. } => faces[along] as usize,
            Self::Partition { outflow } => usize::from(outflow[along]),
            _ => 0,
        }
    }

    /// Condition at a face.
    pub fn at(&self, along: usize) -> &Boundary {
        &self.parts()[self.part_at(along)]
    }

    /// Whether the condition belongs to the family for rivers, which only the
    /// CPU solver runs.
    pub fn is_river(&self) -> bool {
        matches!(
            self,
            Self::RiverInflow { .. } | Self::RiverLevel { .. } | Self::NormalDepth { .. }
        )
    }
}

impl Signal {
    pub(super) fn require_nonnegative(
        &self,
        field: impl fmt::Display,
    ) -> Result<(), ContractError> {
        let negative = match self {
            Self::Constant(value) => *value < 0.0,
            Self::Series { samples, .. } => samples.iter().any(|sample| sample.value < 0.0),
        };
        if negative {
            return Err(ContractError::new(format!(
                "{field} must be zero or greater"
            )));
        }
        Ok(())
    }
}

impl Boundaries {
    pub(super) fn validate_segments(&self, study: &HydraulicStudy) -> Result<(), ContractError> {
        let (nx, ny) = (study.nx, study.ny);
        for (side, boundary, length, start, stride) in [
            ("west", &self.west, ny, 0, nx),
            ("east", &self.east, ny, nx - 1, nx),
            ("south", &self.south, nx, 0, 1),
            ("north", &self.north, nx, (ny - 1) * nx, 1),
        ] {
            if let Boundary::Segments { parts, faces } = boundary {
                let used = |part| faces.iter().any(|&face| face as usize == part);
                if faces.len() != length
                    || faces.iter().any(|&face| face as usize >= parts.len())
                    || !(0..parts.len()).all(used)
                {
                    return Err(ContractError::new(format!(
                        "boundaries.{side} segments must cover {length} faces and use every condition"
                    )));
                }
                for (index, part) in parts.iter().enumerate() {
                    let side = format!("{side}.segments[{index}]");
                    if matches!(
                        part,
                        Boundary::Periodic { .. }
                            | Boundary::Partition { .. }
                            | Boundary::Segments { .. }
                    ) {
                        return Err(ContractError::new(format!(
                            "boundaries.{side} cannot be periodic or divided again"
                        )));
                    }
                    part.validate(&side, length, study.dry_depth)?;
                }
            }
            for (index, part) in boundary.parts().iter().enumerate() {
                let (slope, name) = match part {
                    Boundary::NormalDepth { slope } => (slope, "normal_depth"),
                    Boundary::RiverInflow {
                        slope: Some(slope), ..
                    } => (slope, "river_inflow"),
                    _ => continue,
                };
                let field = match boundary {
                    Boundary::Segments { .. } => format!("{side}.segments[{index}].{name}"),
                    _ => format!("{side}.{name}"),
                };
                validate_value(format_args!("boundaries.{field}.slope"), *slope, Some(0.0))?;
                if name == "river_inflow" && !matches!(study.scheme, Some(Scheme::Staggered {})) {
                    return Err(ContractError::new(format!(
                        "boundaries.{field}.slope serves with scheme staggered only. Remove it or choose that scheme"
                    )));
                }
                let cells = (0..length)
                    .filter(|&along| boundary.part_at(along) == index)
                    .map(|along| start + along * stride);
                if let Some(cell) = cells
                    .into_iter()
                    .find(|&cell| study.roughness_at(cell) <= 0.0)
                {
                    return Err(ContractError::new(format!(
                        "boundaries.{field} needs a positive Manning coefficient in every cell beside it, found none at cell {cell}"
                    )));
                }
            }
        }
        Ok(())
    }
}

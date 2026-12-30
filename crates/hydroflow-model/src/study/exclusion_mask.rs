use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Domain, Grid, GridAxis, StudyPoint, spatial::ProjectedCrsWire};
use crate::{
    contract::{ContractError, Label, present},
    coordinates::ProjectedCrs,
    manifest::Sha256,
};

/// A frozen raster describing where the study's point readings are excluded.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExclusionMask {
    pub registration: ExclusionMaskRegistration,
    pub provenance: ExclusionMaskProvenance,
    /// One flag per cell in the study grid's storage order. True marks an excluded cell.
    #[schemars(length(min = 1))]
    pub excluded: Vec<bool>,
}

/// Registration evidence for the frozen raster.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ExclusionMaskRegistration {
    /// The source and registration were checked before the mask was aligned to the study grid.
    Registered {
        #[serde(with = "ProjectedCrsWire")]
        #[schemars(with = "ProjectedCrsWire")]
        projected_crs: ProjectedCrs,
        grid: Grid,
    },
    /// The raster cannot establish the position of a probe relative to the excluded area.
    Unverified { reason: Label },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExclusionMaskProvenance {
    /// Evidence or authoring record from which the excluded cells were derived.
    pub source: Label,
    /// Why the area was excluded and how the recorded cells were selected.
    pub description: Label,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Sha256")]
    pub source_sha256: Option<Sha256>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProbeApplicability {
    Excluded {
        position: ExclusionPosition,
    },
    /// The probe passed only this spatial mask check.
    OutsideMask {},
    Unverified {
        reason: ProbeApplicabilityReason,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExclusionPosition {
    Inside,
    Edge,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProbeApplicabilityReason {
    MissingMask,
    Registration,
    OutsideDomain,
}

impl ExclusionMask {
    pub(super) fn registered_axes(
        &self,
        domain: &Domain,
    ) -> Result<Option<(GridAxis, GridAxis)>, ContractError> {
        let expected = domain.grid.cell_count();
        if self.excluded.len() as u64 != expected {
            return Err(ContractError::new(format!(
                "domain.exclusion_mask.excluded must have {expected} values, found {}",
                self.excluded.len()
            )));
        }
        let ExclusionMaskRegistration::Registered {
            projected_crs,
            grid,
        } = &self.registration
        else {
            return Ok(None);
        };
        if *projected_crs != domain.projected_crs || *grid != domain.grid {
            return Err(ContractError::new(
                "domain.exclusion_mask.registration must match domain.projected_crs and domain.grid",
            ));
        }
        let (easting, northing) = grid.storage_axes()?;
        for axis in [easting, northing] {
            if (0..axis.cell_count()).any(|index| axis.edge(index) == axis.edge(index + 1)) {
                return Err(ContractError::new(
                    "domain.exclusion_mask.registration requires distinct grid edges",
                ));
            }
        }
        Ok(Some((easting, northing)))
    }
}

impl Domain {
    /// Locate a study point relative to the union of closed excluded raster cells.
    pub fn probe_applicability(&self, point: StudyPoint) -> ProbeApplicability {
        use ProbeApplicability::{Excluded, OutsideMask, Unverified};
        use ProbeApplicabilityReason::{MissingMask, OutsideDomain, Registration};

        let Some(mask) = &self.exclusion_mask else {
            return Unverified {
                reason: MissingMask,
            };
        };
        let Ok(Some((easting, northing))) = mask.registered_axes(self) else {
            return Unverified {
                reason: Registration,
            };
        };
        let (Some(columns), Some(rows)) = (
            touching_cells(easting, point.easting_m.get()),
            touching_cells(northing, point.northing_m.get()),
        ) else {
            return Unverified {
                reason: OutsideDomain,
            };
        };
        let width = self.grid.columns.get() as usize;
        let mut excluded = 0;
        for row in rows.into_iter().flatten() {
            for column in columns.into_iter().flatten() {
                excluded += usize::from(mask.excluded[row as usize * width + column as usize]);
            }
        }
        match excluded {
            0 => OutsideMask {},
            4 => Excluded {
                position: ExclusionPosition::Inside,
            },
            _ => Excluded {
                position: ExclusionPosition::Edge,
            },
        }
    }
}

/// Cells on the two sides of the coordinate. An interior coordinate repeats one
/// cell, while an exterior edge has an absent cell on the unbounded side.
fn touching_cells(axis: GridAxis, coordinate_m: f64) -> Option<[Option<u32>; 2]> {
    let index = axis.cell_at(coordinate_m)?;
    let neighbour = if coordinate_m == axis.edge(index) {
        index.checked_sub(1)
    } else if coordinate_m == axis.edge(axis.cell_count()) {
        None
    } else {
        Some(index)
    };
    Some([Some(index), neighbour])
}

#[cfg(test)]
#[path = "exclusion_mask_tests.rs"]
mod tests;

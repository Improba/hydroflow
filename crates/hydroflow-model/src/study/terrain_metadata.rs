use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    contract::{ContractError, Label, present},
    manifest::Sha256,
    terrain_import::TerrainProvenance,
};

/// User declaration about the elevations supplied in the study.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum BedDeclaration {
    /// The grid elevations already incorporate the cited riverbed data.
    Bathymetry {
        source: Label,
    },
    Assumption {
        description: Label,
    },
}

/// Declaration and source metadata retained with the resolved study.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TerrainMetadata {
    pub bed: BedDeclaration,
    /// Provenance of each imported raster in the order supplied.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provenance: Vec<TerrainProvenance>,
    /// Digest of the import artefact when one identifies this terrain.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Sha256")]
    pub artefact_sha256: Option<Sha256>,
}

impl TerrainMetadata {
    pub(crate) fn validate(&self, is_grid: bool) -> Result<(), ContractError> {
        if !is_grid
            && (matches!(self.bed, BedDeclaration::Bathymetry { .. })
                || !self.provenance.is_empty())
        {
            return Err(ContractError::new(
                "terrain_metadata bathymetry and raster provenance require grid terrain",
            ));
        }
        if self.artefact_sha256.is_some() && self.provenance.is_empty() {
            return Err(ContractError::new(
                "terrain_metadata.artefact_sha256 requires raster provenance",
            ));
        }
        Ok(())
    }
}

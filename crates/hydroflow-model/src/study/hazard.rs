use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use super::{Numerics, Study};
use crate::contract::{ContractError, Positive};

/// Bounds the memory and the archive size per wet cell.
pub const MAX_HAZARD_THRESHOLDS: usize = 8;

/// Per-cell hazard values taken over every accepted solver step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hazard {
    /// Strictly increasing depths in metres, none below numerics.dry_depth. Each gives an arrival time and a time spent above it.
    #[schemars(schema_with = "thresholds_schema")]
    pub depth_thresholds_m: Vec<Positive>,
}

fn thresholds_schema(generator: &mut SchemaGenerator) -> Schema {
    let depth = generator.subschema_for::<Positive>();
    json_schema!({
        "type": "array",
        "minItems": 1,
        "maxItems": MAX_HAZARD_THRESHOLDS,
        "items": depth,
    })
}

impl Study {
    pub(super) fn validate_hazard(&self) -> Result<(), ContractError> {
        let Some(hazard) = &self.outputs.hazard else {
            return Ok(());
        };
        let Numerics::Hydraulic { dry_depth, .. } = self.numerics else {
            return Err(ContractError::new(
                "outputs.hazard is supported only with model swe_2d",
            ));
        };
        let depths = &hazard.depth_thresholds_m;
        if !(1..=MAX_HAZARD_THRESHOLDS).contains(&depths.len()) {
            return Err(ContractError::new(format!(
                "outputs.hazard.depth_thresholds_m must list 1 to {MAX_HAZARD_THRESHOLDS} depths"
            )));
        }
        if depths.windows(2).any(|pair| pair[0].get() >= pair[1].get()) {
            return Err(ContractError::new(
                "outputs.hazard.depth_thresholds_m must be strictly increasing",
            ));
        }
        // Water at or below the dry depth has no speed, so it cannot count as flooding.
        if depths[0].get() < dry_depth {
            return Err(ContractError::new(
                "outputs.hazard.depth_thresholds_m must not go below numerics.dry_depth",
            ));
        }
        Ok(())
    }
}

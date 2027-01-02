//! Numerical order and optional local physics beyond shallow water.

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use super::{Boundaries, Boundary};
use crate::contract::{ContractError, present};

/// Order of the shallow-water balances in space and time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Scheme {
    /// Forward Euler with piecewise constant depths. Used when no scheme is given.
    FirstOrder {},
    /// Heun steps with limited linear profiles in each cell.
    SecondOrder {
        /// Omit for shallow water everywhere.
        #[serde(
            default,
            deserialize_with = "present",
            skip_serializing_if = "Option::is_none"
        )]
        #[schemars(with = "Enrichment")]
        enrichment: Option<Enrichment>,
    },
}

/// Experimental bed pressure added where vertical motion matters.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Enrichment {
    /// Enrich where the neglected vertical acceleration exceeds this fraction of gravity. Zero enriches all water that is deep enough.
    #[schemars(schema_with = "threshold_schema")]
    pub threshold: f64,
}

fn threshold_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({"type": "number", "minimum": 0, "maximum": 1})
}

impl Scheme {
    pub fn enrichment(&self) -> Option<Enrichment> {
        match self {
            Self::FirstOrder {} => None,
            Self::SecondOrder { enrichment } => *enrichment,
        }
    }

    pub(super) fn validate(&self, boundaries: Option<&Boundaries>) -> Result<(), ContractError> {
        let Some(Enrichment { threshold }) = self.enrichment() else {
            return Ok(());
        };
        if !(0.0..=1.0).contains(&threshold) {
            return Err(ContractError::new(
                "scheme.enrichment.threshold must be between 0 and 1",
            ));
        }
        if boundaries.is_some_and(|b| {
            [&b.west, &b.east, &b.south, &b.north]
                .iter()
                .any(|side| matches!(side, Boundary::Periodic { .. }))
        }) {
            return Err(ContractError::new(
                "scheme.enrichment does not support periodic boundaries",
            ));
        }
        Ok(())
    }
}

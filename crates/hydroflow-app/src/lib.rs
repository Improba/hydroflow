//! Synchronous local operations shared by the command line, HTTP and MCP.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

mod compare;
mod draft;
mod estimate;
mod fine_cells;
mod hazard;
mod kept;
mod launch;
mod omissions;
mod phrases;
mod repository;
mod rivers;
mod studies;
mod terrain;
mod validation;
mod variant;
mod verification;
mod worker;

use hydroflow_model::{
    contract::{ContractError, Timestamp},
    study::Model,
};
use serde::{Deserialize, Serialize};
use std::{fmt, fs, io, path::Path};
use time::OffsetDateTime;

pub use compare::{Comparison, VariableComparison, compare};
pub use estimate::{RefinementEstimate, StudyEstimate, baseless_estimate, estimate};
pub use fine_cells::{FineExport, GENERAL_NOTE};
pub use hydroflow_engine::{CAPABILITIES, SYNTHETIC_LABEL};
pub use hydroflow_model as model;
pub use hydroflow_store::{RunArchive, resolved_study_sha256};
pub use kept::Kept;
pub use launch::{LaunchPolicy, Target, runner_identity};
pub use omissions::study_notes;
pub use phrases::{Codes, codes, codes_in};
pub use repository::{Application, RunListing};
pub use studies::MAX_SAVED_STUDY_BYTES;
pub use terrain::{
    IgnDomainRequest, IgnTerrain, ImportedDomain, ImportedDomainRequest, RegisteredTerrainCache,
    TerrainImport, with_ground,
};
pub use validation::{decode_json, validate_study};
pub use variant::duplicate_variant;
pub use verification::{
    VerificationBalance, VerificationSummary, verify_2d, verify_2d_final, verify_2d_with_threads,
};
pub use worker::{HydraulicBackend, HydraulicObserver, execute, execute_accelerated};

pub type Result<T> = std::result::Result<T, Error>;

/// What a person reads for a run that the disk no longer gives back whole.
pub const DAMAGED_RUN: &str = "This run cannot be opened: its files on disk are damaged.";

/// Explain how to interpret a result from the given model.
pub fn model_label(model: Model) -> &'static str {
    match model {
        Model::Dummy => SYNTHETIC_LABEL,
        Model::Swe2d => {
            "Depth-averaged hydraulic model (research). Review limitations and validation evidence before use."
        }
    }
}

#[derive(Debug)]
pub enum Error {
    Invalid(String),
    NotFound(String),
    Conflict(String),
    Timeout,
    Io(io::Error),
    Storage(hydroflow_store::Error),
    Json(serde_json::Error),
}

impl Error {
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid(message.into())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(msg) | Self::NotFound(msg) | Self::Conflict(msg) => out.write_str(msg),
            Self::Timeout => out.write_str("run is still active, check its status again"),
            Self::Io(err) => err.fmt(out),
            Self::Storage(err) => err.fmt(out),
            Self::Json(err) => err.fmt(out),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
impl From<ContractError> for Error {
    fn from(err: ContractError) -> Self {
        Self::invalid(err.to_string())
    }
}
impl From<hydroflow_store::Error> for Error {
    fn from(err: hydroflow_store::Error) -> Self {
        Self::Storage(err)
    }
}
impl From<serde_json::Error> for Error {
    fn from(err: serde_json::Error) -> Self {
        Self::Json(err)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunEvent {
    pub step: u32,
    pub total_steps: u32,
    pub elapsed_s: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

fn now() -> Timestamp {
    let t = OffsetDateTime::now_utc();
    Timestamp::new(&format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        t.year(),
        u8::from(t.month()),
        t.day(),
        t.hour(),
        t.minute(),
        t.second(),
        t.millisecond()
    ))
    .expect("system clock has a four-digit UTC year")
}

// The queued state has a single writer. After launch only the worker updates it.
fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let partial = path.with_extension("tmp");
    fs::write(&partial, serde_json::to_vec(value)?)?;
    fs::rename(partial, path)?;
    Ok(())
}

pub mod activity;
pub mod campaign;
pub mod evidence;
pub mod export;
pub mod operations;
pub mod summary;

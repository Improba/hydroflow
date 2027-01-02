//! Versioned storage and replay metadata for a run.
//!
//! The run directory holds the resolved study and inputs by reference. This
//! module validates metadata, leaving file access and integrity checks to the
//! storage layer.

mod diagnostics;
mod strings;

use std::collections::BTreeSet;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use crate::contract::{ContractError, Count, Index, Label, SafeUint, Timestamp, Version1, present};
use crate::study::{Model, TerrainMetadata};

pub use diagnostics::{HydraulicDiagnostics, StructureFlow};
pub use strings::{GitCommit, RelativePath, RunId, Sha256};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
    Interrupted,
}

impl RunState {
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Failed | Self::Cancelled | Self::Interrupted
        )
    }

    pub fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Queued, Self::Running | Self::Failed | Self::Cancelled)
                | (
                    Self::Running,
                    Self::Completed | Self::Failed | Self::Cancelled | Self::Interrupted
                )
        )
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunTimestamps {
    pub queued_at: Timestamp,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Timestamp")]
    pub started_at: Option<Timestamp>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Timestamp")]
    pub finished_at: Option<Timestamp>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FloatPrecision {
    F32,
    F64,
}

/// Actual CUDA compiler and driver settings. No machine-unique identifier is stored.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CudaBuild {
    pub driver_api: Count,
    pub nvrtc: Label,
    pub architecture: Label,
    pub fmad: bool,
    pub ftz: bool,
    pub prec_div: bool,
    pub prec_sqrt: bool,
}

/// Backend and, for CUDA, the device that executed the run.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "target", rename_all = "snake_case", deny_unknown_fields)]
pub enum ExecutionTarget {
    Cpu {},
    Cuda {
        device: Label,
        /// Earlier standalone test manifests recorded the device only.
        #[serde(
            default,
            deserialize_with = "present",
            skip_serializing_if = "Option::is_none"
        )]
        build: Option<CudaBuild>,
    },
}

impl Default for ExecutionTarget {
    fn default() -> Self {
        Self::Cpu {}
    }
}

impl ExecutionTarget {
    fn is_cpu(&self) -> bool {
        matches!(self, Self::Cpu {})
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineProvenance {
    pub version: Label,
    pub commit: GitCommit,
    pub toolchain: Label,
    pub machine: Label,
    pub threads: Count,
    pub precision: FloatPrecision,
    #[serde(default, skip_serializing_if = "ExecutionTarget::is_cpu")]
    pub execution: ExecutionTarget,
}

impl EngineProvenance {
    /// Records binary64 CUDA execution on the selected device.
    pub fn with_cuda(mut self, device: Label) -> Self {
        self.precision = FloatPrecision::F64;
        self.execution = ExecutionTarget::Cuda {
            device,
            build: None,
        };
        self
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunResources {
    /// Logical CPU allocation. Zero before launch, then the engine thread count.
    pub cpu_threads: Index,
    /// Sum of the stored byte lengths of artefacts marked as fields.
    pub field_bytes: SafeUint,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunInput {
    pub path: RelativePath,
    pub sha256: Sha256,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ArtefactKind {
    Field,
    Other,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunArtefact {
    pub path: RelativePath,
    pub kind: ArtefactKind,
    pub size_bytes: SafeUint,
    pub sha256: Sha256,
}

/// Exit status reported by an engine process that returned an integer code.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ExitCode(pub i32);

impl JsonSchema for ExitCode {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "ExitCode".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "integer",
            "minimum": i32::MIN,
            "maximum": i32::MAX
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunManifest {
    /// Original v1 archives predate hydraulic execution and always used Dummy.
    #[serde(default = "dummy_model", skip_serializing_if = "is_dummy")]
    pub model: Model,
    pub schema_version: Version1,
    pub run_id: RunId,
    pub state: RunState,
    pub timestamps: RunTimestamps,
    pub resolved_study_sha256: Sha256,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "TerrainMetadata")]
    pub terrain_metadata: Option<TerrainMetadata>,
    pub inputs: Vec<RunInput>,
    pub engine: EngineProvenance,
    pub resources: RunResources,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "ExitCode")]
    pub exit_code: Option<ExitCode>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "HydraulicDiagnostics")]
    pub diagnostics: Option<HydraulicDiagnostics>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "RunId")]
    pub resumed_from: Option<RunId>,
    pub warnings: Vec<Label>,
    pub artefacts: Vec<RunArtefact>,
}

fn dummy_model() -> Model {
    Model::Dummy
}
fn is_dummy(model: &Model) -> bool {
    *model == Model::Dummy
}

impl RunManifest {
    /// Checks the lifecycle, engine provenance, portable file inventory and resources.
    pub fn validate(&self) -> Result<(), ContractError> {
        self.validate_lifecycle()?;
        if let ExecutionTarget::Cuda {
            build: Some(build), ..
        } = &self.engine.execution
            && (build.fmad || build.ftz || !build.prec_div || !build.prec_sqrt)
        {
            return Err(ContractError::new("unsupported CUDA arithmetic settings"));
        }
        if matches!(self.engine.execution, ExecutionTarget::Cuda { .. })
            && (self.model != Model::Swe2d || self.engine.precision != FloatPrecision::F64)
        {
            return Err(ContractError::new(
                "CUDA execution requires the swe_2d model and f64 precision",
            ));
        }
        if let Some(metadata) = &self.terrain_metadata {
            metadata.validate(self.model == Model::Swe2d)?;
        }
        if self.model == Model::Dummy && (self.resumed_from.is_some() || self.diagnostics.is_some())
        {
            return Err(ContractError::new(
                "synthetic runs cannot carry hydraulic diagnostics or resume provenance",
            ));
        }

        if self.resumed_from.as_ref() == Some(&self.run_id) {
            return Err(ContractError::new("a run cannot resume from itself"));
        }
        if let Some(summary) = &self.diagnostics {
            if self.timestamps.started_at.is_none() {
                return Err(ContractError::new(
                    "hydraulic diagnostics require a started run",
                ));
            }
            summary.validate()?;
        }

        validate_paths(self.inputs.iter().map(|input| &input.path))?;
        validate_paths(self.artefacts.iter().map(|artefact| &artefact.path))?;
        if self.artefacts.iter().any(|artefact| {
            artefact
                .path
                .as_str()
                .split('/')
                .next()
                .is_some_and(|first| first.eq_ignore_ascii_case("manifest.json"))
        }) {
            return Err(ContractError::new(
                "artefacts cannot use the reserved manifest.json path",
            ));
        }

        let expected_threads = if self.timestamps.started_at.is_some() {
            self.engine.threads.get()
        } else {
            0
        };
        if self.resources.cpu_threads.get() != expected_threads {
            return Err(ContractError::new(
                "resources.cpu_threads must match the logical allocation",
            ));
        }

        let mut fields = self
            .artefacts
            .iter()
            .filter(|artefact| artefact.kind == ArtefactKind::Field);
        if self.timestamps.started_at.is_none() && fields.clone().next().is_some() {
            return Err(ContractError::new("field artefacts require a started run"));
        }
        let field_bytes = fields.try_fold(0_u64, |total, artefact| {
            total.checked_add(artefact.size_bytes.get())
        });
        if field_bytes != Some(self.resources.field_bytes.get()) {
            return Err(ContractError::new(
                "resources.field_bytes must equal the total field artefact size",
            ));
        }

        Ok(())
    }

    fn validate_lifecycle(&self) -> Result<(), ContractError> {
        let start = self.timestamps.started_at.as_ref();
        let finish = self.timestamps.finished_at.as_ref();
        if start.is_some_and(|start| start < &self.timestamps.queued_at) {
            return Err(ContractError::new(
                "started_at must be at or after queued_at",
            ));
        }
        if finish.is_some_and(|finish| finish < start.unwrap_or(&self.timestamps.queued_at)) {
            return Err(ContractError::new(
                "finished_at must be at or after the last run timestamp",
            ));
        }
        if finish.is_some() != self.state.is_terminal() {
            return Err(ContractError::new(
                "finished_at is required exactly for terminal run states",
            ));
        }

        match (self.state, start.is_some(), self.exit_code) {
            (RunState::Queued, false, None)
            | (RunState::Running | RunState::Interrupted, true, None)
            | (RunState::Completed, true, Some(ExitCode(0)))
            | (RunState::Failed | RunState::Cancelled, _, None)
            | (RunState::Cancelled, true, Some(_)) => Ok(()),
            (RunState::Failed, true, Some(ExitCode(code))) if code != 0 => Ok(()),
            _ => Err(ContractError::new(
                "started_at and exit_code are inconsistent with the run state",
            )),
        }
    }

    /// Compares the values required to agree between identical executions.
    pub fn matches_replay(&self, replay: &Self) -> bool {
        let Self {
            schema_version,
            model,
            run_id: _,
            state,
            timestamps: _,
            resolved_study_sha256,
            terrain_metadata,
            inputs,
            engine,
            resources,
            exit_code,
            diagnostics,
            resumed_from,
            warnings,
            artefacts,
        } = self;

        *model == replay.model
            && *schema_version == replay.schema_version
            && *state == replay.state
            && *resolved_study_sha256 == replay.resolved_study_sha256
            && *terrain_metadata == replay.terrain_metadata
            && *inputs == replay.inputs
            && *engine == replay.engine
            && *resources == replay.resources
            && *exit_code == replay.exit_code
            && *diagnostics == replay.diagnostics
            && *resumed_from == replay.resumed_from
            && *warnings == replay.warnings
            && *artefacts == replay.artefacts
    }
}

fn validate_paths<'a>(paths: impl Iterator<Item = &'a RelativePath>) -> Result<(), ContractError> {
    let mut unique = BTreeSet::new();
    for path in paths {
        if !unique.insert(path.as_str().to_ascii_lowercase()) {
            return Err(ContractError::new(format!(
                "duplicate inventory path {}",
                path.as_str()
            )));
        }
    }
    for path in &unique {
        for (index, _) in path.match_indices('/') {
            if unique.contains(&path[..index]) {
                return Err(ContractError::new(format!(
                    "file path is an ancestor of inventory path {path}"
                )));
            }
        }
    }
    Ok(())
}

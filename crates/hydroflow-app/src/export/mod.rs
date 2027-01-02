//! Verified, immutable downloads shared by local and remote adapters.

mod bundle;
mod hazard;
pub mod peaks;
pub(crate) mod place;
pub mod readings;
pub(crate) mod series;
mod storage;

use std::{fs::File, path::Path};

use hydroflow_model::{
    contract::SafeUint,
    hydraulic::MAX_STEPS,
    manifest::{RunId, RunManifest, RunState, Sha256},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Application, Error, Result};

pub use hazard::{HazardExport, HazardRaster};
pub use place::{Place, PlaceCell, PlaceReading, PlaceThreshold};
pub(crate) use place::{PlaceInput, read_place};

#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportKind {
    Series,
    Fields,
    Study,
}

impl ExportKind {
    const fn filename_suffix(self) -> &'static str {
        match self {
            Self::Series => "series.csv",
            Self::Fields => "fields.zip",
            Self::Study => "study.zip",
        }
    }

    const fn media_type(self) -> &'static str {
        match self {
            Self::Series => "text/csv; charset=utf-8",
            Self::Fields | Self::Study => "application/zip",
        }
    }
}

#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExportInput {
    pub run_id: RunId,
    pub kind: ExportKind,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultQuality {
    Pending,
    Complete,
    Partial,
    Failed,
    Unconverged,
}

impl ResultQuality {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Complete => "complete",
            Self::Partial => "partial",
            Self::Failed => "failed",
            Self::Unconverged => "unconverged",
        }
    }
}

/// Classify coverage and solver outcome. A completed run can still report
/// physical limitations and diagnostic warnings.
pub fn result_quality(manifest: &RunManifest) -> ResultQuality {
    match manifest.state {
        RunState::Queued | RunState::Running => ResultQuality::Pending,
        RunState::Completed => ResultQuality::Complete,
        RunState::Interrupted | RunState::Cancelled => ResultQuality::Partial,
        RunState::Failed if spent_step_budget(manifest) => ResultQuality::Unconverged,
        RunState::Failed => ResultQuality::Failed,
    }
}

/// Archives from before the budget was raised stopped at 100,000 updates. A newer
/// run can fail there for another reason, so those also need the solver's message.
fn spent_step_budget(manifest: &RunManifest) -> bool {
    const FORMER_MAX_STEPS: u64 = 100_000;
    manifest.diagnostics.as_ref().is_some_and(|summary| {
        let steps = u64::from(summary.step_count);
        steps == MAX_STEPS
            || (steps == FORMER_MAX_STEPS
                && manifest
                    .warnings
                    .iter()
                    .any(|warning| warning.as_str().contains("stop time not reached after")))
    })
}

#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExportArtifact {
    pub run_id: RunId,
    pub kind: ExportKind,
    pub sha256: Sha256,
    pub size_bytes: SafeUint,
    pub filename: String,
    pub media_type: String,
    pub quality: ResultQuality,
    pub state: RunState,
}

impl ExportArtifact {
    fn filename(run_id: &RunId, kind: ExportKind, quality: ResultQuality) -> String {
        format!(
            "{}-{}-{}",
            run_id.as_str(),
            quality.as_str(),
            kind.filename_suffix()
        )
    }

    fn new(label: ExportLabel, sha256: Sha256, size_bytes: SafeUint) -> Self {
        let filename = Self::filename(&label.run_id, label.kind, label.quality);
        Self {
            run_id: label.run_id,
            kind: label.kind,
            sha256,
            size_bytes,
            filename,
            media_type: label.kind.media_type().to_owned(),
            quality: label.quality,
            state: label.state,
        }
    }
}

#[derive(Deserialize, Serialize)]
struct ExportLabel {
    run_id: RunId,
    kind: ExportKind,
    quality: ResultQuality,
    state: RunState,
}

impl ExportLabel {
    fn from_run(kind: ExportKind, run: &RunManifest) -> Self {
        Self {
            run_id: run.run_id.clone(),
            kind,
            quality: result_quality(run),
            state: run.state,
        }
    }

    fn validate(&self, id: &RunId) -> Result<()> {
        let consistent = matches!(
            (self.state, self.quality),
            (RunState::Completed, ResultQuality::Complete)
                | (
                    RunState::Interrupted | RunState::Cancelled,
                    ResultQuality::Partial
                )
                | (
                    RunState::Failed,
                    ResultQuality::Failed | ResultQuality::Unconverged
                )
        );
        if &self.run_id != id || !consistent {
            return Err(Error::invalid("export reference metadata is inconsistent"));
        }
        Ok(())
    }
}

impl Application {
    /// Create an export under the host's run root. Repeated exports of the same
    /// verified bytes return the same reference.
    pub fn export(&self, input: &ExportInput) -> Result<ExportArtifact> {
        self.recover(&input.run_id)?;
        let archive = self.archive(&input.run_id)?;
        if input.kind == ExportKind::Fields
            && archive
                .fields()
                .is_none_or(|fields| fields.frame_count() == 0)
        {
            return Err(Error::Conflict(format!(
                "{} run has no stored field frames",
                result_quality(archive.manifest()).as_str()
            )));
        }
        let directory = storage::directory(self.root(), &input.run_id, true)?;
        let stage = storage::Stage::new(&directory)?;
        let mut file = stage.create(storage::PAYLOAD)?;
        match input.kind {
            ExportKind::Series => series::write(&archive, &mut file)?,
            ExportKind::Fields | ExportKind::Study => {
                bundle::write(input.kind, &archive, &mut file)?
            }
        }
        file.sync_all()?;
        let size = SafeUint::new(file.metadata()?.len())?;
        let digest = storage::fingerprint(&mut file, size)?;
        let artifact = ExportArtifact::new(
            ExportLabel::from_run(input.kind, archive.manifest()),
            digest,
            size,
        );
        if !stage.publish(&artifact.sha256)? {
            let (stored, _) = self.open_export(&artifact.run_id, &artifact.sha256)?;
            if artifact != stored {
                return Err(Error::Conflict("existing export reference differs".into()));
            }
        }
        Ok(artifact)
    }

    /// Check the full digest, then return the verified file positioned at byte zero.
    pub fn open_export(&self, id: &RunId, sha256: &Sha256) -> Result<(ExportArtifact, File)> {
        storage::open(self.root(), id, sha256)
    }

    /// Copy an artefact to an explicitly selected local file without replacing it.
    pub fn copy_export(&self, artifact: &ExportArtifact, destination: &Path) -> Result<()> {
        let (reference, file) = self.open_export(&artifact.run_id, &artifact.sha256)?;
        if &reference != artifact {
            return Err(Error::invalid(
                "export reference differs from stored metadata",
            ));
        }
        storage::copy_local(file, artifact, destination)
    }
}

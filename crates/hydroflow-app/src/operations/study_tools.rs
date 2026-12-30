use hydroflow_model::{contract::Label, study::Study};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::RunIdInput;
use crate::{
    Application, LaunchPolicy, Result, StudyEstimate, duplicate_variant,
    export::{ExportArtifact, ExportInput, ExportKind},
};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct VariantInput {
    study: Study,
    name: Label,
}

#[derive(Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ExportReference {
    artifact: ExportArtifact,
    download_path: String,
}

pub(super) fn estimate(_: &Application, study: Study, _: LaunchPolicy) -> Result<StudyEstimate> {
    crate::estimate(&study)
}

pub(super) fn variant(_: &Application, input: VariantInput, _: LaunchPolicy) -> Result<Study> {
    duplicate_variant(&input.study, &input.name)
}

pub(super) fn export(
    app: &Application,
    input: ExportInput,
    _: LaunchPolicy,
) -> Result<ExportReference> {
    let artifact = app.export(&input)?;
    let download_path = format!(
        "/api/v1/runs/{}/exports/{}",
        artifact.run_id.as_str(),
        artifact.sha256.as_str(),
    );
    Ok(ExportReference {
        artifact,
        download_path,
    })
}

pub(super) fn export_series(
    app: &Application,
    input: RunIdInput,
    policy: LaunchPolicy,
) -> Result<ExportReference> {
    export(
        app,
        ExportInput {
            run_id: input.run_id,
            kind: ExportKind::Series,
        },
        policy,
    )
}

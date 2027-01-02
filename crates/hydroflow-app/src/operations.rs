//! Typed operation contracts for HTTP and MCP adapters.
mod preview;
mod study_tools;

use hydroflow_model::{
    contract::{Label, Timestamp},
    manifest::{RunId, RunManifest, RunState, Sha256},
    study::{Model, Study},
};
use hydroflow_store::resolved_study_sha256;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::{
    Application, Comparison, Error, LaunchPolicy, Result, RunEvent, StudyEstimate, Target,
    campaign::{CampaignBundle, CampaignReport},
    decode_json,
    draft::{
        AnswerDraft, CreateDraft, DraftView, FinishDraft, FinishedDraft, ReadDraft, answer, create,
        finish, read,
    },
    evidence::{DocumentInput, DocumentOutput, ModelsInput, ModelsOutput, document, models},
    export::{ExportInput, PlaceInput, PlaceReading, ResultQuality, read_place, result_quality},
    model_label,
    studies::SubmittedStudy,
    terrain::{
        TerrainChunk, TerrainImport, TerrainUpload, UploadedTerrain, import_uploaded, upload_chunk,
    },
    validate_study,
};
use study_tools::{ExportReference, VariantInput, estimate, export, export_series, variant};

macro_rules! operations {
    ($(
        $variant:ident $name:literal $method:literal $path:literal $description:literal,
        $input:ty => $output:ty $(, $decode:ident, $handler:ident)?;
    )+) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum Operation {
            $($variant),+
        }

        impl Operation {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub const fn name(self) -> &'static str {
                match self { $(Self::$variant => $name),+ }
            }

            pub const fn description(self) -> &'static str {
                match self { $(Self::$variant => $description),+ }
            }

            pub const fn method(self) -> &'static str {
                match self { $(Self::$variant => $method),+ }
            }

            pub const fn path(self) -> &'static str {
                match self { $(Self::$variant => $path),+ }
            }

            pub fn input_schema(self) -> Value {
                match self { $(Self::$variant => input_schema::<$input>()),+ }
            }

            pub fn output_schema(self) -> Value {
                match self { $(Self::$variant => output_schema::<$output>()),+ }
            }

            /// Dispatch a JSON operation directly from the original argument bytes.
            pub fn invoke(self, app: &Application, bytes: &[u8], policy: LaunchPolicy) -> Result<Value> {
                let bytes = &*match self {
                    Self::Validate | Self::Estimate | Self::Launch => app.submitted(bytes)?,
                    _ => bytes.into(),
                };
                match self {
                    $(Self::$variant => operations!(@invoke app, bytes, policy, $input, $output
                        $(, $decode, $handler)?)),+
                }
            }
        }
    };
    (@invoke $app:ident, $bytes:ident, $policy:ident, $input:ty, $output:ty, $decode:ident, $handler:ident) => {{
        require_object($bytes)?;
        // The handler sets the type: a submitted study is a study by now.
        let input = $decode($bytes)?;
        let output: $output = $handler($app, input, $policy)?;
        Ok(serde_json::to_value(output)?)
    }};
    (@invoke $app:ident, $bytes:ident, $policy:ident, $input:ty, $output:ty) => {
        Err(Error::invalid("this operation requires a streaming HTTP response"))
    };
}

operations! {
    Validate "validate" "POST" "/api/v1/studies/validate" "Validate a study and return its resolved digest.",
    SubmittedStudy => ValidatedStudy, validate_study, validate;
    Estimate "estimate" "POST" "/api/v1/studies/estimate" "Estimate cells, steps, runtime, memory and output size without running the study.",
    SubmittedStudy => StudyEstimate, validate_study, estimate;
    Variant "variant" "POST" "/api/v1/studies/variant" "Return a separately named copy of a study for editing.",
    VariantInput => Study, decode_json, variant;
    Launch "launch" "POST" "/api/v1/runs" "Start a run and return its ID immediately.",
    SubmittedStudy => LaunchedRun, validate_study, launch;
    Resume "resume" "POST" "/api/v1/runs/{run_id}/resume" "Continue an interrupted hydraulic run from its verified checkpoint and return a new run ID.",
    RunIdInput => LaunchedRun, decode_json, resume;
    List "list" "POST" "/api/v1/runs/list" "List run summaries with their models, optionally filtered by state.",
    ListInput => RunList, decode_json, list;
    Inspect "inspect" "GET" "/api/v1/runs/{run_id}" "Inspect a run manifest with artefact references and digests.",
    RunIdInput => InspectedRun, decode_json, inspect;
    Monitor "monitor" "GET" "/api/v1/runs/{run_id}/monitor" "Read the latest state, progress and warning for a run.",
    RunIdInput => RunProgress, decode_json, monitor;
    ReadPlace "read_place" "POST" "/api/v1/runs/place" "Read the maximum water depth and level at a place of a finished run, when they came, and how long the depth stayed above each threshold. In metres and seconds from the start.",
    PlaceInput => PlaceReading, decode_json, read_place;
    Events "events" "GET" "/api/v1/runs/{run_id}/events" "Stream run progress and warnings as server-sent events.",
    RunIdInput => RunEvent;
    Cancel "cancel" "POST" "/api/v1/runs/{run_id}/cancel" "Request cancellation of an active run.",
    RunIdInput => Cancellation, decode_json, cancel;
    Compare "compare" "POST" "/api/v1/compare" "Compare common field quantities in two compatible runs of the same model.",
    CompareInput => ComparedRuns, decode_json, compare;
    Field "field" "GET" "/api/v1/runs/{run_id}/fields/{sha256}" "Read verified field artefact bytes by SHA-256 digest.",
    FieldInput => BinaryField;
    Export "export" "POST" "/api/v1/exports" "Prepare a verified CSV, fields ZIP or study ZIP download for a run.",
    ExportInput => ExportReference, decode_json, export;
    ExportSeries "export_series" "POST" "/api/v1/exports/series" "Prepare the verified CSV series download and return its reference.",
    RunIdInput => ExportReference, decode_json, export_series;
    DownloadExport "download_export" "GET" "/api/v1/runs/{run_id}/exports/{sha256}" "Download a verified run export by SHA-256 digest.",
    FieldInput => BinaryField;
    Models "models" "POST" "/api/v1/models" "List available models with their evidence document references.",
    ModelsInput => ModelsOutput, decode_json, models;
    Document "document" "POST" "/api/v1/document" "Read the model sheet of a calculation, the limitations, the validation matrix or a validation report.",
    DocumentInput => DocumentOutput, decode_json, document;
    UploadTerrainChunk "upload_terrain_chunk" "POST" "/api/v1/terrain/upload-chunk" "Upload the next bounded base64 chunk of a terrain file identified by its expected SHA-256. Use a GeoTIFF with one band of heights, or a ZIP of it alone, in Lambert-93 (EPSG:2154). Heights are in metres, NGF-IGN69 (EPSG:5720). If the file does not say so, give vertical_reference at the import.",
    TerrainChunk => TerrainUpload, decode_json, upload_chunk;
    ImportTerrain "import_terrain" "POST" "/api/v1/terrain/import" "Verify and import an uploaded terrain file and return its provenance and quality report.",
    UploadedTerrain => TerrainImport, decode_json, import_uploaded;
    CampaignLaunch "campaign_launch" "POST" "/api/v1/campaigns" "Validate and start an inline local campaign and return its ID.",
    CampaignBundle => LaunchedCampaign, decode_campaign, campaign_launch;
    CampaignResult "campaign_result" "GET" "/api/v1/campaigns/{campaign_id}" "Read a local campaign report with ordered run summaries and archive references.",
    CampaignIdInput => CampaignReport, decode_json, campaign_result;
    DraftCreate "draft_create" "POST" "/api/v1/drafts" "Start a study draft from answers of the person, all optional. Returns what is missing.",
    CreateDraft => DraftView, decode_json, create;
    DraftAnswer "draft_answer" "POST" "/api/v1/drafts/answer" "Add or correct answers of the person in a study draft. Returns what is missing.",
    AnswerDraft => DraftView, decode_json, answer;
    DraftRead "draft_read" "POST" "/api/v1/drafts/read" "Read the answers of a study draft and everything still missing.",
    ReadDraft => DraftView, decode_json, read;
    DraftFinish "draft_finish" "POST" "/api/v1/drafts/finish" "Make and save a valid study from a draft, or list everything missing.",
    FinishDraft => FinishedDraft, decode_json, finish;
}

fn input_schema<T: JsonSchema>() -> Value {
    SchemaGenerator::default()
        .into_root_schema_for::<T>()
        .to_value()
}

fn output_schema<T: JsonSchema>() -> Value {
    schemars::generate::SchemaSettings::default()
        .for_serialize()
        .into_generator()
        .into_root_schema_for::<T>()
        .to_value()
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListInput {
    #[serde(
        default,
        deserialize_with = "present_state",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "RunState")]
    state: Option<RunState>,
}

fn present_state<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Option<RunState>, D::Error> {
    RunState::deserialize(deserializer).map(Some)
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunIdInput {
    pub run_id: RunId,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CompareInput {
    left_run_id: RunId,
    right_run_id: RunId,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FieldInput {
    pub run_id: RunId,
    pub sha256: Sha256,
}

struct BinaryField;

impl JsonSchema for BinaryField {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "BinaryField".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": "string", "format": "binary" })
    }
}

#[derive(Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ValidatedStudy {
    label: &'static str,
    resolved_study_sha256: Sha256,
}

#[derive(Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LaunchedRun {
    label: &'static str,
    resolved_study_sha256: Sha256,
    run_id: RunId,
    /// Tell the person: this earlier run of the same study is damaged on disk, so run_id is a new run.
    #[serde(skip_serializing_if = "Option::is_none")]
    damaged_run_id: Option<RunId>,
}

#[derive(Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct RunList {
    label: &'static str,
    runs: Vec<RunSummary>,
    /// Runs whose files cannot be read, whatever state was asked for. They have no result to use.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    damaged_run_ids: Vec<RunId>,
}

#[derive(Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct RunSummary {
    run_id: RunId,
    model: Model,
    state: RunState,
    quality: ResultQuality,
    queued_at: Timestamp,
    resolved_study_sha256: Sha256,
}

#[derive(Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct InspectedRun {
    label: &'static str,
    quality: ResultQuality,
    manifest: RunManifest,
}

#[derive(Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct RunProgress {
    label: &'static str,
    run_id: RunId,
    state: RunState,
    quality: ResultQuality,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "u32")]
    step: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "u32")]
    total_steps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "u32")]
    elapsed_s: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Label")]
    warning: Option<Label>,
}

#[derive(Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Cancellation {
    label: &'static str,
    run_id: RunId,
    cancellation_requested: bool,
}

#[derive(Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ComparedRuns {
    label: &'static str,
    comparison: Comparison,
}

fn validate(_: &Application, study: Study, _: LaunchPolicy) -> Result<ValidatedStudy> {
    Ok(ValidatedStudy {
        label: model_label(study.model),
        resolved_study_sha256: resolved_study_sha256(&study)?,
    })
}

fn launch(app: &Application, study: Study, policy: LaunchPolicy) -> Result<LaunchedRun> {
    launch_study(app, &study, policy, Target::Cpu, None)
}

/// Start a validated study on the requested target.
pub fn launch_on(
    app: &Application,
    input: &[u8],
    policy: LaunchPolicy,
    target: Target,
) -> Result<LaunchedRun> {
    require_object(input)?;
    let study = validate_study(&app.submitted(input)?)?;
    launch_study(app, &study, policy, target, None)
}

/// Launch only when the submitted study still resolves to its validated digest.
pub fn launch_checked(app: &Application, input: &[u8], expected: &Sha256) -> Result<LaunchedRun> {
    let study = validate_study(&app.submitted(input)?)?;
    launch_study(
        app,
        &study,
        LaunchPolicy::Fresh,
        Target::Cpu,
        Some(expected),
    )
}

/// Keep the planned study identity pinned through the launcher's reuse check.
pub fn launch_with_verified_digest(
    app: &Application,
    bytes: &[u8],
    expected: &Sha256,
    policy: LaunchPolicy,
) -> Result<Value> {
    let study = validate_study(&app.submitted(bytes)?)?;
    Ok(serde_json::to_value(launch_study(
        app,
        &study,
        policy,
        Target::Cpu,
        Some(expected),
    )?)?)
}

fn launch_study(
    app: &Application,
    study: &Study,
    policy: LaunchPolicy,
    target: Target,
    expected: Option<&Sha256>,
) -> Result<LaunchedRun> {
    let (run_id, resolved_study_sha256, damaged_run_id) =
        app.launch_with_digest(study, policy, target, expected)?;
    Ok(LaunchedRun {
        label: model_label(study.model),
        resolved_study_sha256,
        run_id,
        damaged_run_id,
    })
}

fn resume(app: &Application, input: RunIdInput, _: LaunchPolicy) -> Result<LaunchedRun> {
    let (run_id, resolved_study_sha256) = app.resume_with_digest(&input.run_id)?;
    Ok(LaunchedRun {
        label: model_label(Model::Swe2d),
        resolved_study_sha256,
        run_id,
        damaged_run_id: None,
    })
}

fn list(app: &Application, input: ListInput, _: LaunchPolicy) -> Result<RunList> {
    Ok(summarize_runs(&app.list()?, input))
}

/// Apply the same list contract to a listing supplied by an adapter's index.
pub fn list_response(listing: &crate::RunListing, bytes: &[u8]) -> Result<Value> {
    require_object(bytes)?;
    let input = decode_json(bytes)?;
    Ok(serde_json::to_value(summarize_runs(listing, input))?)
}

fn require_object(bytes: &[u8]) -> Result<()> {
    let refused = || Error::invalid("send the operation input as a JSON object");
    (bytes.trim_ascii_start().starts_with(b"{").then_some(())).ok_or_else(refused)
}

fn summarize_runs(listing: &crate::RunListing, input: ListInput) -> RunList {
    let runs: Vec<_> = (listing.runs.iter())
        .filter(|run| input.state.is_none_or(|state| run.state == state))
        .map(|run| RunSummary {
            run_id: run.run_id.clone(),
            model: run.model,
            state: run.state,
            quality: result_quality(run),
            queued_at: run.timestamps.queued_at.clone(),
            resolved_study_sha256: run.resolved_study_sha256.clone(),
        })
        .collect();
    let model = runs.first().map_or(Model::Dummy, |run| run.model);
    let label = if runs.iter().all(|run| run.model == model) {
        model_label(model)
    } else {
        "Run summaries. See each run's model for its interpretation."
    };
    RunList {
        label,
        runs,
        damaged_run_ids: listing.damaged.clone(),
    }
}

fn inspect(app: &Application, input: RunIdInput, _: LaunchPolicy) -> Result<InspectedRun> {
    let manifest = app.inspect(&input.run_id)?;
    Ok(InspectedRun {
        label: model_label(manifest.model),
        quality: result_quality(&manifest),
        manifest,
    })
}

fn monitor(app: &Application, input: RunIdInput, _: LaunchPolicy) -> Result<RunProgress> {
    let manifest = app.inspect(&input.run_id)?;
    let events = app.events(&input.run_id)?;
    let latest = events.last();
    let warning = match manifest.warnings.last() {
        Some(warning) => Some(warning.clone()),
        None => events
            .iter()
            .rev()
            .find_map(|event| event.warning.as_deref())
            .map(Label::new)
            .transpose()?,
    };
    Ok(RunProgress {
        label: model_label(manifest.model),
        quality: result_quality(&manifest),
        run_id: manifest.run_id,
        state: manifest.state,
        step: latest.map(|event| event.step),
        total_steps: latest.map(|event| event.total_steps),
        elapsed_s: latest.map(|event| event.elapsed_s),
        warning,
    })
}

fn cancel(app: &Application, input: RunIdInput, _: LaunchPolicy) -> Result<Cancellation> {
    let model = app.cancel_with_model(&input.run_id)?;
    Ok(Cancellation {
        label: model_label(model),
        run_id: input.run_id,
        cancellation_requested: true,
    })
}

fn compare(app: &Application, input: CompareInput, _: LaunchPolicy) -> Result<ComparedRuns> {
    let (comparison, model) = app.compare_with_model(&input.left_run_id, &input.right_run_id)?;
    Ok(ComparedRuns {
        label: model_label(model),
        comparison,
    })
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CampaignIdInput {
    campaign_id: RunId,
}

#[derive(Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct LaunchedCampaign {
    campaign_id: RunId,
}

fn decode_campaign(bytes: &[u8]) -> Result<CampaignBundle> {
    CampaignBundle::decode(bytes)
}

fn campaign_launch(
    app: &Application,
    input: CampaignBundle,
    _: LaunchPolicy,
) -> Result<LaunchedCampaign> {
    let campaign_id = app.launch_campaign(input)?;
    Ok(LaunchedCampaign { campaign_id })
}

fn campaign_result(
    app: &Application,
    input: CampaignIdInput,
    _: LaunchPolicy,
) -> Result<CampaignReport> {
    app.campaign_result(&input.campaign_id)
}

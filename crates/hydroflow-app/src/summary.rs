//! Deterministic reports assembled from published run archives.
mod archive;
mod assumptions;

use std::collections::BTreeSet;

use hydroflow_model::{
    contract::{Finite, Label, Version1},
    manifest::{EngineProvenance, HydraulicDiagnostics, RelativePath, RunId, RunState, Sha256},
    study::{FieldDimensions, FieldName, FieldUnit, Model},
};
use hydroflow_store::RunArchive;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256 as Hasher};

pub use assumptions::{
    BoundaryKind, ManningAssumption, NumericalAssumptions, StudyAssumptions, TerrainAssumption,
};

use crate::{
    Application, Error, Result, export::ResultQuality, export::result_quality, model_label,
};

pub const MAX_SUMMARY_RUNS: usize = 100;
pub const MAX_SUMMARY_BYTES: usize = 8 * 1024 * 1024;
const MAX_WARNINGS_PER_RUN: usize = 16;

#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SummaryInput {
    #[schemars(length(min = 1, max = MAX_SUMMARY_RUNS), extend("uniqueItems" = true))]
    pub run_ids: Vec<RunId>,
}

impl SummaryInput {
    pub fn validate(&self) -> Result<()> {
        if !(1..=MAX_SUMMARY_RUNS).contains(&self.run_ids.len()) {
            return Err(Error::invalid(format!(
                "select between 1 and {MAX_SUMMARY_RUNS} published runs"
            )));
        }
        if self.run_ids.iter().collect::<BTreeSet<_>>().len() != self.run_ids.len() {
            return Err(Error::invalid("study summary requires distinct run IDs"));
        }
        Ok(())
    }
}

#[derive(Debug, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StudySummary {
    pub schema_version: Version1,
    pub runs: Vec<RunStudySummary>,
}

impl StudySummary {
    /// Encode the reproducible representation, including its final newline.
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let mut bytes = serde_json::to_vec_pretty(self)?;
        bytes.push(b'\n');
        if bytes.len() > MAX_SUMMARY_BYTES {
            return Err(Error::invalid("study summary exceeds 8 MiB"));
        }
        Ok(bytes)
    }

    pub fn sha256(&self) -> Result<Sha256> {
        Ok(digest(&self.to_bytes()?))
    }
}

#[derive(Debug, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RunStudySummary {
    pub run_id: RunId,
    pub study_name: Label,
    pub model: Model,
    pub model_label: &'static str,
    pub state: RunState,
    pub quality: ResultQuality,
    pub warnings: Vec<Label>,
    pub omitted_warning_count: usize,
    pub provenance: SummaryProvenance,
    pub assumptions: StudyAssumptions,
    pub fields: StoredFields,
    pub diagnostics: Option<RecordedDiagnostics>,
    pub unknowns: Vec<&'static str>,
    pub limitations: Vec<&'static str>,
}

/// A source within the archived run record. A null pointer selects the whole artefact.
#[derive(Clone, Debug, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SummarySource {
    pub run_id: RunId,
    pub path: RelativePath,
    pub sha256: Sha256,
    pub json_pointer: Option<&'static str>,
}

impl SummarySource {
    fn at(&self, pointer: &'static str) -> Self {
        Self {
            json_pointer: Some(pointer),
            ..self.clone()
        }
    }
}

#[derive(Debug, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SummaryProvenance {
    pub manifest: SummarySource,
    pub resolved_study: SummarySource,
    pub engine: EngineProvenance,
    pub resumed_from: Option<RunId>,
    pub archived_input_count: usize,
    /// Counts are null if the study records no terrain provenance.
    pub listed_terrain_input_count: Option<usize>,
    pub unarchived_terrain_input_count: Option<usize>,
}

#[derive(Debug, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StoredFields {
    pub source: SummarySource,
    pub frame_count: usize,
    pub last_elapsed_s: Option<u32>,
    pub last_frame_ranges: Vec<FieldRange>,
    pub unrequested_fields: Vec<FieldName>,
}

#[derive(Debug, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FieldRange {
    pub source: SummarySource,
    pub field: FieldName,
    pub unit: FieldUnit,
    pub minimum: Finite,
    pub maximum: Finite,
}

#[derive(Debug, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedDiagnostics {
    pub source: SummarySource,
    pub values: HydraulicDiagnostics,
}

impl Application {
    /// Verify and summarize every requested terminal archive without starting a worker.
    pub fn study_summary(&self, input: &SummaryInput) -> Result<StudySummary> {
        input.validate()?;
        let mut ids = input.run_ids.iter().collect::<Vec<_>>();
        ids.sort_unstable();
        let runs = ids
            .into_iter()
            .map(|id| {
                let (archive, manifest_sha256) = archive::open(self, id)?;
                summarize(&archive, manifest_sha256)
            })
            .collect::<Result<_>>()?;
        Ok(StudySummary {
            schema_version: Version1,
            runs,
        })
    }
}

fn summarize(archive: &RunArchive, manifest_sha256: Sha256) -> Result<RunStudySummary> {
    let study = archive.study();
    let run = archive.manifest();
    let manifest = SummarySource {
        run_id: run.run_id.clone(),
        path: RelativePath::new("manifest.json")?,
        sha256: manifest_sha256,
        json_pointer: None,
    };
    let resolved_study = artefact_source(archive, "study.resolved.json")?;
    let diagnostics = run.diagnostics.clone().map(|values| RecordedDiagnostics {
        source: manifest.at("/diagnostics"),
        values,
    });
    let fields = summarize_fields(archive, &manifest)?;
    let quality = result_quality(run);
    let terrain_inputs = study
        .domain
        .terrain_metadata
        .as_ref()
        .map(|metadata| &metadata.provenance)
        .filter(|sources| !sources.is_empty());
    let archived_digests = run
        .inputs
        .iter()
        .map(|input| &input.sha256)
        .collect::<BTreeSet<_>>();
    let provenance = SummaryProvenance {
        manifest,
        resolved_study,
        engine: run.engine.clone(),
        resumed_from: run.resumed_from.clone(),
        archived_input_count: run.inputs.len(),
        listed_terrain_input_count: terrain_inputs.map(Vec::len),
        unarchived_terrain_input_count: terrain_inputs.map(|sources| {
            sources
                .iter()
                .filter(|source| !archived_digests.contains(&source.input_sha256))
                .count()
        }),
    };
    let omitted_warning_count = run.warnings.len().saturating_sub(MAX_WARNINGS_PER_RUN);
    let assumptions = StudyAssumptions::from_study(study);
    let mut unknowns = Vec::new();
    let mut limitations =
        vec!["Field ranges describe the last saved instant and its recorded grid."];
    if study.model == Model::Dummy {
        limitations
            .push("Synthetic values exercise the software and have no hydraulic interpretation.");
    } else {
        limitations
            .push("Depth-averaged research results require case-specific hydraulic validation.");
        if diagnostics.is_none() {
            unknowns.push("This archive contains no hydraulic diagnostics.");
        } else if diagnostics
            .as_ref()
            .is_some_and(|d| d.values.relative_residual.is_none())
        {
            unknowns.push(
                "The relative volume residual is undefined because its volume scale is zero.",
            );
        }
        if diagnostics
            .as_ref()
            .is_some_and(|d| d.values.min_dt_s.is_none())
        {
            unknowns.push("No accepted integration step is available for time-step statistics.");
        }
        if assumptions.bed_declaration.is_none() {
            unknowns.push("The resolved study contains no declaration about the bed elevations.");
        }
        if terrain_inputs.is_none() {
            unknowns.push("The resolved study contains no original terrain input digests.");
        }
    }
    if assumptions.vertical_datum_epsg.is_none() {
        unknowns.push("The vertical datum is unknown.");
    }
    if fields.frame_count == 0 {
        unknowns.push("This archive contains no saved field values.");
    }
    if provenance
        .unarchived_terrain_input_count
        .is_some_and(|count| count > 0)
    {
        limitations.push(
            "Some listed terrain inputs have no matching file in this run's input inventory.",
        );
    }
    if quality != ResultQuality::Complete {
        limitations.push("This run did not complete. Interpret only the recorded observations.");
    }
    Ok(RunStudySummary {
        run_id: run.run_id.clone(),
        study_name: study.name.clone(),
        model: study.model,
        model_label: model_label(study.model),
        state: run.state,
        quality,
        warnings: run.warnings[omitted_warning_count..].to_vec(),
        omitted_warning_count,
        provenance,
        assumptions,
        fields,
        diagnostics,
        unknowns,
        limitations,
    })
}

fn summarize_fields(archive: &RunArchive, manifest: &SummarySource) -> Result<StoredFields> {
    let study = archive.study();
    let model_fields = match study.model {
        Model::Dummy => [
            FieldName::DummySignal,
            FieldName::DummyEastComponent,
            FieldName::DummyNorthComponent,
        ],
        Model::Swe2d => [
            FieldName::Depth,
            FieldName::VelocityEast,
            FieldName::VelocityNorth,
        ],
    };
    let unrequested_fields = model_fields
        .into_iter()
        .filter(|name| !study.outputs.fields.iter().any(|field| field.name == *name))
        .collect();
    let Some(reader) = archive.fields() else {
        return Ok(StoredFields {
            source: manifest.at("/artefacts"),
            frame_count: 0,
            last_elapsed_s: None,
            last_frame_ranges: Vec::new(),
            unrequested_fields,
        });
    };
    let frame_count = reader.frame_count();
    let source = archive::field_group_source(archive, frame_count)?;
    let mut last_frame_ranges = Vec::new();
    let mut last_elapsed_s = None;
    if let Some(frame) = frame_count.checked_sub(1) {
        last_elapsed_s = reader.elapsed_s(frame);
        for field in &study.outputs.fields {
            let values = reader.read_frame(field.name, frame)?;
            let range = |value: Option<f64>| -> Result<Finite> {
                Ok(Finite::new(
                    value.ok_or_else(|| Error::invalid("empty field frame"))?,
                )?)
            };
            let minimum = range(values.iter().copied().min_by(f64::total_cmp))?;
            let maximum = range(values.iter().copied().max_by(f64::total_cmp))?;
            if field.name == FieldName::Depth && minimum.get() < 0.0 {
                return Err(Error::invalid("saved hydraulic depth is negative"));
            }
            let name = serde_json::to_value(field.name)?;
            let name = name.as_str().expect("field names serialize as strings");
            let suffix = match field.dimensions {
                FieldDimensions::Scalar {} => "",
                FieldDimensions::HorizontalGrid { .. } => "/0/0",
            };
            let source = artefact_source(archive, &format!("fields/{name}/c/{frame}{suffix}"))?;
            last_frame_ranges.push(FieldRange {
                source,
                field: field.name,
                unit: field.unit,
                minimum,
                maximum,
            });
        }
    }
    Ok(StoredFields {
        source,
        frame_count,
        last_elapsed_s,
        last_frame_ranges,
        unrequested_fields,
    })
}

fn artefact_source(archive: &RunArchive, path: &str) -> Result<SummarySource> {
    let run = archive.manifest();
    let entry = run
        .artefacts
        .binary_search_by(|entry| entry.path.as_str().cmp(path))
        .map_err(|_| Error::invalid(format!("no verified source for {path}")))?;
    let artefact = &run.artefacts[entry];
    Ok(SummarySource {
        run_id: run.run_id.clone(),
        path: artefact.path.clone(),
        sha256: artefact.sha256.clone(),
        json_pointer: None,
    })
}

fn digest(bytes: &[u8]) -> Sha256 {
    Sha256::new(&format!("{:x}", Hasher::digest(bytes)))
        .expect("SHA-256 emits 64 lowercase hex digits")
}

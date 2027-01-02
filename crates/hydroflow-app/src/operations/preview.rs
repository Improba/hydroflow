//! Read-only preflight of persistent operations, using the execution contracts.
mod assumptions;

use std::collections::BTreeMap;

use hydroflow_model::{
    manifest::{RunId, RunManifest},
    study::Study,
};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{Operation, RunIdInput, decode_campaign, require_object};
use crate::{
    Application, Error, Result, RunArchive, campaign::PreparedCampaign, decode_json, estimate,
    export::result_quality, model_label, resolved_study_sha256, runner_identity, terrain,
    validate_study, worker,
};

impl Operation {
    /// Describe the requested action without allocating IDs, running a simulation,
    /// recovering an orphan, reserving a slot or publishing any files.
    pub fn preview(
        self,
        app: &Application,
        bytes: &[u8],
        baseline: Option<&[u8]>,
    ) -> Result<Value> {
        require_object(bytes)?;
        if self != Self::Launch && baseline.is_some() {
            return Err(Error::invalid("Only launch accepts a baseline study."));
        }
        let mut plan = match self {
            Self::Launch => launch_plan(app, &app.submitted(bytes)?, baseline)?,
            Self::CampaignLaunch => campaign_plan(&decode_campaign(bytes)?.prepare()?)?,
            Self::ImportTerrain => {
                let (size, report) = terrain::preview_import(app, decode_json(bytes)?)?;
                json!({
                    "effects": "Consume the pending upload and publish or verify a local terrain artefact.",
                    "source": {"input_sha256": report.provenance.input_sha256, "raster_sha256": report.provenance.raster_sha256},
                    "resources": {"input_bytes": size, "cells": report.grid.study_grid()?.cell_count(), "solver_runs": 0},
                    "assumptions": report,
                    "changed_assumptions": {},
                })
            }
            Self::Resume | Self::ExportSeries | Self::Cancel => {
                let RunIdInput { run_id } = decode_json(bytes)?;
                match self {
                    Self::Resume => resume_plan(&app.resume_archive(&run_id)?)?,
                    Self::ExportSeries => series_plan(&app.archive(&run_id)?)?,
                    _ => cancel_plan(app, &run_id)?,
                }
            }
            _ => return Err(Error::invalid("This operation has no execution plan.")),
        };
        plan["operation"] = json!(self.name());
        Ok(plan)
    }
}

fn fingerprint<T: Serialize + ?Sized>(value: &T) -> Result<String> {
    let mut digest = Sha256::new();
    serde_json::to_writer(&mut digest, value)?;
    Ok(format!("{:x}", digest.finalize()))
}

fn resources(study: &Study) -> Value {
    json!({"requested_threads": study.threads(), "runtime_limit_ms": study.runtime_ms()})
}

fn launch_plan(app: &Application, bytes: &[u8], baseline: Option<&[u8]>) -> Result<Value> {
    let study = &validate_study(bytes)?;
    let cost = estimate(study)?;
    let assumptions = assumptions::summarize(study)?;
    let changed = if let Some(bytes) = baseline {
        let baseline = validate_study(&app.submitted(bytes)?)?;
        let before = assumptions::summarize(&baseline)?;
        let mut changes = json!({});
        for key in assumptions::changed(&before, &assumptions) {
            changes[key] = json!({"before": before.get(key), "after": assumptions.get(key)});
        }
        json!({"baseline_sha256": resolved_study_sha256(&baseline)?, "changes": changes})
    } else {
        Value::Null
    };
    Ok(json!({
        "effects": "Reuse a matching queued, running or completed run if available. Otherwise start a local worker and persist a new run archive.",
        "label": model_label(study.model),
        "source": {"resolved_study_sha256": cost.resolved_study_sha256},
        "resources": resources(study),
        "estimate": cost,
        "assumptions": assumptions,
        "changed_assumptions": changed,
    }))
}

fn run_source(run: &RunManifest) -> Result<Value> {
    Ok(json!({
        "run_id": run.run_id, "model": run.model,
        "state": run.state, "quality": result_quality(run),
        "resolved_study_sha256": run.resolved_study_sha256,
        "manifest_sha256": fingerprint(run)?,
    }))
}

fn resume_plan(parent: &RunArchive) -> Result<Value> {
    let run = parent.manifest();
    let study = parent.study();
    let mut engine = runner_identity(study.threads())?;
    // The real resume probes the currently available device before allocating a run.
    engine.execution = run.engine.execution.clone();
    worker::check_resume(parent, &engine)?;
    let checkpoint = run
        .artefacts
        .iter()
        .find(|entry| entry.path.as_str() == "checkpoints/latest.bin")
        .ok_or_else(|| Error::invalid("Missing checkpoint."))?;
    let mut source = run_source(run)?;
    source["checkpoint"] = json!(checkpoint);
    source["elapsed_s"] = json!(run.diagnostics.as_ref().map(|d| d.elapsed_s));
    Ok(json!({
        "effects": "Copy verified output into a new local run and continue with a fresh runtime allowance. The interrupted parent stays unchanged. Estimate covers a full fresh run.",
        "label": model_label(run.model),
        "source": source,
        "resources": resources(study),
        "estimate": estimate(study)?,
        "assumptions": assumptions::summarize(study)?,
        "changed_assumptions": {},
    }))
}

fn series_plan(archive: &RunArchive) -> Result<Value> {
    let study = archive.study();
    let run = archive.manifest();
    Ok(json!({
        "effects": "Read verified results and publish or reuse a local CSV export. Preserve the run and its quality label.",
        "label": model_label(run.model),
        "source": run_source(run)?,
        "resources": {
            "solver_runs": 0,
            "stored_frames": archive.fields().map_or(0, |reader| reader.frame_count()),
            "field_bytes": run.resources.field_bytes,
            "probes": study.domain.probes.len(),
            "sections": study.domain.sections.len(),
        },
        "assumptions": {}, "changed_assumptions": {},
    }))
}

fn cancel_plan(app: &Application, id: &RunId) -> Result<Value> {
    let run = app.cancellation_target(id)?;
    Ok(json!({
        "effects": "Request cancellation of this active run. A cancelled run has partial results and cannot be resumed. Check the final state.",
        "label": model_label(run.model),
        "source": run_source(&run)?,
        "resources": {"solver_runs": 0, "target_threads": run.engine.threads},
        "assumptions": {}, "changed_assumptions": {},
    }))
}

fn campaign_plan(campaign: &PreparedCampaign) -> Result<Value> {
    let first = &campaign.runs()[0]; // Campaign::decode requires a nonempty run list.
    let baseline = assumptions::summarize(first.study())?;
    let mut runs = Vec::new();
    // Each warning once, with the one-based positions of the runs that call for it.
    let mut notes = BTreeMap::<_, Vec<usize>>::new();
    // Group one-based positions by component. Repeating every changed path
    // and entry ID for each of 32 runs can exceed the duplicated MCP budget.
    let mut changes = BTreeMap::<_, Vec<usize>>::new();
    // Bundle entries may share one large input. Compute its cost and differences once.
    let mut plans = BTreeMap::new();
    for (index, run) in campaign.runs().iter().enumerate() {
        let study = run.study();
        let (cost, changed) = match plans.entry(run.resolved_sha256()) {
            std::collections::btree_map::Entry::Occupied(slot) => slot.into_mut(),
            std::collections::btree_map::Entry::Vacant(slot) => {
                let paths = if index == 0 {
                    Default::default()
                } else {
                    assumptions::changed(&baseline, &assumptions::summarize(study)?)
                };
                slot.insert((estimate(study)?, paths))
            }
        };
        runs.push(json!({
            "id": run.entry().id,
            "original_sha256": run.original_sha256(),
            "resolved_study_sha256": run.resolved_sha256(),
            "model": study.model,
            "resources": resources(study),
            "estimate": {
                "cells": cost.cells, "frames": cost.frames, "steps": cost.steps,
                "reference_exceeds_step_budget": cost.reference_exceeds_step_budget,
                "runtime_s": cost.runtime_s, "peak_memory_bytes": cost.peak_memory_bytes,
                "output_bytes": cost.output_bytes,
            },
        }));
        for note in &cost.notes {
            notes.entry(note.clone()).or_default().push(index + 1);
        }
        for &path in changed.iter() {
            changes.entry(path).or_default().push(index + 1);
        }
    }
    let notes: Vec<_> = (notes.iter())
        .map(|(text, runs)| json!({"text": text, "runs": runs}))
        .collect();
    Ok(json!({
        "effects": "If admitted, save a local campaign snapshot, launch fresh runs and persist their archives and report. Estimates are scenarios for each complete run.",
        "source": {
            "campaign_sha256": format!("{:x}", Sha256::digest(campaign.original_bytes())),
            "runs": runs,
        },
        "resources": {"max_parallel": campaign.max_parallel(), "solver_runs": runs.len()},
        "assumptions": {"baseline_entry": first.entry().id, "components": baseline, "warnings": notes},
        "changed_assumptions": changes,
    }))
}

use hydroflow_model::{
    manifest::{RunId, RunManifest, Sha256},
    study::MAX_HYDRAULIC_CELLS,
};
use hydroflow_store::RunArchive;
use serde_json::Value;

use crate::{Application, Error, Result};

use super::{SummarySource, artefact_source};

const MAX_MANIFEST_BYTES: u64 = 128 * 1024 * 1024;
// Four indented binary64 values and a roughness zone per cell, plus boundaries and labels.
const MAX_STUDY_BYTES: u64 = 160 * MAX_HYDRAULIC_CELLS + 128 * 1024 * 1024;
const MAX_RECORD_BYTES: u64 = 256 * 1024 * 1024;
const MAX_FIELD_METADATA_BYTES: u64 = 64 * 1024;
// Gzip adds less than one byte per cell to eight raw bytes at float64 precision.
const MAX_FIELD_CHUNK_BYTES: u64 = 9 * MAX_HYDRAULIC_CELLS;
const FIELD_GROUP: &str = "fields/zarr.json";

pub(super) fn open(app: &Application, id: &RunId) -> Result<(RunArchive, Sha256)> {
    Ok(RunArchive::open_checked(
        &app.archive_path(id)?,
        MAX_MANIFEST_BYTES,
        MAX_FIELD_METADATA_BYTES,
        |manifest| check_inventory(manifest, id),
    )?)
}

fn check_inventory(manifest: &RunManifest, id: &RunId) -> hydroflow_store::Result<()> {
    if &manifest.run_id != id {
        return Err(hydroflow_store::Error::Invalid(
            "archive ID differs from directory name".into(),
        ));
    }
    for item in &manifest.artefacts {
        let path = item.path.as_str();
        let limit = match path {
            "study.resolved.json" => MAX_STUDY_BYTES,
            "events.jsonl" | "series.csv" => MAX_RECORD_BYTES,
            _ if path.starts_with("fields/") && path.ends_with("/zarr.json") => {
                MAX_FIELD_METADATA_BYTES
            }
            _ if path.starts_with("fields/") => MAX_FIELD_CHUNK_BYTES,
            _ => continue,
        };
        if item.size_bytes.get() > limit {
            return Err(hydroflow_store::Error::Invalid(format!(
                "{path} exceeds the {limit}-byte study summary limit"
            )));
        }
    }
    Ok(())
}

pub(super) fn field_group_source(
    archive: &RunArchive,
    frame_count: usize,
) -> Result<SummarySource> {
    let source = artefact_source(archive, FIELD_GROUP)?;
    let mut bytes = Vec::new();
    archive.copy_artefact(&source.path, &mut bytes)?;
    let metadata: Value = serde_json::from_slice(&bytes)?;
    let time = metadata.pointer("/attributes/time");
    let get = |key| {
        time.and_then(|value| value.get(key))
            .and_then(Value::as_u64)
    };
    if get("frame_count") != Some(frame_count as u64)
        || get("period_s") != Some(u64::from(archive.study().period_s()))
    {
        return Err(Error::Conflict(
            "field time metadata changed during verification".into(),
        ));
    }
    Ok(source.at("/attributes/time"))
}

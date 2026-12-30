use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};

use hydroflow_model::manifest::{RunId, RunManifest, Sha256};
use hydroflow_store::RunArchive;
use rustix::fs::{CWD, Mode, OFlags, openat};
use serde_json::Value;

use crate::{Application, Error, Result};

use super::{SummarySource, artefact_source, digest};

const MAX_MANIFEST_BYTES: u64 = 128 * 1024 * 1024;
const MAX_STUDY_BYTES: u64 = 128 * 1024 * 1024;
const MAX_RECORD_BYTES: u64 = 256 * 1024 * 1024;
const MAX_FIELD_METADATA_BYTES: u64 = 64 * 1024;
const FIELD_GROUP: &str = "fields/zarr.json";

pub(super) fn open(app: &Application, id: &RunId) -> Result<(RunArchive, Sha256)> {
    let path = app.archive_path(id)?;
    let (manifest, sha256) = read_manifest(&path)?;
    for item in &manifest.artefacts {
        let path = item.path.as_str();
        let limit = match path {
            "study.resolved.json" => MAX_STUDY_BYTES,
            "events.jsonl" | "series.csv" => MAX_RECORD_BYTES,
            _ if path.starts_with("fields/") && path.ends_with("/zarr.json") => {
                MAX_FIELD_METADATA_BYTES
            }
            _ => continue,
        };
        if item.size_bytes.get() > limit {
            return Err(metadata_limit(path, limit));
        }
    }
    let archive = app.archive(id)?;
    if archive.manifest() != &manifest {
        return Err(Error::Conflict(
            "run manifest changed during verification".into(),
        ));
    }
    Ok((archive, sha256))
}

fn read_manifest(path: &Path) -> Result<(RunManifest, Sha256)> {
    let read = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let directory = File::from(
        openat(CWD, path, read | OFlags::DIRECTORY, Mode::empty()).map_err(io::Error::from)?,
    );
    let file = File::from(
        openat(
            &directory,
            "manifest.json",
            read | OFlags::NONBLOCK,
            Mode::empty(),
        )
        .map_err(io::Error::from)?,
    );
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(Error::invalid("manifest.json must be a regular file"));
    }
    let limit = || metadata_limit("manifest.json", MAX_MANIFEST_BYTES);
    if metadata.len() > MAX_MANIFEST_BYTES {
        return Err(limit());
    }
    let mut bytes = Vec::new();
    file.take(MAX_MANIFEST_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(limit());
    }
    Ok((serde_json::from_slice(&bytes)?, digest(&bytes)))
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

fn metadata_limit(path: &str, limit: u64) -> Error {
    Error::invalid(format!(
        "{path} exceeds the {limit}-byte study summary limit"
    ))
}

//! Read and check the archive contract outside the CLI and worker.

use crate::fields::{path_problem, valid_name, valid_sha256};
use crate::fsguard::{self, Probe};
use flate2::bufread::GzDecoder;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use super::sha256;

#[derive(Deserialize)]
struct Entry {
    path: String,
    kind: String,
    size_bytes: u64,
    sha256: String,
}

pub(super) struct Archive {
    path: PathBuf,
    artefacts: BTreeMap<String, Entry>,
    pub manifest_sha256: String,
    pub manifest: Value,
}

impl Archive {
    pub fn open(root: &Path, response: &Value, study: &Value) -> Result<Self, String> {
        let run_id = response["run_id"]
            .as_str()
            .filter(|id| valid_name(id))
            .ok_or("CLI response has no safe run ID")?;
        let bytes = read_regular(root, &format!("{run_id}/manifest.json"))?;
        let manifest = read_json(&bytes, "archive manifest")?;
        if &manifest != response
            || manifest["schema_version"] != 1
            || manifest["state"] != "completed"
            || manifest["exit_code"] != 0
        {
            return Err("archive manifest does not match the successful CLI result".into());
        }
        let entries: Vec<Entry> = serde_json::from_value(manifest["artefacts"].clone())
            .map_err(|error| format!("invalid archive inventory: {error}"))?;
        let mut artefacts = BTreeMap::new();
        let mut field_bytes = 0_u64;
        for entry in entries {
            let path = &entry.path;
            if path_problem(path).is_some()
                || !valid_sha256(&entry.sha256)
                || !matches!(entry.kind.as_str(), "field" | "other")
                || (entry.kind == "field") != path.starts_with("fields/")
            {
                return Err(format!("invalid archive inventory entry {path:?}"));
            }
            if entry.kind == "field" {
                field_bytes = field_bytes
                    .checked_add(entry.size_bytes)
                    .ok_or("archive field byte count overflow")?;
            }
            if artefacts.insert(path.clone(), entry).is_some() {
                return Err("duplicate archive inventory entry".into());
            }
        }
        if manifest["resources"]["field_bytes"] != field_bytes {
            return Err("archive field byte count does not match the manifest".into());
        }
        let archive = Self {
            path: root.join(run_id),
            artefacts,
            manifest_sha256: sha256(&bytes),
            manifest,
        };
        let mut actual = BTreeSet::new();
        collect(&archive.path, "", &mut actual)?;
        actual.remove("manifest.json");
        if !actual.iter().eq(archive.artefacts.keys()) {
            return Err("published archive files differ from the manifest inventory".into());
        }
        for path in &actual {
            archive.read(path)?;
        }
        let resolved = archive.read("study.resolved.json")?;
        if archive.manifest["resolved_study_sha256"] != sha256(&resolved)
            || read_json(&resolved, "resolved study")? != *study
        {
            return Err("archive does not contain the requested study".into());
        }
        for record in ["events.jsonl", "series.csv"] {
            if !archive.artefacts.contains_key(record) {
                return Err(format!("archive is missing required record {record}"));
            }
        }
        Ok(archive)
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, String> {
        let entry = self
            .artefacts
            .get(name)
            .ok_or_else(|| format!("{name} absent from archive inventory"))?;
        let bytes = read_regular(&self.path, name)?;
        if entry.size_bytes != bytes.len() as u64 || entry.sha256 != sha256(&bytes) {
            return Err(format!("archive integrity check failed for {name}"));
        }
        Ok(bytes)
    }

    /// The D0 control records two frames of a single binary64 signal.
    pub fn control_final_signal(&self, study: &Value, columns: usize) -> Result<Vec<f64>, String> {
        let group = read_json(&self.read("fields/zarr.json")?, "Zarr group")?;
        let array = read_json(
            &self.read("fields/dummy_signal/zarr.json")?,
            "Zarr synthetic signal",
        )?;
        let time = group
            .pointer("/attributes/time")
            .ok_or("missing Zarr time")?;
        if group["zarr_format"] != 3
            || group["node_type"] != "group"
            || group["attributes"]["grid"] != study["domain"]["grid"]
            || group["attributes"]["projected_crs"] != study["domain"]["projected_crs"]
            || group["attributes"]["vertical_datum"] != study["domain"]["vertical_datum"]
            || time["start_time_utc"] != study["conditions"]["start_time_utc"]
            || time["period_s"] != 1
            || time["frame_count"] != 2
            || self.manifest["engine"]["precision"] != "f64"
            || array["zarr_format"] != 3
            || array["node_type"] != "array"
            || array["shape"] != json!([2, 1, columns])
            || array["data_type"] != "float64"
            || array["dimension_names"] != json!(["time", "y", "x"])
            || array["chunk_grid"]
                != json!({"name":"regular","configuration":{"chunk_shape":[1,1,columns]}})
            || array["chunk_key_encoding"]
                != json!({"name":"default","configuration":{"separator":"/"}})
            || array["codecs"]
                != json!([
                    {"name":"bytes","configuration":{"endian":"little"}},
                    {"name":"gzip","configuration":{"level":6}}
                ])
        {
            return Err("unsupported or inconsistent synthetic Zarr layout".into());
        }
        let initial = self.read("fields/dummy_signal/c/0/0/0")?;
        decode_signal(&initial, columns)?;
        let final_frame = self.read("fields/dummy_signal/c/1/0/0")?;
        decode_signal(&final_frame, columns)
    }
}

fn read_regular(root: &Path, path: &str) -> Result<Vec<u8>, String> {
    match fsguard::probe(root, path) {
        Probe::File => fsguard::read_confined(root, path),
        Probe::Empty => Ok(Vec::new()),
        _ => Err(format!(
            "expected a confined regular archive file at {path}"
        )),
    }
}

fn collect(root: &Path, prefix: &str, paths: &mut BTreeSet<String>) -> Result<(), String> {
    let dir = root.join(prefix);
    for entry in fs::read_dir(&dir).map_err(|error| format!("read archive: {error}"))? {
        let entry = entry.map_err(|error| format!("read archive entry: {error}"))?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| "non-UTF-8 archive path")?;
        let path = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if path_problem(&path).is_some() {
            return Err(format!("invalid archive path {path:?}"));
        }
        let kind = entry
            .file_type()
            .map_err(|error| format!("{path}: {error}"))?;
        if kind.is_dir() {
            collect(root, &path, paths)?;
        } else if kind.is_file() {
            paths.insert(path);
        } else {
            return Err(format!(
                "archive entry {path} is neither a directory nor a regular file"
            ));
        }
    }
    Ok(())
}

fn read_json(bytes: &[u8], name: &str) -> Result<Value, String> {
    serde_json::from_slice(bytes).map_err(|error| format!("{name}: {error}"))
}

fn decode_signal(bytes: &[u8], columns: usize) -> Result<Vec<f64>, String> {
    let expected = columns.checked_mul(8).ok_or("field size overflow")?;
    let mut raw = Vec::new();
    let mut decoder = GzDecoder::new(bytes);
    (&mut decoder)
        .take(expected as u64 + 1)
        .read_to_end(&mut raw)
        .map_err(|error| format!("unreadable synthetic field chunk: {error}"))?;
    if raw.len() != expected || !decoder.get_ref().is_empty() {
        return Err("synthetic field chunk does not have the declared shape".into());
    }
    raw.chunks_exact(8)
        .map(|word| {
            let value = f64::from_le_bytes(word.try_into().expect("8 byte chunk"));
            value
                .is_finite()
                .then_some(value)
                .ok_or_else(|| "nonfinite synthetic field value".into())
        })
        .collect()
}

#[cfg(test)]
mod tests;

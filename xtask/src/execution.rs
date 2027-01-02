//! External execution and case verdicts. The runner links no simulation code.

mod archive;
mod control;
mod cordoba;
pub mod smoke;
mod wet;
pub(crate) use wet::oracle_inputs::export as export_oracle_inputs;
pub(crate) use wet::workers::check_identity;

use crate::fields::{hex, valid_capability};
use crate::model::{Case, Threshold};
use hydroflow_model::hydraulic::{HydraulicStudy, Scheme};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

pub const CONTROL_REPORT: &str = "validation/reports/control/smoke.json";

#[derive(Default)]
pub struct Outcome {
    pub verdict: &'static str,
    pub reason: Option<String>,
    pub missing_capabilities: Vec<String>,
    pub metrics: Vec<Measurement>,
    pub runs: Vec<Run>,
    pub trace_controls: Vec<crate::trace::TraceControl>,
    pub duration_s: Option<f64>,
    pub input_replay: Option<InputReplay>,
}

#[derive(Serialize)]
pub struct InputReplay {
    pub generator: &'static str,
    pub case_sha256: String,
    pub corpus_sha256: String,
    pub seed: u32,
    pub draws: usize,
}

#[derive(Serialize)]
pub struct Measurement {
    pub name: String,
    pub value: f64,
    pub basis: &'static str,
    pub grids: Vec<i64>,
    pub errors: Vec<f64>,
    pub adjacent_orders: Vec<f64>,
    pub comparisons: Vec<Comparison>,
}

#[derive(Serialize)]
pub struct Comparison {
    pub config: String,
    pub kind: String,
    pub threshold: f64,
    pub passed: bool,
}

impl Comparison {
    pub(crate) fn new(value: f64, threshold: &Threshold) -> Result<Self, String> {
        if !value.is_finite() {
            return Err("measured value must be finite".into());
        }
        let passed = match threshold.kind.as_str() {
            "max" => value >= 0.0 && value <= threshold.value,
            "min" => value >= threshold.value,
            _ => return Err(format!("invalid threshold kind {}", threshold.kind)),
        };
        Ok(Self {
            config: threshold.config.clone(),
            kind: threshold.kind.clone(),
            threshold: threshold.value,
            passed,
        })
    }
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum Run {
    Archive(ArchiveRun),
    Hydraulic(wet::HydraulicRun),
    Cordoba(cordoba::CordobaRun),
}

#[derive(Serialize)]
pub struct ArchiveRun {
    pub run_id: String,
    pub cells: usize,
    pub elapsed_s: u64,
    pub cli_duration_s: f64,
    pub archive_duration_s: f64,
    pub manifest_sha256: String,
    pub engine: Value,
}

pub struct Cli {
    pub sha256: String,
    pub capabilities: BTreeSet<String>,
    /// Replaces the scheme of every study.
    pub scheme: Option<Scheme>,
    path: PathBuf,
}

impl Cli {
    pub fn open(path: &Path, scheme: Option<&str>) -> Result<Self, String> {
        let scheme = scheme
            .map(|kind| serde_json::from_value(serde_json::json!({"kind": kind})))
            .transpose()
            .map_err(|error| format!("invalid scheme: {error}"))?;
        let path = path
            .canonicalize()
            .map_err(|error| format!("resolve CLI {}: {error}", path.display()))?;
        if !path.is_file() {
            return Err(format!("CLI {} must be a regular file", path.display()));
        }
        let sha256 = hash_file(&path).map_err(|error| format!("hash CLI: {error}"))?;
        let output = Command::new(&path)
            .arg("capabilities")
            .output()
            .map_err(|error| format!("query CLI capabilities: {error}"))?;
        let response: Value = read_response(output)?;
        let capabilities = response["capabilities"]
            .as_array()
            .ok_or("CLI capability response must contain an array")?;
        let mut found = BTreeSet::new();
        for capability in capabilities {
            let item = capability
                .as_str()
                .filter(|item| valid_capability(item))
                .ok_or("CLI returned an invalid capability identifier")?;
            if !found.insert(item.to_owned()) {
                return Err(format!("CLI capability {item} declared more than once"));
            }
        }
        Ok(Self {
            sha256,
            scheme,
            path,
            capabilities: found,
        })
    }

    fn with_scheme(&self, study: &HydraulicStudy) -> HydraulicStudy {
        let mut study = study.clone();
        if self.scheme.is_some() {
            study.scheme.clone_from(&self.scheme);
        }
        study
    }

    fn launch(&self, run_root: &Path, study_file: &Path) -> Result<Value, String> {
        read_response(
            Command::new(&self.path)
                .arg("--root")
                .arg(run_root)
                .arg("run")
                .arg(study_file)
                .output()
                .map_err(|error| format!("launch CLI: {error}"))?,
        )
    }
}

fn read_response<T: serde::de::DeserializeOwned>(
    output: std::process::Output,
) -> Result<T, String> {
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "CLI exited {}: {}",
            output.status,
            stderr.trim().chars().take(500).collect::<String>()
        ));
    }
    serde_json::from_slice(&output.stdout).map_err(|error| format!("invalid CLI JSON: {error}"))
}

pub fn evaluate(
    root: &Path,
    case: &Case,
    cli: Option<&Cli>,
    control_capabilities: Option<&BTreeSet<String>>,
) -> Outcome {
    if case.status != "ready" {
        return Outcome {
            verdict: "draft-not-counted",
            ..Outcome::default()
        };
    }
    let Some(cli) = cli else {
        return Outcome {
            verdict: "waiting-engine",
            reason: Some("no CLI executable was supplied".into()),
            missing_capabilities: case.requires.clone(),
            ..Outcome::default()
        };
    };
    let capabilities = control_capabilities.unwrap_or(&cli.capabilities);
    let missing: Vec<_> = case
        .requires
        .iter()
        .filter(|requirement| !capabilities.contains(*requirement))
        .cloned()
        .collect();
    if !missing.is_empty() {
        return Outcome {
            verdict: "skipped",
            reason: Some("the CLI does not declare every required capability".into()),
            missing_capabilities: missing,
            ..Outcome::default()
        };
    }
    if control_capabilities.is_some() {
        return control::evaluate(case, cli);
    }
    if case.id == "l08-identite-fils" && !cli.capabilities.contains("worker-count") {
        return Outcome {
            verdict: "skipped",
            reason: Some("D1-7 requires actual worker-count control for 1, 2 and 8 threads in addition to the frozen case capabilities".into()),
            missing_capabilities: vec!["worker-count".into()],
            ..Outcome::default()
        };
    }
    if case.id == "m01-ressauts-obstacle" {
        return cordoba::evaluate(root, case, cli);
    }
    wet::evaluate(root, case, cli).unwrap_or_else(|| Outcome {
        verdict: "skipped",
        reason: Some("no scientific study and metric adapter is registered for this case".into()),
        ..Outcome::default()
    })
}

pub fn engine_source_sha256(root: &Path) -> Result<Option<String>, String> {
    use crate::fsguard::{self, Probe};

    let engine_manifest = "crates/hydroflow-engine/Cargo.toml";
    match fsguard::probe(root, engine_manifest) {
        Probe::Missing(_) => return Ok(None),
        Probe::File => (),
        problem => return Err(fsguard::explain(engine_manifest, &problem)),
    }
    let source = root.join("crates/hydroflow-engine");
    let result = || -> io::Result<String> {
        let mut files = vec![PathBuf::from("Cargo.toml")];
        rust_sources(&source, Path::new("src"), &mut files)?;
        files.sort();
        let mut digest = Sha256::new();
        for file in files {
            if !source.join(&file).symlink_metadata()?.is_file() {
                return Err(io::Error::other(format!("invalid engine source {file:?}")));
            }
            digest.update(file.as_os_str().as_encoded_bytes());
            digest.update([0]);
            let mut reader = File::open(source.join(file))?;
            let mut contents = Sha256::new();
            io::copy(&mut reader, &mut contents)?;
            digest.update(contents.finalize());
        }
        Ok(hex(&digest.finalize()))
    };
    result()
        .map(Some)
        .map_err(|error| format!("hash engine sources: {error}"))
}

fn rust_sources(root: &Path, relative: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    let dir = root.join(relative);
    if !dir.symlink_metadata()?.is_dir() {
        return Err(io::Error::other(format!(
            "invalid engine source directory {dir:?}"
        )));
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = relative.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            rust_sources(root, &path, files)?;
        } else if kind.is_symlink() {
            return Err(io::Error::other(format!("linked engine source {path:?}")));
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
    Ok(())
}

pub(super) fn sha256(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn hash_file(path: &Path) -> io::Result<String> {
    let mut digest = Sha256::new();
    io::copy(&mut File::open(path)?, &mut digest)?;
    Ok(hex(&digest.finalize()))
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> io::Result<Self> {
        use std::os::unix::fs::DirBuilderExt;

        let mut builder = fs::DirBuilder::new();
        builder.mode(0o700);
        let temp = std::env::temp_dir().canonicalize()?;
        let tick = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        static SERIAL: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let serial = SERIAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = temp.join(format!(
            "hydroflow-validation-{}-{tick}-{serial}",
            std::process::id()
        ));
        builder.create(&dir)?;
        Ok(Self(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

//! Load the locked per-run final records before launching the engine.

use super::super::{Case, Frame, StudyRun, cases::Setup, sha256, step_cap};
use crate::{fields::valid_sha256, fsguard::read_confined};
use hydroflow_model::hydraulic::Stop;
use serde::Deserialize;
use std::path::Path;

const REPORT: &str = "validation/reports/gates/d1/threads/standard.json";
const REVISION: &str = "1e54e90be6cd9dcf87db8dc8ec4bf1b88f5b4bc7";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Archive {
    format: u32,
    regression_case: String,
    scientific_case: String,
    scientific_case_sha256: String,
    commit: String,
    report_path: String,
    report_sha256: String,
    engine_sha256: String,
    cli_sha256: String,
    toolchain: String,
    scheme_config: String,
    precision: String,
    threads: u32,
    runs: Vec<ArchivedRun>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArchivedRun {
    run_id: String,
    nx: usize,
    ny: usize,
    steps: u64,
    study_sha256: String,
    trace_sha256: String,
    elapsed_s: f64,
    final_sha256: String,
}

pub(super) fn load(
    root: &Path,
    case: &Case,
    source_id: &str,
    studies: &[StudyRun],
) -> Result<Vec<Frame>, String> {
    let directory = format!("validation/references/regression/{}", case.id);
    let path = format!("{directory}/provenance.json");
    let bytes = read_locked(root, case, &path)?;
    let archive: Archive = serde_json::from_slice(&bytes)
        .map_err(|error| format!("invalid regression provenance: {error}"))?;
    archive.check_identity(case, source_id, studies)?;
    let report = read_confined(root, REPORT)?;
    if sha256(&report) != archive.report_sha256 {
        return Err("scientific report differs from archived provenance".into());
    }
    archive
        .runs
        .iter()
        .zip(studies)
        .map(|(run, input)| {
            run.check_study(input, step_cap(source_id))?;
            let path = format!("{directory}/{}.f64le", input.label);
            let bytes = read_locked(root, case, &path)?;
            run.decode(&bytes)
                .map_err(|error| format!("{}: {error}", input.label))
        })
        .collect()
}

impl Archive {
    fn check_identity(
        &self,
        case: &Case,
        source_id: &str,
        studies: &[StudyRun],
    ) -> Result<(), String> {
        let setup = Setup(case.setup.as_ref().ok_or("missing regression setup")?);
        let text = |key| setup.0.get(key).and_then(toml::Value::as_str);
        if case.family != "regression"
            || case.reference.kind != "engine-archive"
            || self.format != 1
            || self.regression_case != case.id
            || self.scientific_case != source_id
            || self.commit != REVISION
            || self.report_path != REPORT
            || [
                &self.scientific_case_sha256,
                &self.report_sha256,
                &self.engine_sha256,
                &self.cli_sha256,
            ]
            .into_iter()
            .any(|value| !valid_sha256(value))
            || self.toolchain.trim().is_empty()
            || self.scheme_config != "order1"
            || self.precision != "double"
            || self.threads != 1
            || text("scientific_case") != Some(source_id)
            || text("scheme_config") != Some(self.scheme_config.as_str())
            || text("precision") != Some(self.precision.as_str())
            || setup.count("threads")? != self.threads as usize
        {
            return Err("invalid or unrecognized regression archive provenance".into());
        }
        if studies.is_empty()
            || self.runs.len() != studies.len()
            || case.reference.files.len() != studies.len() + 1
        {
            return Err("regression archive run or reference count mismatch".into());
        }
        Ok(())
    }
}

impl ArchivedRun {
    fn check_study(&self, input: &StudyRun, max_steps: u64) -> Result<(), String> {
        let time = self.elapsed_s;
        if self.run_id != input.label
            || (self.nx, self.ny) != (input.study.nx, input.study.ny)
            || !(1..=max_steps).contains(&self.steps)
            || !time.is_finite()
            || time <= 0.0
            || !valid_sha256(&self.trace_sha256)
        {
            return Err(format!("archive run identity mismatch for {}", input.label));
        }
        let stops_as_expected = match input.study.stop {
            Stop::Steps(steps) => self.steps == steps,
            Stop::Time(seconds) => time == seconds,
        };
        let study = serde_json::to_vec(&input.study)
            .map_err(|error| format!("encode regression study: {error}"))?;
        if !stops_as_expected || self.study_sha256 != sha256(&study) {
            return Err(format!("archive study differs for {}", input.label));
        }
        Ok(())
    }

    fn decode(&self, bytes: &[u8]) -> Result<Frame, String> {
        let cells = self.nx * self.ny;
        if bytes.len() != 16 + 24 * cells {
            return Err("incorrect regression record shape".into());
        }
        if sha256(bytes) != self.final_sha256 {
            return Err("final record digest differs from provenance".into());
        }
        let decode_word = |word: &[u8]| u64::from_le_bytes(word.try_into().unwrap());
        if decode_word(&bytes[..8]) != self.steps
            || decode_word(&bytes[8..16]) != self.elapsed_s.to_bits()
        {
            return Err("final record step or time differs from provenance".into());
        }
        let values = |field: &[u8]| {
            field
                .chunks_exact(8)
                .map(|word| f64::from_bits(decode_word(word)))
                .collect::<Vec<_>>()
        };
        let payload = &bytes[16..];
        let frame = Frame {
            h: values(&payload[..8 * cells]),
            qx: values(&payload[8 * cells..16 * cells]),
            qy: values(&payload[16 * cells..]),
        };
        if !frame
            .h
            .iter()
            .all(|value| value.is_finite() && *value >= 0.0)
            || frame
                .qx
                .iter()
                .chain(&frame.qy)
                .any(|value| !value.is_finite())
        {
            return Err("invalid depth or discharge in final regression record".into());
        }
        Ok(frame)
    }
}

fn read_locked(root: &Path, case: &Case, path: &str) -> Result<Vec<u8>, String> {
    let mut files = case
        .reference
        .files
        .iter()
        .filter(|file| file.path.as_deref() == Some(path));
    let entry = files
        .next()
        .ok_or_else(|| format!("unlisted regression reference {path}"))?;
    if entry.manifest.is_some() || files.next().is_some() {
        return Err(format!("expected one local regression reference {path}"));
    }
    let bytes = read_confined(root, path)?;
    let actual = sha256(&bytes);
    if entry.sha256.as_deref() != Some(actual.as_str()) {
        return Err(format!("regression reference digest mismatch for {path}"));
    }
    Ok(bytes)
}

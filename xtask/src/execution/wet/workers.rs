//! L08 repeats the locked A11 study with explicitly verified worker counts.

#[cfg(test)]
mod tests;

use super::{
    Case, Cli, Frame, HydraulicRun, MetricValue, Outcome, Run, Scratch, StudyRun,
    attach_measurements, basins, run_with_worker_count, sha256,
};
use crate::{execution::hash_file, fsguard::read_confined, lock::LOCK_PATH, model::parse_case};
use serde::Serialize;
use std::path::Path;

pub(super) const CASE: &str = "l08-identite-fils";
const A11: &str = "a11-thacker-plan";
const A11_PATH: &str = "validation/cases/a11-thacker-plan/case.toml";
const INITIALIZER: &str = "validation/references/analytic/thacker_planar.py";
const SERIALIZATION: &str = "binary64-le-h-qx-qy-row-major-v1";
const COUNTS: [u32; 3] = [1, 2, 8];

#[derive(Clone, Serialize)]
pub(super) struct IdentityEvidence {
    requested_threads: u32,
    effective_threads: u32,
    final_state_sha256: String,
    final_state_matches_single_thread: bool,
    trace_matches_single_thread: bool,
    final_state_serialization: &'static str,
    replayed_case_sha256: String,
    initializer_sha256: String,
}

pub(super) fn measure(
    root: &Path,
    case: &Case,
    cli: &Cli,
    outcome: &mut Outcome,
) -> Result<(), String> {
    let (a11, case_digest, initializer_digest) = replay_identity(root, case)?;
    let (study, step_cap) = basins::a11_replay(root, &a11)?;
    let mut input = StudyRun {
        label: String::new(),
        study,
    };
    let scratch =
        Scratch::new().map_err(|error| format!("create worker replay directory: {error}"))?;

    check_cli(cli)?;
    let mut baseline: Option<(HydraulicRun, Vec<u8>)> = None;
    let mut mismatches = 0;
    let mut trace_only = Vec::new();
    for (index, workers) in COUNTS.into_iter().enumerate() {
        input.label = format!("threads-{workers}");
        let (mut run, frame) = run_with_worker_count(
            cli,
            &scratch.0,
            index,
            &input,
            step_cap,
            Some(workers),
            |_, _, _| Ok(()),
        )
        .map_err(|error| format!("L08 with {workers} workers: {error}"))?;
        check_cli(cli)?;
        let canonical = canonical_state(&frame, input.study.h.len())?;
        let (final_matches, trace_matches) = match &baseline {
            Some((reference, reference_bytes)) => {
                compare(reference, reference_bytes, &run, &canonical)?
            }
            None => (true, true),
        };
        if final_matches && !trace_matches {
            trace_only.push(workers);
        }
        mismatches += usize::from(!final_matches);
        run.worker_identity = Some(Box::new(IdentityEvidence {
            requested_threads: workers,
            effective_threads: run.threads,
            final_state_sha256: sha256(&canonical),
            final_state_matches_single_thread: final_matches,
            trace_matches_single_thread: trace_matches,
            final_state_serialization: SERIALIZATION,
            replayed_case_sha256: case_digest.clone(),
            initializer_sha256: initializer_digest.clone(),
        }));
        if baseline.is_none() {
            baseline = Some((run.clone(), canonical));
        }
        outcome.runs.push(Run::Hydraulic(run));
    }

    attach_measurements(
        case,
        outcome,
        [(
            vec![MetricValue::scalar(
                "hash-mismatch-count",
                mismatches as f64,
            )],
            "canonical-final-state-byte-comparison",
        )],
    )?;
    if !trace_only.is_empty() {
        return Err(format!(
            "L08 worker runs {trace_only:?} match the single-thread final state but differ in their full traces"
        ));
    }
    Ok(())
}

fn check_cli(cli: &Cli) -> Result<(), String> {
    let digest =
        hash_file(&cli.path).map_err(|error| format!("hash worker replay CLI: {error}"))?;
    if digest != cli.sha256 {
        return Err("CLI executable changed during the worker-count comparison".into());
    }
    Ok(())
}

fn replay_identity(root: &Path, case: &Case) -> Result<(Case, String, String), String> {
    let setup = case.setup.as_ref().ok_or("missing L08 setup")?;
    let field = |key| {
        setup
            .get(key)
            .and_then(toml::Value::as_str)
            .ok_or_else(|| format!("missing L08 setup.{key}"))
    };
    for (key, expected) in [
        ("replayed_case", A11),
        ("replayed_case_path", A11_PATH),
        ("initializer_path", INITIALIZER),
        ("serialization", SERIALIZATION),
        (
            "serialization_spec",
            "validation/reports/gates/r0/reproducibility/README.md",
        ),
    ] {
        if field(key)? != expected {
            return Err(format!("L08 setup.{key} differs from the frozen replay"));
        }
    }
    let counts = setup.get("thread_counts").and_then(toml::Value::as_array);
    if !counts.is_some_and(|counts| {
        counts
            .iter()
            .map(toml::Value::as_integer)
            .eq(COUNTS.map(|count| Some(i64::from(count))))
    }) {
        return Err("L08 requires exactly 1, 2 and 8 worker runs in that order".into());
    }
    let bytes =
        read_confined(root, A11_PATH).map_err(|error| format!("read L08 replay case: {error}"))?;
    let case_digest = sha256(&bytes);
    if field("replayed_case_sha256")? != case_digest {
        return Err("L08 replayed A11 case digest mismatch".into());
    }
    let lock = read_confined(root, LOCK_PATH)?;
    check_lock_entry(
        std::str::from_utf8(&lock).map_err(|error| error.to_string())?,
        &case_digest,
    )?;
    let initializer = read_confined(root, INITIALIZER)?;
    let initializer_digest = sha256(&initializer);
    if field("initializer_sha256")? != initializer_digest {
        return Err("L08 replayed A11 initializer digest mismatch".into());
    }
    let a11 = parse_case(std::str::from_utf8(&bytes).map_err(|error| error.to_string())?)?;
    Ok((a11, case_digest, initializer_digest))
}

fn check_lock_entry(lock: &str, digest: &str) -> Result<(), String> {
    let mut entries = lock.lines().filter_map(|line| {
        let (hash, path) = line.split_once("  ")?;
        (path == A11_PATH).then_some(hash)
    });
    if entries.next() != Some(digest) || entries.next().is_some() {
        return Err("L08 requires one matching A11 case digest in validation/cases.lock".into());
    }
    Ok(())
}

fn canonical_state(frame: &Frame, cells: usize) -> Result<Vec<u8>, String> {
    if [&frame.h, &frame.qx, &frame.qy]
        .iter()
        .any(|field| field.len() != cells)
        || cells == 0
    {
        return Err("invalid canonical final-state dimensions".into());
    }
    let size = cells
        .checked_mul(24)
        .ok_or("canonical final-state size overflows")?;
    let mut bytes = Vec::with_capacity(size);
    for (cell, ((&h, &qx), &qy)) in frame.h.iter().zip(&frame.qx).zip(&frame.qy).enumerate() {
        for value in [h, qx, qy] {
            if !value.is_finite() {
                return Err(format!(
                    "nonfinite canonical final-state value at cell {cell}"
                ));
            }
            bytes.extend(value.to_le_bytes());
        }
    }
    Ok(bytes)
}

fn compare(
    baseline: &HydraulicRun,
    baseline_bytes: &[u8],
    candidate: &HydraulicRun,
    candidate_bytes: &[u8],
) -> Result<(bool, bool), String> {
    if baseline.study_sha256 != candidate.study_sha256
        || baseline.nx != candidate.nx
        || baseline.ny != candidate.ny
        || baseline.cells != candidate.cells
        || baseline.elapsed_s.to_bits() != candidate.elapsed_s.to_bits()
    {
        return Err(format!("L08 run metadata differs at {}", candidate.run_id));
    }
    // Check cumulative volume accounting independently of the field-only
    // metric. Wall-only L08 has no open faces. The order control exercises
    // the same comparison on a one-step outlet with three distinct blocks.
    let bits = |run: &HydraulicRun| {
        run.boundary_balance.as_ref().map(|b| {
            [
                Some(b.inflow_m3.to_bits()),
                Some(b.outflow_m3.to_bits()),
                Some(b.backflow_m3.to_bits()),
                b.first_backflow_s.map(f64::to_bits),
                b.first_approximate_outflow_s.map(f64::to_bits),
            ]
        })
    };
    if bits(baseline) != bits(candidate) {
        return Err("worker identity: boundary ledger differs".into());
    }
    // The frozen metric compares canonical bytes. Trace identity is a separate
    // execution check and cannot change the mismatch count.
    let final_matches = baseline_bytes == candidate_bytes;
    let trace_matches =
        baseline.steps == candidate.steps && baseline.trace_sha256 == candidate.trace_sha256;
    Ok((final_matches, trace_matches))
}

/// Exercise the production identity test on a one-step negative control.
/// This produces no scientific report and allows a separate altered executable.
pub(crate) fn check_identity(
    study: &Path,
    reference: &Path,
    candidate: &Path,
) -> Result<(), String> {
    let study = std::fs::read(study).map_err(|e| e.to_string())?;
    let input = StudyRun {
        label: "block-order-probe".to_string(),
        study: serde_json::from_slice(&study).map_err(|e| e.to_string())?,
    };
    let scratch = Scratch::new().map_err(|e| e.to_string())?;
    let run = |path: &Path, n| {
        let cli = Cli::open(path, None)?;
        let (run, frame) = run_with_worker_count(
            &cli,
            &scratch.0,
            n as usize,
            &input,
            1,
            Some(n),
            |_, _, _| Ok(()),
        )?;
        check_cli(&cli)?;
        let bytes = canonical_state(&frame, input.study.h.len())?;
        Ok::<_, String>((run, bytes))
    };
    let (baseline, base_bytes) = run(reference, 1)?;
    let (other, other_bytes) = run(candidate, 8)?;
    if compare(&baseline, &base_bytes, &other, &other_bytes)? != (true, true) {
        return Err("worker identity: state or trace differs".into());
    }
    Ok(())
}

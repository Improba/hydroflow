use super::*;
use crate::{execution::sha256, model::parse_case};
use std::fs;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn fixture(id: &str) -> (Case, &'static str, Vec<super::super::StudyRun>) {
    let path = root().join(format!("validation/cases/{id}/case.toml"));
    let case = parse_case(&fs::read_to_string(path).unwrap()).unwrap();
    let source = source_case(id).unwrap();
    let scientific = Case {
        id: source.into(),
        ..case.clone()
    };
    (case, source, cases::studies(&scientific).unwrap().unwrap())
}

#[test]
fn accepts_all_archived_records_and_rejects_changed_study() {
    for id in [R01, R02] {
        let (case, source, mut studies) = fixture(id);
        let frames = archive::load(root(), &case, source, &studies).unwrap();
        assert_eq!(frames.len(), studies.len());
        for (frame, input) in frames.iter().zip(&studies) {
            assert_eq!(frame.h.len(), input.study.nx * input.study.ny);
        }
        studies[0].study.cfl = 0.8;
        let error = archive::load(root(), &case, source, &studies).unwrap_err();
        assert!(error.contains("archive study differs"), "{error}");
    }
}

fn copy_references(case: &Case) -> Scratch {
    let scratch = Scratch::new().unwrap();
    let paths = case
        .reference
        .files
        .iter()
        .map(|entry| entry.path.as_deref().unwrap())
        .chain(["validation/reports/gates/d1/threads/standard.json"]);
    for relative in paths {
        let path = scratch.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::copy(root().join(relative), path).unwrap();
    }
    scratch
}

fn reference_path(case: &Case, name: &str) -> String {
    format!("validation/references/regression/{}/{name}", case.id)
}

fn update_hash(case: &mut Case, path: &str, bytes: &[u8]) {
    let entry = case
        .reference
        .files
        .iter_mut()
        .find(|entry| entry.path.as_deref() == Some(path))
        .unwrap();
    entry.sha256 = Some(sha256(bytes));
}

#[test]
fn rejects_bad_digest_and_shape() {
    let (mut case, source, studies) = fixture(R01);
    let scratch = copy_references(&case);
    let relative = reference_path(&case, "square-100.f64le");
    let path = scratch.0.join(&relative);
    let mut bytes = fs::read(&path).unwrap();

    bytes[16] ^= 1;
    fs::write(&path, &bytes).unwrap();
    let error = archive::load(&scratch.0, &case, source, &studies).unwrap_err();
    assert!(error.contains("reference digest mismatch"), "{error}");

    update_hash(&mut case, &relative, &bytes);
    let error = archive::load(&scratch.0, &case, source, &studies).unwrap_err();
    assert!(error.contains("differs from provenance"), "{error}");

    bytes.truncate(bytes.len() - 8);
    fs::write(&path, &bytes).unwrap();
    update_hash(&mut case, &relative, &bytes);
    let error = archive::load(&scratch.0, &case, source, &studies).unwrap_err();
    assert!(
        error.contains("incorrect regression record shape"),
        "{error}"
    );
}

#[test]
fn rejects_swapped_strip_run_identities() {
    let (mut case, source, studies) = fixture(R02);
    let scratch = copy_references(&case);
    let relative = reference_path(&case, "provenance.json");
    let path = scratch.0.join(&relative);
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    manifest["runs"].as_array_mut().unwrap().swap(0, 1);
    let bytes = serde_json::to_vec(&manifest).unwrap();
    fs::write(&path, &bytes).unwrap();
    update_hash(&mut case, &relative, &bytes);
    let error = archive::load(&scratch.0, &case, source, &studies).unwrap_err();
    assert!(error.contains("archive run identity mismatch"), "{error}");
}

#[test]
fn detects_maximum_cell_deviations_in_all_fields() {
    let (case, source, studies) = fixture(R02);
    let mut reference = archive::load(root(), &case, source, &studies).unwrap();
    let mut altered = archive::load(root(), &case, source, &studies).unwrap();
    let (reference, altered) = (reference.last_mut().unwrap(), altered.last_mut().unwrap());
    *altered.h.last_mut().unwrap() += 1e-12;
    *altered.qx.last_mut().unwrap() += 1e-12;
    *altered.qy.last_mut().unwrap() += 1e-12;
    let measurements = METRICS
        .into_iter()
        .zip(deviations(reference, altered).unwrap())
        .map(|(name, value)| MetricValue::scalar(name, value))
        .collect();
    let mut outcome = Outcome::default();
    attach_measurements(
        &case,
        &mut outcome,
        [(measurements, "engine-archive-final-state")],
    )
    .unwrap();
    assert_eq!(outcome.metrics.len(), 3);
    for metric in outcome.metrics {
        assert_eq!(metric.comparisons.len(), 1);
        assert!(!metric.comparisons[0].passed, "{}", metric.name);
    }
}

#[test]
#[ignore = "requires the pinned release CLI"]
fn replays_frozen_cli() {
    let cli = Cli::open(&root().join(".work/reference-cli"), None).unwrap();
    assert_eq!(
        cli.sha256,
        "de1fa93ae6a464a4f1969b6301a4d6b5a60e6e3ee3f5d0c591ff278bc8463eaa"
    );
    for id in [R01, R02] {
        let (case, _, studies) = fixture(id);
        let mut outcome = Outcome::default();
        measure(root(), &case, &cli, &mut outcome).unwrap();
        assert_eq!(outcome.runs.len(), studies.len());
        assert_eq!(outcome.metrics.len(), 3);
        for metric in outcome.metrics {
            assert_eq!(metric.value, 0.0, "{}", metric.name);
            assert!(
                metric
                    .comparisons
                    .iter()
                    .all(|comparison| comparison.passed)
            );
        }
    }
}

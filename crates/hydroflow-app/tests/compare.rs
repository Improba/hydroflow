use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use hydroflow_app::compare;
use hydroflow_model::{
    contract::{Count, Finite, Timestamp},
    manifest::{FloatPrecision, RunId, RunManifest},
    study::{FieldDimensions, FieldName, Study},
};
use hydroflow_store::{ArchiveWriter, FieldFrame, RunArchive};

const STUDY: &[u8] = include_bytes!("../../hydroflow-model/examples/dummy.json");
const MANIFEST: &[u8] = include_bytes!("../../hydroflow-model/examples/manifest.json");
static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        loop {
            let id = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("hydroflow-compare-{}-{id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create test directory: {error}"),
            }
        }
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn study() -> Study {
    serde_json::from_slice(STUDY).unwrap()
}

fn archive(path: &Path, id: &str, study: &Study, value: impl Fn(u32, usize) -> f64) -> RunArchive {
    let run_id = RunId::new(id).unwrap();
    let mut writer = ArchiveWriter::new(path, run_id.clone(), study, FloatPrecision::F64).unwrap();
    for step in (0..=study.step_count()).step_by(study.outputs.every_steps.get() as usize) {
        let elapsed_s = step * study.numerics.time_step_s.get();
        let data: Vec<Vec<f64>> = study
            .outputs
            .fields
            .iter()
            .map(|field| {
                let samples = match field.dimensions {
                    FieldDimensions::Scalar {} => 1,
                    FieldDimensions::HorizontalGrid { .. } => {
                        study.domain.grid.cell_count() as usize
                    }
                };
                (0..samples).map(|cell| value(elapsed_s, cell)).collect()
            })
            .collect();
        let values = study
            .outputs
            .fields
            .iter()
            .zip(&data)
            .map(|(field, data)| (field.name, data.as_slice()))
            .collect::<Vec<_>>();
        writer
            .append_frame(FieldFrame {
                elapsed_s,
                values: &values,
            })
            .unwrap();
    }
    let mut manifest: RunManifest = serde_json::from_slice(MANIFEST).unwrap();
    manifest.run_id = run_id;
    writer.finish(manifest).unwrap()
}

#[test]
fn compares_only_common_quantities_across_all_frames_and_cells() {
    let sandbox = Sandbox::new();
    let mut left_study = study();
    let mut right_study = study();
    left_study.outputs.fields[1].dimensions = FieldDimensions::Scalar {};
    right_study.outputs.fields[1].dimensions = FieldDimensions::Scalar {};
    right_study.outputs.fields.pop();
    right_study.outputs.fields.reverse();
    let left = archive(&sandbox.0, "left", &left_study, |_, _| 16.0);
    let right = archive(&sandbox.0, "right", &right_study, |time, cell| {
        if time == 2 && cell % 2 == 0 {
            20.0
        } else {
            14.0
        }
    });

    let result = compare(&left, &right).unwrap();
    assert_eq!(result.frame_count, 3);
    assert_eq!(result.left_run_id.as_str(), "left");
    assert_eq!(result.right_run_id.as_str(), "right");
    assert_eq!(result.variables.len(), 2);

    let grid = &result.variables[0];
    assert_eq!(grid.name, FieldName::DummySignal);
    assert_eq!(grid.sample_count, 36);
    assert_eq!(grid.max_absolute_difference, 4.0);
    assert_eq!(
        grid.mean_absolute_difference,
        (6.0 * 4.0 + 30.0 * 2.0) / 36.0
    );
    assert_eq!(grid.signed_bias, (6.0 * 4.0 - 30.0 * 2.0) / 36.0);

    let scalar = &result.variables[1];
    assert_eq!(scalar.name, FieldName::DummyEastComponent);
    assert_eq!(scalar.sample_count, 3);
    assert_eq!(scalar.max_absolute_difference, 4.0);
    assert_eq!(scalar.mean_absolute_difference, 8.0 / 3.0);
    assert_eq!(scalar.signed_bias, 0.0);

    let replay = archive(&sandbox.0, "replay", &left_study, |_, _| 16.0);
    for metrics in compare(&left, &replay).unwrap().variables {
        assert_eq!(metrics.max_absolute_difference, 0.0);
        assert_eq!(metrics.mean_absolute_difference, 0.0);
        assert_eq!(metrics.signed_bias, 0.0);
    }
}

#[test]
fn rejects_incompatible_coordinates_fields_and_times() {
    let sandbox = Sandbox::new();
    let original = study();
    let left = archive(&sandbox.0, "left", &original, |_, _| 0.0);

    let mut shifted = original.clone();
    shifted.domain.grid.origin_easting_m = Finite::new(700_001.25).unwrap();
    let mut scalar = original.clone();
    scalar.outputs.fields[0].dimensions = FieldDimensions::Scalar {};
    let mut later = original.clone();
    later.conditions.start_time_utc = Timestamp::new("2026-01-02T00:00:00.000Z").unwrap();
    let mut frequent = original.clone();
    frequent.outputs.every_steps = Count::new(1).unwrap();
    let mut longer = original;
    longer.conditions.duration_s = Count::new(8).unwrap();
    longer.outputs.every_steps = Count::new(4).unwrap();

    for (id, variant, diagnostic) in [
        ("shifted", shifted, "coordinates"),
        ("scalar", scalar, "dimensions"),
        ("later", later, "time axes"),
        ("frequent", frequent, "time axes"),
        ("longer", longer, "time axes"),
    ] {
        let right = archive(&sandbox.0, id, &variant, |_, _| 0.0);
        let error = compare(&left, &right).unwrap_err().to_string();
        assert!(error.contains(diagnostic), "{id}: {error}");
    }
}

#[test]
fn rejects_disjoint_quantities() {
    let sandbox = Sandbox::new();
    let mut left_study = study();
    let mut right_study = study();
    left_study.outputs.fields.truncate(1);
    right_study.outputs.fields.remove(0);
    let left = archive(&sandbox.0, "left", &left_study, |_, _| 0.0);
    let right = archive(&sandbox.0, "right", &right_study, |_, _| 0.0);
    let error = compare(&left, &right).unwrap_err().to_string();
    assert!(error.contains("no common field"), "{error}");
}

#[test]
fn keeps_large_metrics_finite_and_rejects_unrepresentable_differences() {
    let sandbox = Sandbox::new();
    let study = study();
    let left = archive(&sandbox.0, "left", &study, |_, _| 0.0);
    let right = archive(&sandbox.0, "right", &study, |_, _| f64::MAX);
    for variable in compare(&left, &right).unwrap().variables {
        assert_eq!(variable.max_absolute_difference, f64::MAX);
        assert_eq!(variable.mean_absolute_difference, f64::MAX);
        assert_eq!(variable.signed_bias, f64::MAX);
    }

    let negative = archive(&sandbox.0, "negative", &study, |_, _| -f64::MAX);
    let error = compare(&negative, &right).unwrap_err().to_string();
    assert!(error.contains("exceeds float64 range"), "{error}");
}

#[test]
fn preserves_bias_when_large_differences_cancel() {
    let sandbox = Sandbox::new();
    let mut study = study();
    study.outputs.fields.truncate(1);
    study.outputs.fields[0].dimensions = FieldDimensions::Scalar {};
    let left = archive(&sandbox.0, "left", &study, |_, _| 0.0);
    let large = 2.0_f64.powi(60);
    let right = archive(&sandbox.0, "right", &study, |time, _| match time {
        0 => large,
        2 => 1.0,
        _ => -large,
    });

    let comparison = compare(&left, &right).unwrap();
    assert_eq!(comparison.variables[0].signed_bias, 1.0 / 3.0);
}

#[test]
fn checks_chunk_hashes_even_when_comparing_an_archive_to_itself() {
    let sandbox = Sandbox::new();
    let run = archive(&sandbox.0, "run", &study(), |_, _| 0.0);
    let chunk = run.path().join("fields/dummy_signal/c/2/0/0");
    let mut bytes = fs::read(&chunk).unwrap();
    bytes[0] ^= 1;
    fs::write(chunk, bytes).unwrap();

    let error = compare(&run, &run).unwrap_err().to_string();
    assert!(error.contains("differs from its manifest entry"), "{error}");
}

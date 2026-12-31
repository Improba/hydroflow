use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use hydroflow_app::{
    Application, Error,
    summary::{MAX_SUMMARY_RUNS, StudySummary, SummaryInput},
};
use hydroflow_model::{
    manifest::{FloatPrecision, RelativePath, RunId, RunManifest, RunState},
    study::{FieldDimensions, FieldName, Model, Study},
};
use hydroflow_store::{ArchiveWriter, FieldFrame, RunArchive};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const HYDRAULIC: &[u8] = include_bytes!("../../hydroflow-model/examples/hydraulic.json");
const DUMMY: &[u8] = include_bytes!("../../hydroflow-model/examples/dummy.json");
const MANIFEST: &[u8] = include_bytes!("../../hydroflow-model/examples/manifest.json");
const TERRAIN_INPUT: &[u8] = b"independent terrain fixture\n";
static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        loop {
            let id = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("hydroflow-summary-{}-{id}", std::process::id()));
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

fn input(ids: &[&str]) -> SummaryInput {
    SummaryInput {
        run_ids: ids.iter().map(|id| RunId::new(id).unwrap()).collect(),
    }
}

fn summary(path: &Path, ids: &[&str]) -> StudySummary {
    Application::new(path, Path::new("unused-runner"))
        .unwrap()
        .study_summary(&input(ids))
        .unwrap()
}

fn record(root: &Path, id: &str, study: &Study, state: RunState, times: &[u32]) {
    let id = RunId::new(id).unwrap();
    let mut writer = ArchiveWriter::new(root, id.clone(), study, FloatPrecision::F64).unwrap();
    writer
        .add_input(
            &RelativePath::new("inputs/terrain.bin").unwrap(),
            TERRAIN_INPUT,
        )
        .unwrap();
    for &elapsed_s in times {
        let data = study
            .outputs
            .fields
            .iter()
            .map(|field| match field.name {
                FieldName::Depth => vec![1.0, 0.8, 0.7, 0.95, 0.9, 0.6],
                FieldName::VelocityEast => vec![-0.5, 0.0, 0.0, 0.0, 0.15, 0.75],
                FieldName::VelocityNorth => vec![0.0; 6],
                FieldName::DummySignal => vec![f64::from(elapsed_s) * 2.0],
                _ => panic!("unexpected fixture field"),
            })
            .collect::<Vec<_>>();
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
    manifest.state = state;
    manifest.model = study.model;
    manifest.run_id = id;
    manifest.terrain_metadata = study.domain.terrain_metadata.clone();
    if state != RunState::Completed {
        manifest.exit_code = None;
    }
    if study.model == Model::Swe2d && state == RunState::Completed {
        manifest.diagnostics = Some(serde_json::from_value(json!({
            "elapsed_s": 4.0, "step_count": 4, "initial_volume_m3": 74.25, "final_volume_m3": 74.25,
            "inflow_m3": 0.0, "outflow_m3": 0.0, "backflow_m3": 0.0, "residual_m3": 0.0,
            "volume_scale_m3": 74.25, "relative_residual": 0.0, "max_abs_residual_m3": 0.0,
            "max_residual_step": 0, "max_residual_scale_m3": 74.25, "min_depth_m": 0.6,
            "min_dt_s": 1.0, "median_dt_s": 1.0, "affected_volume_fraction": 0.0,
            "max_affected_volume_fraction": 0.0,
        })).unwrap());
    }
    writer.finish(manifest).unwrap();
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn check_source(run: &Path, id: &str, source: &Value, path: &str) {
    assert_eq!(source["run_id"], id);
    assert_eq!(source["path"], path);
    assert_eq!(source["sha256"], sha(&fs::read(run.join(path)).unwrap()));
}

#[test]
fn reports_independent_archive_values_and_file_digests() {
    let root = Sandbox::new();
    let mut study: Study = serde_json::from_slice(HYDRAULIC).unwrap();
    let input_provenance = |digest: String| {
        json!({
            "source": "Synthetic terrain fixture", "licence": "Fixture", "source_date": "2026-01-01",
            "input_sha256": digest, "raster_sha256": "1".repeat(64),
            "horizontal_reference": "epsg_geo_key", "transformations": [],
        })
    };
    study.domain.terrain_metadata = Some(
        serde_json::from_value(json!({
            "bed": {"kind": "assumption", "description": "Synthetic bed"},
            "provenance": [input_provenance(sha(TERRAIN_INPUT)), input_provenance("2".repeat(64))],
        }))
        .unwrap(),
    );
    record(
        &root.0,
        "hydraulic",
        &study,
        RunState::Completed,
        &[0, 2, 4],
    );
    let summary = summary(&root.0, &["hydraulic"]);
    let bytes = summary.to_bytes().unwrap();
    let output: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(output["schema_version"], 1);
    assert!(bytes.ends_with(b"\n"));
    assert_eq!(summary.sha256().unwrap().as_str(), sha(&bytes));
    let entry = &output["runs"][0];
    let run = root.0.join("hydraulic");
    assert_eq!(entry["quality"], "complete");
    assert_eq!(
        entry["warnings"],
        json!(["Dummy model output for workflow demonstration"])
    );
    assert_eq!(entry["assumptions"]["duration_s"], 4);
    assert_eq!(entry["assumptions"]["grid"]["cell_width_m"], 5.0);
    assert_eq!(entry["assumptions"]["boundary_kinds"], json!(["wall"]));
    assert_eq!(
        entry["assumptions"]["numerics"]["manning"]["default_n"],
        0.03
    );
    assert_eq!(entry["provenance"]["archived_input_count"], 1);
    assert_eq!(entry["provenance"]["listed_terrain_input_count"], 2);
    assert_eq!(entry["provenance"]["unarchived_terrain_input_count"], 1);
    check_source(
        &run,
        "hydraulic",
        &entry["provenance"]["manifest"],
        "manifest.json",
    );
    check_source(
        &run,
        "hydraulic",
        &entry["provenance"]["resolved_study"],
        "study.resolved.json",
    );
    assert_eq!(entry["fields"]["frame_count"], 3);
    assert_eq!(entry["fields"]["last_elapsed_s"], 4);
    assert_eq!(
        entry["fields"]["source"]["json_pointer"],
        "/attributes/time"
    );
    check_source(
        &run,
        "hydraulic",
        &entry["fields"]["source"],
        "fields/zarr.json",
    );
    let ranges = &entry["fields"]["last_frame_ranges"];
    assert_eq!(ranges[0]["field"], "depth");
    assert_eq!(ranges[0]["unit"], "m");
    assert_eq!(ranges[0]["minimum"], 0.6);
    assert_eq!(ranges[0]["maximum"], 1.0);
    check_source(
        &run,
        "hydraulic",
        &ranges[0]["source"],
        "fields/depth/c/2/0/0",
    );
    assert_eq!(ranges[1]["minimum"], -0.5);
    assert_eq!(ranges[1]["maximum"], 0.75);
    check_source(
        &run,
        "hydraulic",
        &ranges[1]["source"],
        "fields/velocity_east/c/2/0/0",
    );
    let stored: Value =
        serde_json::from_slice(&fs::read(run.join("manifest.json")).unwrap()).unwrap();
    let diagnostics = &entry["diagnostics"];
    assert_eq!(diagnostics["values"], stored["diagnostics"]);
    assert_eq!(diagnostics["source"]["json_pointer"], "/diagnostics");
    check_source(&run, "hydraulic", &diagnostics["source"], "manifest.json");
}

#[test]
fn copied_runs_and_reordered_ids_produce_identical_bytes() {
    let original = Sandbox::new();
    let copy = Sandbox::new();
    let mut study: Study = serde_json::from_slice(DUMMY).unwrap();
    study.outputs.fields.truncate(1);
    study.outputs.fields[0].dimensions = FieldDimensions::Scalar {};
    record(
        &original.0,
        "z-completed",
        &study,
        RunState::Completed,
        &[0, 2, 4],
    );
    record(
        &original.0,
        "a-interrupted",
        &study,
        RunState::Interrupted,
        &[],
    );
    for id in ["z-completed", "a-interrupted"] {
        copy_directory(&original.0.join(id), &copy.0.join(id));
    }
    let first = summary(&original.0, &["z-completed", "a-interrupted"]);
    let second = summary(&copy.0, &["a-interrupted", "z-completed"]);
    assert_eq!(first.to_bytes().unwrap(), second.to_bytes().unwrap());
    assert_eq!(first.sha256().unwrap(), second.sha256().unwrap());
    let missing = &first.runs[0];
    assert_eq!(missing.run_id.as_str(), "a-interrupted");
    assert_eq!(missing.quality.as_str(), "partial");
    assert_eq!(missing.fields.frame_count, 0);
    assert_eq!(missing.fields.last_elapsed_s, None);
    assert!(missing.fields.last_frame_ranges.is_empty());
    assert!(missing.diagnostics.is_none());
    assert!(
        missing
            .unknowns
            .iter()
            .any(|label| label.contains("no saved field values"))
    );
    let scalar = &first.runs[1].fields.last_frame_ranges[0];
    assert_eq!(scalar.source.path.as_str(), "fields/dummy_signal/c/2");
    assert_eq!(scalar.minimum.get(), 8.0);
    assert_eq!(scalar.maximum.get(), 8.0);
    assert_eq!(first.runs[1].fields.unrequested_fields.len(), 2);
}

#[test]
fn neither_unverified_artefacts_nor_unpublished_runs_produce_a_summary() {
    let root = Sandbox::new();
    let study: Study = serde_json::from_slice(HYDRAULIC).unwrap();
    record(&root.0, "good", &study, RunState::Completed, &[0, 2, 4]);
    record(&root.0, "selected", &study, RunState::Completed, &[0, 2, 4]);
    let app = Application::new(&root.0, Path::new("unused-runner")).unwrap();
    let selection = input(&["good", "selected"]);
    assert!(app.study_summary(&selection).is_ok());
    for file in [
        "study.resolved.json",
        "inputs/terrain.bin",
        "fields/depth/c/0/0/0",
        "fields/zarr.json",
    ] {
        let path = root.0.join("selected").join(file);
        let valid = fs::read(&path).unwrap();
        let mut tampered = valid.clone();
        tampered[0] ^= 0x01;
        fs::write(&path, tampered).unwrap();
        assert!(
            matches!(app.study_summary(&selection), Err(Error::Storage(_))),
            "{file}"
        );
        fs::write(path, valid).unwrap();
    }
    assert!(matches!(
        app.study_summary(&input(&["unknown"])),
        Err(Error::NotFound(_))
    ));
    fs::create_dir(root.0.join(".active/running")).unwrap();
    assert!(matches!(
        app.study_summary(&input(&["running"])),
        Err(Error::Conflict(_))
    ));
    assert!(matches!(
        app.study_summary(&input(&["good", "good"])),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(
        app.study_summary(&input(&[])),
        Err(Error::Invalid(_))
    ));
    let too_many = SummaryInput {
        run_ids: vec![RunId::new("good").unwrap(); MAX_SUMMARY_RUNS + 1],
    };
    assert!(matches!(
        app.study_summary(&too_many),
        Err(Error::Invalid(_))
    ));
    let schema = schemars::schema_for!(SummaryInput).to_value();
    assert_eq!(schema["properties"]["run_ids"]["uniqueItems"], true);
    assert_eq!(schema["properties"]["run_ids"]["minItems"], 1);
    assert_eq!(
        schema["properties"]["run_ids"]["maxItems"],
        MAX_SUMMARY_RUNS
    );
}

#[test]
fn bounds_the_manifest_and_field_metadata_reads() {
    let root = Sandbox::new();
    let study: Study = serde_json::from_slice(HYDRAULIC).unwrap();
    record(&root.0, "selected", &study, RunState::Completed, &[0, 2, 4]);
    let run = root.0.join("selected");
    let error =
        RunArchive::open_checked(&run, 64, 4096, |_| panic!("manifest was parsed")).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("manifest.json exceeds the 64-byte read limit")
    );
    let error = RunArchive::open_checked(&run, 32_768, 64, |_| Ok(())).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("zarr.json exceeds the 64-byte read limit")
    );
    let (checked, digest) = RunArchive::open_checked(&run, 32_768, 4096, |_| Ok(())).unwrap();
    assert_eq!(
        digest.as_str(),
        sha(&fs::read(run.join("manifest.json")).unwrap())
    );
    assert_eq!(checked.fields().unwrap().frame_count(), 3);
}

#[test]
fn rejects_an_oversized_chunk_declaration_before_inventory_verification() {
    let root = Sandbox::new();
    let study: Study = serde_json::from_slice(HYDRAULIC).unwrap();
    record(&root.0, "selected", &study, RunState::Completed, &[0, 2, 4]);
    let run = root.0.join("selected");
    // This is an early frame. The preflight covers every chunk, including ones the summary never decodes.
    let path = "fields/depth/c/0/0/0";
    let len = fs::metadata(run.join(path)).unwrap().len();
    let manifest_path = run.join("manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
    let item = manifest["artefacts"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|item| item["path"] == path)
        .unwrap();
    let huge = 1u64 << 40;
    item["size_bytes"] = json!(huge);
    let total = manifest["resources"]["field_bytes"].as_u64().unwrap();
    manifest["resources"]["field_bytes"] = json!(total - len + huge);
    fs::write(manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let app = Application::new(&root.0, Path::new("unused-runner")).unwrap();
    let error = app.study_summary(&input(&["selected"])).unwrap_err();
    assert!(error.to_string().contains(&format!(
        "{path} exceeds the 36000000-byte study summary limit"
    )));
    assert_eq!(fs::metadata(run.join(path)).unwrap().len(), len);
}

#[cfg(unix)]
#[test]
fn refuses_a_symlink_in_place_of_the_manifest() {
    let root = Sandbox::new();
    let study: Study = serde_json::from_slice(HYDRAULIC).unwrap();
    record(&root.0, "selected", &study, RunState::Completed, &[0, 2, 4]);
    let manifest = root.0.join("selected/manifest.json");
    let outside = root.0.join("outside.json");
    fs::rename(&manifest, &outside).unwrap();
    std::os::unix::fs::symlink(outside, manifest).unwrap();
    let app = Application::new(&root.0, Path::new("unused-runner")).unwrap();
    let error = app.study_summary(&input(&["selected"])).unwrap_err();
    assert!(error.to_string().contains("expected a regular file"));
}

fn copy_directory(source: &Path, target: &Path) {
    fs::create_dir(target).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let destination = target.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_directory(&entry.path(), &destination);
        } else {
            fs::copy(entry.path(), destination).unwrap();
        }
    }
}

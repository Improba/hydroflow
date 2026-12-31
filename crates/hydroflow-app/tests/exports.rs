use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use hydroflow_app::{
    Application, Error, RunArchive,
    export::{ExportArtifact, ExportInput, ExportKind, ResultQuality},
};
use hydroflow_model::{
    contract::{Finite, Index},
    manifest::{ExitCode, FloatPrecision, RelativePath, RunId, RunManifest, RunState},
    study::{FieldName, Model, Study},
};
use hydroflow_store::{ArchiveWriter, FieldFrame, SeriesSample};
use serde_json::{Value, json};
use zip::{CompressionMethod, ZipArchive};

const HYDRAULIC: &[u8] = include_bytes!("../../hydroflow-model/examples/hydraulic.json");
const MANIFEST: &[u8] = include_bytes!("../../hydroflow-model/examples/manifest.json");
static NEXT: AtomicU64 = AtomicU64::new(0);

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        loop {
            let seq = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir()
                .join(format!("hydroflow-exports-{}-{seq}", std::process::id()));
            match fs::create_dir(&dir) {
                Ok(()) => return Self(dir),
                Err(why) if why.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(why) => panic!("create export test root: {why}"),
            }
        }
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn app(&self) -> Application {
        Application::new(self.path(), Path::new("unused-runner")).unwrap()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(self.path()).unwrap();
    }
}

fn study() -> Study {
    let mut study: Value = serde_json::from_slice(HYDRAULIC).unwrap();
    let top = 6600000.75;
    let south = top - 6.0;
    let middle_column_edge = 700005.25;
    study["domain"]["probes"] = json!([{
        "id": "=SUM(1,2) \"probe\"",
        "point": { "easting_m": 700015.25, "northing_m": south }
    }]);
    let start = json!({"easting_m": middle_column_edge, "northing_m": top});
    let end = json!({"easting_m": middle_column_edge, "northing_m": south});
    let northwest = json!({"easting_m": 700000.25, "northing_m": top});
    let southeast = json!({"easting_m": 700010.25, "northing_m": south});
    study["domain"]["sections"] = json!([
        {"id": "southward", "start": start, "end": end},
        {"id": "northward", "start": end, "end": start},
        {"id": "diagonal", "start": northwest, "end": southeast},
        {"id": "reverse diagonal", "start": southeast, "end": northwest},
    ]);
    serde_json::from_value(study).unwrap()
}

fn run(app: &Application, study: &Study, state: RunState, frames: &[u32]) -> RunArchive {
    let mut manifest: RunManifest = serde_json::from_slice(MANIFEST).unwrap();
    manifest.run_id = RunId::new("hydraulic-test").unwrap();
    manifest.model = Model::Swe2d;
    manifest.state = state;
    manifest.warnings.clear();
    manifest.exit_code = match state {
        RunState::Completed => Some(ExitCode(0)),
        RunState::Failed if !frames.is_empty() => Some(ExitCode(1)),
        _ => None,
    };
    if frames.is_empty() {
        manifest.timestamps.started_at = None;
        manifest.resources.cpu_threads = Index::new(0).unwrap();
    }
    let mut writer = ArchiveWriter::new(
        app.root(),
        manifest.run_id.clone(),
        study,
        FloatPrecision::F64,
    )
    .unwrap();
    let path = RelativePath::new("inputs/terrain/source.asc").unwrap();
    writer
        .add_input(&path, &b"test terrain reference"[..])
        .unwrap();
    let values: &[(FieldName, &[f64])] = &[
        (FieldName::Depth, &[1., 2., 3., 4., 5., 6.]),
        (FieldName::VelocityEast, &[2.; 6]),
        (FieldName::VelocityNorth, &[0.; 6]),
    ];
    let selected: Vec<_> = values
        .iter()
        .copied()
        .filter(|(name, _)| study.outputs.fields.iter().any(|field| field.name == *name))
        .collect();
    for &elapsed_s in frames {
        writer
            .append_frame(FieldFrame {
                elapsed_s,
                values: &selected,
            })
            .unwrap();
        writer
            .append_event(&json!({"elapsed_s": elapsed_s}))
            .unwrap();
        writer
            .append_series(&SeriesSample {
                elapsed_s,
                name: "initial_volume_m3".to_owned(),
                value: Finite::new(315.).unwrap(),
            })
            .unwrap();
    }
    writer.finish(manifest).unwrap()
}

fn input(archive: &RunArchive, kind: ExportKind) -> ExportInput {
    ExportInput {
        run_id: archive.manifest().run_id.clone(),
        kind,
    }
}

fn fetch(app: &Application, reference: &ExportArtifact) -> fs::File {
    let (observed, file) = app
        .open_export(&reference.run_id, &reference.sha256)
        .unwrap();
    assert_eq!(&observed, reference);
    file
}

fn table(app: &Application, reference: &ExportArtifact) -> String {
    let mut text = String::new();
    fetch(app, reference).read_to_string(&mut text).unwrap();
    text
}

#[test]
fn series_preserves_coordinates_units_time_and_signed_flux() {
    let sandbox = Sandbox::new();
    let app = sandbox.app();
    let archive = run(&app, &study(), RunState::Interrupted, &[0, 2]);
    let export = app.export(&input(&archive, ExportKind::Series)).unwrap();
    assert_eq!(export.quality, ResultQuality::Partial);
    let csv = table(&app, &export);
    let metadata = "hydraulic-test,interrupted,partial,swe_2d,2026-01-01T00:00:00.000Z,EPSG:2154,EPSG:5720,cell_corner,north_to_south,2,3";
    assert!(csv.contains(&format!("{metadata},,run,")));
    assert!(csv.contains(&format!(
        "{metadata},2,diagnostic,,initial_volume_m3,m3,315,stored"
    )));
    assert!(csv.contains(
        ",probe,\"'=SUM(1,2) \"\"probe\"\"\",depth,m,6,containing_cell,700015.25,6599994.75,,"
    ));
    assert!(csv.contains(",section,\"southward\",discharge,m3/s,42,left_normal_cell_integral,"));
    assert!(csv.contains(",section,\"northward\",discharge,m3/s,-42,left_normal_cell_integral,"));
    // Two equal spans spanning rows 0 and 1, columns 0 and 1. East velocity
    // is 2 m/s, and the projection of each span on the north axis is 3 m.
    for (id, expected) in [("diagonal", 36.0), ("reverse diagonal", -36.0)] {
        let diagonal = csv
            .lines()
            .find(|line| line.contains(&format!(",section,\"{id}\",")))
            .unwrap();
        let value: f64 = diagonal.split(',').nth(16).unwrap().parse().unwrap();
        assert!((value - expected).abs() < 1e-12);
    }
    assert!(!csv.contains(&format!("{metadata},4,")));
}

#[test]
fn exports_keep_full_archive_and_unmodified_zarr_bytes() {
    let sandbox = Sandbox::new();
    let app = sandbox.app();
    let archive = run(&app, &study(), RunState::Completed, &[0, 2, 4]);
    let fields = input(&archive, ExportKind::Fields);
    let first = app.export(&fields).unwrap();
    assert_eq!(app.export(&fields).unwrap(), first);
    assert_eq!(first.quality, ResultQuality::Complete);

    let mut zip = ZipArchive::new(fetch(&app, &first)).unwrap();
    let meta: Value = serde_json::from_reader(zip.by_name("export.json").unwrap()).unwrap();
    assert_eq!(meta["quality"], "complete");
    for entry in meta["field_artefacts"].as_array().unwrap() {
        let path = entry["path"].as_str().unwrap();
        let mut item = zip.by_name(path).unwrap();
        assert_eq!(item.compression(), CompressionMethod::Stored);
        let mut copied = Vec::new();
        item.read_to_end(&mut copied).unwrap();
        assert_eq!(copied, fs::read(archive.path().join(path)).unwrap());
    }

    let study = app.export(&input(&archive, ExportKind::Study)).unwrap();
    let mut zip = ZipArchive::new(fetch(&app, &study)).unwrap();
    let copy = sandbox.path().join("unpacked");
    zip.extract(&copy).unwrap();
    let replay = RunArchive::open(&copy.join("run")).unwrap();
    assert_eq!(replay.manifest(), archive.manifest());
    assert_eq!(replay.study(), archive.study());
    let path = RelativePath::new("inputs/terrain/source.asc").unwrap();
    assert_eq!(replay.read_input(&path).unwrap(), b"test terrain reference");

    let destination = sandbox.path().join("issued.zip");
    app.copy_export(&study, &destination).unwrap();
    let mut original = Vec::new();
    fetch(&app, &study).read_to_end(&mut original).unwrap();
    assert_eq!(fs::read(&destination).unwrap(), original);
    assert!(matches!(
        app.copy_export(&study, &destination),
        Err(Error::Conflict(_))
    ));
    assert_eq!(fs::read(&destination).unwrap(), original);
}

#[test]
fn missing_fields_and_failed_empty_results_are_explicit() {
    let sandbox = Sandbox::new();
    let app = sandbox.app();
    let mut subset = study();
    subset
        .outputs
        .fields
        .retain(|field| field.name != FieldName::VelocityNorth);
    let archive = run(&app, &subset, RunState::Failed, &[0]);
    let csv = app.export(&input(&archive, ExportKind::Series)).unwrap();
    assert_eq!(csv.quality, ResultQuality::Failed);
    assert!(table(&app, &csv).contains(",section,\"southward\",discharge,m3/s,,missing_fields,"));

    let empty = Sandbox::new();
    let app = empty.app();
    let archive = run(&app, &study(), RunState::Failed, &[]);
    let csv = app.export(&input(&archive, ExportKind::Series)).unwrap();
    let text = table(&app, &csv);
    assert!(text.contains("hydraulic-test,failed,failed,swe_2d,"));
    assert_eq!(text.lines().count(), 2);
    assert!(matches!(
        app.export(&input(&archive, ExportKind::Fields)),
        Err(Error::Conflict(reason)) if reason.contains("failed")
    ));
}

#[test]
fn source_and_download_tampering_fail_before_presentation() {
    let sandbox = Sandbox::new();
    let app = sandbox.app();
    let archive = run(&app, &study(), RunState::Interrupted, &[0]);
    let request = input(&archive, ExportKind::Fields);
    let export = app.export(&request).unwrap();

    let chunk = archive.path().join("fields/depth/c/0/0/0");
    let mut original = fs::read(&chunk).unwrap();
    original[0] ^= 0x80;
    fs::write(&chunk, original).unwrap();
    for kind in [ExportKind::Series, ExportKind::Fields, ExportKind::Study] {
        assert!(app.export(&input(&archive, kind)).is_err());
    }
    fs::remove_file(chunk).unwrap();
    assert!(app.export(&request).is_err());
    let mut previous = Vec::new();
    fetch(&app, &export).read_to_end(&mut previous).unwrap();
    let payload = sandbox
        .path()
        .join(".exports")
        .join(export.run_id.as_str())
        .join(export.sha256.as_str())
        .join("payload");
    previous[0] ^= 0x80;
    fs::write(&payload, previous).unwrap();
    assert!(app.open_export(&export.run_id, &export.sha256).is_err());
}

#[test]
fn failed_hydraulic_step_limit_is_labelled_unconverged() {
    let sandbox = Sandbox::new();
    let app = sandbox.app();
    let archive = run(&app, &study(), RunState::Failed, &[0]);
    let mut manifest = serde_json::to_value(archive.manifest()).unwrap();
    let message = "stop time not reached after 100000 steps";
    for (steps, warnings, quality) in [
        (
            hydroflow_model::hydraulic::MAX_STEPS,
            json!([]),
            "unconverged",
        ),
        // The budget of older archives.
        (100_000, json!([message]), "unconverged"),
        (100_000, json!([]), "failed"),
    ] {
        manifest["diagnostics"] = budget_diagnostics(steps);
        manifest["warnings"] = warnings;
        fs::write(
            archive.path().join("manifest.json"),
            serde_json::to_vec(&manifest).unwrap(),
        )
        .unwrap();
        let csv = app.export(&input(&archive, ExportKind::Series)).unwrap();
        assert_eq!(csv.quality.as_str(), quality);
        assert!(table(&app, &csv).contains(&format!("hydraulic-test,failed,{quality},swe_2d,")));
    }
}

fn budget_diagnostics(steps: u64) -> Value {
    json!({
        "elapsed_s": 1.0,
        "step_count": steps,
        "initial_volume_m3": 1.0,
        "final_volume_m3": 1.0,
        "inflow_m3": 0.0,
        "outflow_m3": 0.0,
        "backflow_m3": 0.0,
        "residual_m3": 0.0,
        "volume_scale_m3": 1.0,
        "relative_residual": 0.0,
        "max_abs_residual_m3": 0.0,
        "max_residual_step": 0,
        "max_residual_scale_m3": 1.0,
        "min_depth_m": 0.0,
        "min_dt_s": 0.00001,
        "median_dt_s": 0.00001,
        "affected_volume_fraction": 0.0,
        "max_affected_volume_fraction": 0.0
    })
}

#[test]
fn concurrent_exports_publish_one_digest_without_replacement() {
    let sandbox = Sandbox::new();
    let app = sandbox.app();
    let archive = run(&app, &study(), RunState::Completed, &[0, 2, 4]);
    let input = input(&archive, ExportKind::Series);
    let (a, b) = std::thread::scope(|scope| {
        let a = scope.spawn(|| app.export(&input));
        let b = app.export(&input).unwrap();
        (a.join().unwrap().unwrap(), b)
    });
    assert_eq!(a, b);
    let exports = app.root().join(".exports").join(input.run_id.as_str());
    assert_eq!(fs::read_dir(exports).unwrap().count(), 1);
}

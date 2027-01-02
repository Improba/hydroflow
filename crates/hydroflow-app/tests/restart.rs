#[cfg(target_os = "linux")]
use std::collections::BTreeSet;
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use hydroflow_app::{Application, LaunchPolicy, RunArchive, validate_study};
#[cfg(target_os = "linux")]
use hydroflow_model::study::FieldName;
use hydroflow_model::{
    contract::Label,
    manifest::{ArtefactKind, FloatPrecision, RunArtefact, RunId, RunState},
    study::Study,
};
use serde_json::{Value, json};

const CHECKPOINT: &str = "checkpoints/latest.bin";
const MANIFEST: &str = "manifest.json";
#[cfg(target_os = "linux")]
const MAXIMA: &str = "diagnostics/maxima.json";
#[cfg(target_os = "linux")]
const SERIES: &str = "series.csv";
const TIMEOUT: Duration = Duration::from_secs(60);
const DURATION_S: u32 = 32;
const PERIOD_S: u32 = 2;
const COLUMNS: u32 = 60;
const ROWS: u32 = 40;

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let index = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("hydroflow-restart-{}-{index}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create test directory {}: {error}", path.display()),
            }
        }
    }

    fn app(&self) -> Application {
        Application::new(&self.0, Path::new(env!("CARGO_BIN_EXE_hydroflow-runner"))).unwrap()
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct TestRun<'a> {
    app: &'a Application,
    id: RunId,
}

impl<'a> TestRun<'a> {
    fn launch(app: &'a Application, study: &Study) -> Self {
        let id = app.launch(study, LaunchPolicy::Fresh).unwrap();
        Self { app, id }
    }

    fn resume(&self) -> Self {
        let id = self.app.resume(&self.id).unwrap();
        assert_ne!(id, self.id);
        Self { app: self.app, id }
    }

    fn wait(&self, expected: RunState) -> RunArchive {
        let manifest = self.app.wait(&self.id, TIMEOUT).unwrap();
        assert_eq!(manifest.state, expected, "{manifest:?}");
        assert_eq!(manifest.engine.precision, FloatPrecision::F64);
        assert_eq!(manifest.resources.cpu_threads.get(), 1);
        assert!(manifest.timestamps.started_at.is_some());
        assert!(manifest.timestamps.finished_at.is_some());
        manifest.validate().unwrap();
        let archive = self.app.archive(&self.id).unwrap();
        assert_eq!(archive.manifest(), &manifest);
        archive
    }
}

impl Drop for TestRun<'_> {
    fn drop(&mut self) {
        if self
            .app
            .inspect(&self.id)
            .is_ok_and(|manifest| !manifest.state.is_terminal())
        {
            let _ = self.app.cancel(&self.id);
        }
        let _ = self.app.wait(&self.id, TIMEOUT);
    }
}

fn depth(row: u32, column: u32) -> f64 {
    // All values are binary fractions. Both axes have asymmetric initial data.
    1.0 + f64::from(row) / 128.0 + f64::from(column) / 256.0
}

fn wet_bed(runtime_ms: Option<u32>) -> Study {
    let mut study: Value =
        serde_json::from_slice(include_bytes!("../../hydroflow-model/examples/dummy.json"))
            .unwrap();
    let mut bed_m = Vec::new();
    let mut depth_m = Vec::new();
    let mut qx_m2_s = Vec::new();
    let mut qy_m2_s = Vec::new();
    for row in 0..ROWS {
        for column in 0..COLUMNS {
            let h = depth(row, column);
            bed_m.push(if column < COLUMNS / 3 { 0.125 } else { 0.0 });
            depth_m.push(h);
            qx_m2_s.push(h * 0.0625);
            qy_m2_s.push(h * if row == 0 { 0.125 } else { -0.0625 });
        }
    }
    study["name"] = json!("Wet bed with timed inflow");
    study["model"] = json!("swe_2d");
    let grid = &mut study["domain"]["grid"];
    grid["columns"] = json!(COLUMNS);
    grid["rows"] = json!(ROWS);
    grid["cell_width_m"] = json!(0.5);
    grid["cell_height_m"] = json!(0.75);
    study["domain"]["terrain"] = json!({"kind": "grid", "elevation_m": bed_m});
    study["conditions"]["duration_s"] = json!(DURATION_S);
    study["conditions"]["initial"] = json!({
        "depth_m": depth_m,
        "qx_m2_s": qx_m2_s,
        "qy_m2_s": qy_m2_s,
    });
    let west = json!({
        "kind": "hydraulic",
        "value": {"discharge": {"inflow_m2_s": {"series": {
            "interpolation": "linear",
            "samples": [
                {"time_s": 0.0, "value": 0.125},
                {"time_s": 3.25, "value": 0.0625},
                {"time_s": 17.625, "value": 0.1875},
            ],
        }}}},
    });
    study["conditions"]["boundaries"] = json!([
        {"edge": "north", "start_index": 0, "end_index_exclusive": COLUMNS, "condition": {"kind": "wall"}},
        {"edge": "east", "start_index": 0, "end_index_exclusive": ROWS, "condition": {"kind": "wall"}},
        {"edge": "south", "start_index": 0, "end_index_exclusive": COLUMNS, "condition": {"kind": "wall"}},
        {"edge": "west", "start_index": 0, "end_index_exclusive": ROWS, "condition": west},
    ]);
    study["numerics"] = json!({"gravity": 9.81, "cfl": 0.42, "dry_depth": 0.000001, "threads": 1});
    if let Some(ms) = runtime_ms {
        study["numerics"]["max_runtime_ms"] = json!(ms);
    }
    let fields = [
        ("depth", "m"),
        ("velocity_east", "m/s"),
        ("velocity_north", "m/s"),
    ]
    .map(|(name, unit)| {
        json!({
            "name": name,
            "unit": unit,
            "dimensions": {"kind": "horizontal_grid", "vertical": {"kind": "depth_average"}},
        })
    });
    study["outputs"] = json!({"every_steps": PERIOD_S, "fields": fields});
    validate_study(&serde_json::to_vec(&study).unwrap()).unwrap()
}

fn artefact<'a>(archive: &'a RunArchive, path: &str) -> &'a RunArtefact {
    archive
        .manifest()
        .artefacts
        .iter()
        .find(|entry| entry.path.as_str() == path)
        .unwrap_or_else(|| panic!("missing {path}"))
}

fn checkpoint_bytes(archive: &RunArchive) -> Vec<u8> {
    let entry = artefact(archive, CHECKPOINT);
    assert_eq!(entry.kind, ArtefactKind::Other);
    let bytes = archive.read_checkpoint().unwrap();
    assert!(!bytes.is_empty());
    assert_eq!(entry.size_bytes.get(), bytes.len() as u64);
    assert_eq!(
        fs::read_dir(archive.path().join("checkpoints"))
            .unwrap()
            .count(),
        1
    );
    bytes
}

#[cfg(target_os = "linux")]
fn signal_after_first_output(run: &TestRun<'_>) {
    use std::{thread, time::Instant};

    use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};

    let live = run.app.root().join(".active").join(run.id.as_str());
    let deadline = Instant::now() + TIMEOUT;
    loop {
        let state = run.app.inspect(&run.id).unwrap().state;
        assert!(
            !state.is_terminal(),
            "worker reached {state:?} before SIGTERM"
        );
        // Use the progress stream to establish that the real runner installed its
        // signal handlers and published a prefix. Polling only schedules the check.
        if run
            .app
            .events(&run.id)
            .unwrap()
            .iter()
            .any(|event| event.elapsed_s >= PERIOD_S)
            && let Ok(pid) = fs::read_to_string(live.join("pid"))
            && let Ok(raw) = pid.parse()
        {
            let pid = Pid::from_raw(raw).unwrap();
            let process = pidfd_open(pid, PidfdFlags::empty()).unwrap();
            let command = fs::read(format!("/proc/{raw}/cmdline")).unwrap();
            assert!(
                command
                    .split(|byte| *byte == 0)
                    .any(|arg| arg == run.id.as_str().as_bytes())
            );
            pidfd_send_signal(process, Signal::TERM).unwrap();
            return;
        }
        assert!(
            Instant::now() < deadline,
            "worker never reached its first output"
        );
        thread::sleep(Duration::from_millis(1));
    }
}

#[cfg(target_os = "linux")]
fn field_artefacts(archive: &RunArchive) -> impl Iterator<Item = &RunArtefact> {
    archive
        .manifest()
        .artefacts
        .iter()
        .filter(|entry| entry.kind == ArtefactKind::Field)
}

#[cfg(target_os = "linux")]
#[test]
fn sigterm_resume_matches_an_uninterrupted_run() {
    check_resume(&wet_bed(None));
}

#[cfg(target_os = "linux")]
fn check_resume(study: &Study) -> Vec<u8> {
    let dir = TestDirectory::new();
    let app = dir.app();
    let partial = TestRun::launch(&app, study);
    signal_after_first_output(&partial);
    let parent = partial.wait(RunState::Interrupted);
    let parent_checkpoint = checkpoint_bytes(&parent);
    let parent_manifest = fs::read(parent.path().join(MANIFEST)).unwrap();
    let parent_summary = parent.manifest().diagnostics.as_ref().unwrap();
    assert!(parent_summary.elapsed_s.get() >= f64::from(PERIOD_S));
    assert!(parent_summary.elapsed_s.get() < f64::from(DURATION_S));
    assert!(parent_summary.inflow_m3.get() > 0.0);

    let continuation = partial.resume();
    let resumed = continuation.wait(RunState::Completed);
    assert_eq!(resumed.manifest().resumed_from.as_ref(), Some(&partial.id));
    let baseline = TestRun::launch(&app, study).wait(RunState::Completed);
    assert!(baseline.manifest().resumed_from.is_none());
    assert_eq!(
        baseline.manifest().resolved_study_sha256,
        resumed.manifest().resolved_study_sha256
    );
    assert_eq!(baseline.manifest().warnings, resumed.manifest().warnings);
    assert!(resumed.read_checkpoint().is_err());
    assert!(!resumed.path().join(CHECKPOINT).exists());
    assert!(
        app.resume(&continuation.id).is_err(),
        "completed run was resumed"
    );

    let fields = resumed.fields().unwrap();
    let count = (DURATION_S / PERIOD_S + 1) as usize;
    assert_eq!(fields.frame_count(), count);
    assert_eq!(
        (0..count)
            .map(|i| fields.elapsed_s(i).unwrap())
            .collect::<Vec<_>>(),
        (0..=DURATION_S)
            .step_by(PERIOD_S as usize)
            .collect::<Vec<_>>(),
    );
    let initial_h = fields.read_frame(FieldName::Depth, 0).unwrap();
    assert_eq!(initial_h[0], depth(0, 0));
    assert_eq!(*initial_h.last().unwrap(), depth(ROWS - 1, COLUMNS - 1));
    assert_ne!(
        fields.read_frame(FieldName::Depth, count - 1).unwrap(),
        initial_h
    );
    let velocity = fields.read_frame(FieldName::VelocityNorth, 0).unwrap();
    assert_eq!(velocity[0], 0.125);
    assert_eq!(*velocity.last().unwrap(), -0.0625);
    let resumed_fields: Vec<_> = field_artefacts(&resumed).collect();
    assert_eq!(
        resumed_fields,
        field_artefacts(&baseline).collect::<Vec<_>>()
    );
    let parent_count = parent.fields().unwrap().frame_count();
    assert!((2..count).contains(&parent_count));
    for entry in field_artefacts(&parent).filter(|entry| entry.path.as_str().contains("/c/")) {
        assert_eq!(entry, artefact(&resumed, entry.path.as_str()));
    }

    let series = resumed.read_series().unwrap();
    let series_times: BTreeSet<_> = series.iter().map(|sample| sample.elapsed_s).collect();
    assert_eq!(
        series_times,
        (0..=DURATION_S).step_by(PERIOD_S as usize).collect()
    );
    let keys: BTreeSet<_> = series
        .iter()
        .map(|sample| (sample.elapsed_s, &sample.name))
        .collect();
    assert_eq!(
        keys.len(),
        series.len(),
        "a resumed sample was written twice"
    );
    let parent_series = parent.read_series().unwrap();
    assert!(!parent_series.is_empty());
    assert_eq!(parent_series, series[..parent_series.len()]);
    let series_hash = artefact(&resumed, SERIES);
    let maxima_hash = artefact(&resumed, MAXIMA);
    assert_eq!(series_hash, artefact(&baseline, SERIES));
    assert_eq!(maxima_hash, artefact(&baseline, MAXIMA));
    let diagnostics = resumed.manifest().diagnostics.as_ref().unwrap();
    assert_eq!(
        serde_json::to_vec(diagnostics).unwrap(),
        serde_json::to_vec(baseline.manifest().diagnostics.as_ref().unwrap()).unwrap(),
    );
    assert_eq!(diagnostics.elapsed_s.get(), f64::from(DURATION_S));
    assert!(diagnostics.step_count > parent_summary.step_count);
    assert!(diagnostics.inflow_m3.get() > parent_summary.inflow_m3.get());

    let reopened = app.archive(&partial.id).unwrap();
    assert_eq!(reopened.manifest(), parent.manifest());
    assert_eq!(
        fs::read(reopened.path().join(MANIFEST)).unwrap(),
        parent_manifest
    );
    assert_eq!(reopened.read_checkpoint().unwrap(), parent_checkpoint);

    println!(
        "SIGTERM interrupted at {:.17} s after {} updates with {parent_count} frames; checkpoint SHA-256 {}",
        parent_summary.elapsed_s.get(),
        parent_summary.step_count,
        artefact(&parent, CHECKPOINT).sha256.as_str(),
    );
    println!(
        "Matching outputs: {count} frames, {} field artefacts and {} diagnostic samples",
        resumed_fields.len(),
        series.len(),
    );
    println!(
        "Final depth SHA-256 {}; series SHA-256 {}; maxima SHA-256 {}",
        artefact(&resumed, &format!("fields/depth/c/{}/0/0", count - 1))
            .sha256
            .as_str(),
        series_hash.sha256.as_str(),
        maxima_hash.sha256.as_str(),
    );
    println!(
        "Identical diagnostics {}",
        serde_json::to_string(diagnostics).unwrap()
    );
    parent_checkpoint
}

#[test]
fn deadline_publishes_a_checkpoint_and_resume_gets_a_new_budget() {
    let dir = TestDirectory::new();
    let app = dir.app();
    let run = TestRun::launch(&app, &wet_bed(Some(1)));
    let parent = run.wait(RunState::Interrupted);
    let before = parent.manifest().diagnostics.as_ref().unwrap();
    assert!(before.elapsed_s.get() > 0.0);
    assert!(before.elapsed_s.get() < f64::from(DURATION_S));
    checkpoint_bytes(&parent);

    let resumed_run = run.resume();
    let child = resumed_run.wait(RunState::Interrupted);
    assert_eq!(child.manifest().resumed_from.as_ref(), Some(&run.id));
    let after = child.manifest().diagnostics.as_ref().unwrap();
    assert!(after.elapsed_s.get() > before.elapsed_s.get());
    assert!(after.elapsed_s.get() < f64::from(DURATION_S));
    assert!(after.step_count > before.step_count);
    checkpoint_bytes(&child);
    println!(
        "1 ms deadline interrupted at {:.17} s ({} updates); fresh budget advanced to {:.17} s ({} updates)",
        before.elapsed_s.get(),
        before.step_count,
        after.elapsed_s.get(),
        after.step_count,
    );
}

#[test]
fn resume_rejects_modified_checkpoints_and_mismatched_provenance() {
    let dir = TestDirectory::new();
    let app = dir.app();
    let study = wet_bed(Some(1));
    let run = TestRun::launch(&app, &study);
    let parent = run.wait(RunState::Interrupted);
    let original_checkpoint = checkpoint_bytes(&parent);
    let mut changed = original_checkpoint.clone();
    changed[0] ^= 1;
    let checkpoint = parent.path().join(CHECKPOINT);
    fs::write(&checkpoint, changed).unwrap();
    assert!(parent.read_checkpoint().is_err());
    assert!(app.resume(&run.id).is_err());
    fs::write(&checkpoint, &original_checkpoint).unwrap();

    let manifest = parent.path().join(MANIFEST);
    let original_manifest = fs::read(&manifest).unwrap();

    // A checkpoint from a different run still has a valid digest and identical
    // study and engine metadata. Its originating run ID must also match.
    let donor_run = TestRun::launch(&app, &study);
    let donor = donor_run.wait(RunState::Interrupted);
    let donor_bytes = checkpoint_bytes(&donor);
    let mut mismatched = parent.manifest().clone();
    *mismatched
        .artefacts
        .iter_mut()
        .find(|entry| entry.path.as_str() == CHECKPOINT)
        .unwrap() = artefact(&donor, CHECKPOINT).clone();
    fs::write(&checkpoint, &donor_bytes).unwrap();
    fs::write(&manifest, serde_json::to_vec(&mismatched).unwrap()).unwrap();
    assert_eq!(
        app.archive(&run.id).unwrap().read_checkpoint().unwrap(),
        donor_bytes,
    );
    assert!(app.resume(&run.id).is_err());
    fs::write(&checkpoint, original_checkpoint).unwrap();

    let mut mismatched = parent.manifest().clone();
    mismatched.engine.version = Label::new("other-build").unwrap();
    fs::write(&manifest, serde_json::to_vec(&mismatched).unwrap()).unwrap();
    assert_eq!(app.archive(&run.id).unwrap().manifest(), &mismatched);
    assert!(app.resume(&run.id).is_err());
    fs::write(&manifest, original_manifest).unwrap();
    assert_eq!(app.archive(&run.id).unwrap().manifest(), parent.manifest());
    assert_eq!(app.list().unwrap().runs.len(), 2);
}

#[test]
fn cancelling_a_hydraulic_run_leaves_no_resumable_checkpoint() {
    use hydroflow_app::{model::study::Model, model_label, operations::Operation};

    let dir = TestDirectory::new();
    let app = dir.app();
    let run = TestRun::launch(&app, &wet_bed(None));
    let input = json!({"run_id": run.id}).to_string();
    let requested = Operation::Cancel
        .invoke(&app, input.as_bytes(), LaunchPolicy::Fresh)
        .unwrap();
    assert_eq!(requested["label"], model_label(Model::Swe2d));
    assert_eq!(requested["cancellation_requested"], true);
    assert_eq!(
        app.wait(&run.id, TIMEOUT).unwrap().state,
        RunState::Cancelled
    );
    let archive = app.archive(&run.id).unwrap();
    assert!(!archive.path().join(CHECKPOINT).exists());
    assert!(archive.read_checkpoint().is_err());
    assert!(app.resume(&run.id).is_err());
}

#[path = "restart/boundaries.rs"]
mod boundaries;
#[path = "restart/hazard.rs"]
mod hazard;
#[path = "restart/preview.rs"]
mod preview;
#[path = "restart/scheme.rs"]
mod scheme;
#[path = "restart/visibility.rs"]
mod visibility;
#[path = "restart/workers.rs"]
mod workers;

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};

use hydroflow_app::{Application, LaunchPolicy, RunEvent, validate_study};
use hydroflow_model::{
    contract::Count,
    manifest::{ArtefactKind, ExitCode, RunId, RunManifest, RunState},
    study::{Edge, FieldName, Study},
};

const DUMMY: &[u8] = include_bytes!("../../hydroflow-model/examples/dummy.json");
const RESOLVED_STUDY: &str = "study.resolved.json";
const TIMEOUT: Duration = Duration::from_secs(10);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let index = NEXT.fetch_add(1, Ordering::Relaxed);
            let directory = std::env::temp_dir().join(format!(
                "hydroflow-d0-5-test-{}-{index}",
                std::process::id()
            ));
            match fs::create_dir(&directory) {
                Ok(()) => return Self(directory),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create test directory {}: {error}", directory.display()),
            }
        }
    }

    fn application(&self, name: &str) -> Application {
        Application::new(&self.0.join(name), worker()).unwrap()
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

    fn wait(&self) -> RunManifest {
        self.app.wait(&self.id, TIMEOUT).unwrap()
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
            if self.app.wait(&self.id, TIMEOUT).is_err() {
                let _ = self.app.interrupt(&self.id);
                let _ = self.app.wait(&self.id, TIMEOUT);
            }
        }
    }
}

fn worker() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_hydroflow-runner"))
}

fn completed_run(run: &TestRun<'_>) -> RunManifest {
    let manifest = run.wait();
    manifest.validate().unwrap();
    assert_eq!(manifest.state, RunState::Completed);
    assert_eq!(manifest.run_id, run.id);
    assert_eq!(manifest.exit_code, Some(ExitCode(0)));
    assert_eq!(run.app.inspect(&run.id).unwrap(), manifest);
    manifest
}

fn assert_comparison(app: &Application, left: &RunId, right: &RunId, difference: f64) {
    let comparison = app.compare(left, right).unwrap();
    assert_eq!(&comparison.left_run_id, left);
    assert_eq!(&comparison.right_run_id, right);
    assert_eq!(comparison.frame_count, 3);
    assert_eq!(comparison.variables.len(), 3);
    for name in [
        FieldName::DummySignal,
        FieldName::DummyEastComponent,
        FieldName::DummyNorthComponent,
    ] {
        let variable = comparison
            .variables
            .iter()
            .find(|variable| variable.name == name)
            .unwrap();
        assert_eq!(variable.unit, name.unit());
        assert_eq!(variable.sample_count, 36);
        assert_eq!(variable.max_absolute_difference, difference.abs());
        assert_eq!(variable.mean_absolute_difference, difference.abs());
        assert_eq!(variable.signed_bias, difference);
    }
}

#[test]
fn runs_reports_reuses_and_compares_synthetic_studies() {
    let directory = TestDirectory::new();
    let app = directory.application("runs");
    assert!(app.list().unwrap().runs.is_empty());

    let study = validate_study(DUMMY).unwrap();
    let first = TestRun::launch(&app, &study);
    let manifest = completed_run(&first);
    let archive = app.archive(&first.id).unwrap();
    assert_eq!(archive.manifest(), &manifest);
    assert_eq!(archive.study(), &study);
    assert_eq!(manifest.warnings.len(), 1);

    let events = app.events(&first.id).unwrap();
    let event_steps: Vec<_> = events
        .iter()
        .map(|event| (event.step, event.warning.is_some()))
        .collect();
    assert_eq!(
        event_steps,
        [(1, false), (2, false), (2, true), (3, false), (4, false)]
    );
    assert!(
        events
            .iter()
            .all(|event| event.total_steps == 4 && event.elapsed_s == event.step)
    );
    assert_eq!(
        events[2].warning.as_deref(),
        Some(manifest.warnings[0].as_str())
    );
    let stored_events: Vec<RunEvent> = archive.read_events().unwrap();
    assert_eq!(
        serde_json::to_value(stored_events).unwrap(),
        serde_json::to_value(events).unwrap(),
    );

    let series = archive.read_series().unwrap();
    assert_eq!(series.len(), 24);
    let signal_range: Vec<_> = series
        .iter()
        .filter(|sample| sample.elapsed_s == 4 && sample.name.starts_with("dummy_signal_"))
        .map(|sample| (sample.name.as_str(), sample.value.get()))
        .collect();
    assert_eq!(
        signal_range,
        [("dummy_signal_min", 35.0), ("dummy_signal_max", 46.0)]
    );

    let fields = archive.fields().unwrap();
    assert_eq!(fields.frame_count(), 3);
    for (index, time) in [0_u32, 2, 4].into_iter().enumerate() {
        assert_eq!(fields.elapsed_s(index), Some(time));
        let expected: Vec<_> = (0..12).map(|cell| f64::from(31 + time + cell)).collect();
        assert_eq!(
            fields.read_frame(FieldName::DummySignal, index).unwrap(),
            expected
        );
    }

    let reused = TestRun {
        app: &app,
        id: app.launch(&study, LaunchPolicy::Reuse).unwrap(),
    };
    assert_eq!(reused.id, first.id);
    assert_eq!(
        app.list().unwrap().runs.as_slice(),
        std::slice::from_ref(&manifest)
    );

    let second = TestRun::launch(&app, &study);
    let replay_manifest = completed_run(&second);
    assert_ne!(first.id, second.id);
    assert!(manifest.matches_replay(&replay_manifest));
    assert_comparison(&app, &first.id, &second.id, 0.0);

    let resolved = fs::read(archive.path().join(RESOLVED_STUDY)).unwrap();
    let changed = changed_elevation(&resolved);
    let variant = TestRun::launch(&app, &validate_study(&changed).unwrap());
    let variant_manifest = completed_run(&variant);
    assert_ne!(
        manifest.resolved_study_sha256,
        variant_manifest.resolved_study_sha256
    );
    assert_comparison(&app, &first.id, &variant.id, 1.0);
    assert_comparison(&app, &variant.id, &first.id, -1.0);
    assert_eq!(app.list().unwrap().runs.len(), 3);
}

fn changed_elevation(bytes: &[u8]) -> Vec<u8> {
    let token = b"\"elevation_m\": 120.0";
    let offset = bytes
        .windows(token.len())
        .position(|window| window == token)
        .expect("synthetic terrain elevation in the resolved study");
    let mut changed = bytes.to_vec();
    changed[offset + token.len() - 3] = b'4';
    assert_eq!(
        bytes
            .iter()
            .zip(&changed)
            .filter(|(left, right)| left != right)
            .count(),
        1
    );
    changed
}

#[test]
fn replays_from_only_the_resolved_study_copied_outside_the_source_store() {
    let original_directory = TestDirectory::new();
    let isolated_directory = TestDirectory::new();
    let copied_study = isolated_directory.0.join(RESOLVED_STUDY);
    let original_manifest = {
        let app = original_directory.application("source");
        let run = TestRun::launch(&app, &validate_study(DUMMY).unwrap());
        let manifest = completed_run(&run);
        let archive = app.archive(&run.id).unwrap();
        fs::copy(archive.path().join(RESOLVED_STUDY), &copied_study).unwrap();
        manifest
    };
    drop(original_directory);
    assert_eq!(fs::read_dir(&isolated_directory.0).unwrap().count(), 1);

    let app = isolated_directory.application("replay");
    let study = validate_study(&fs::read(copied_study).unwrap()).unwrap();
    let run = TestRun::launch(&app, &study);
    let replay = completed_run(&run);
    assert!(
        original_manifest
            .artefacts
            .iter()
            .any(|entry| entry.kind == ArtefactKind::Field)
    );
    assert!(original_manifest.matches_replay(&replay));

    let mut normalized = replay.clone();
    normalized.run_id = original_manifest.run_id.clone();
    normalized.timestamps = original_manifest.timestamps.clone();
    assert_eq!(normalized, original_manifest);
}

fn active_study() -> Study {
    let mut study = validate_study(DUMMY).unwrap();
    let columns = Count::new(200).unwrap();
    let rows = Count::new(100).unwrap();
    study.domain.grid.columns = columns;
    study.domain.grid.rows = rows;
    for boundary in &mut study.conditions.boundaries {
        boundary.end_index_exclusive = match boundary.edge {
            Edge::North | Edge::South => columns,
            Edge::East | Edge::West => rows,
        };
    }
    // Frequent frames keep the worker active long enough to stop it after progress starts.
    study.conditions.duration_s = Count::new(1200).unwrap();
    study.outputs.every_steps = Count::new(1).unwrap();
    study.validate().unwrap();
    study
}

fn wait_for_progress(run: &TestRun<'_>) {
    let deadline = Instant::now() + TIMEOUT;
    loop {
        let manifest = run.app.inspect(&run.id).unwrap();
        assert!(
            !manifest.state.is_terminal(),
            "run finished before being stopped: {manifest:?}"
        );
        if manifest.state == RunState::Running && !run.app.events(&run.id).unwrap().is_empty() {
            return;
        }
        assert!(Instant::now() < deadline, "worker never reported progress");
        thread::sleep(Duration::from_millis(1));
    }
}

enum StopRequest {
    Cancel,
    Interrupt,
    #[cfg(target_os = "linux")]
    Signal,
}

fn assert_stopped(request: StopRequest, state: RunState) {
    let directory = TestDirectory::new();
    let app = directory.application("runs");
    let study = active_study();
    let run = TestRun::launch(&app, &study);
    wait_for_progress(&run);
    assert_eq!(app.list().unwrap().runs[0].run_id, run.id);
    let reused = TestRun {
        app: &app,
        id: app.launch(&study, LaunchPolicy::Reuse).unwrap(),
    };
    assert_eq!(reused.id, run.id);

    #[cfg(target_os = "linux")]
    let (pid, child) = {
        let pid = fs::read_to_string(
            directory
                .0
                .join("runs/.active")
                .join(run.id.as_str())
                .join("pid"),
        )
        .unwrap();
        let pid: i32 = pid.trim().parse().unwrap();
        assert!(pid > 0);
        assert_ne!(pid as u32, std::process::id());
        let child = Path::new("/proc").join(pid.to_string());
        let command = fs::read(child.join("cmdline")).unwrap();
        assert!(
            command
                .split(|byte| *byte == 0)
                .any(|arg| arg == run.id.as_str().as_bytes())
        );
        (pid, child)
    };

    match request {
        StopRequest::Cancel => app.cancel(&run.id).unwrap(),
        StopRequest::Interrupt => app.interrupt(&run.id).unwrap(),
        #[cfg(target_os = "linux")]
        StopRequest::Signal => rustix::process::kill_process(
            rustix::process::Pid::from_raw(pid).unwrap(),
            rustix::process::Signal::TERM,
        )
        .unwrap(),
    }
    let terminal = run.wait();
    terminal.validate().unwrap();
    assert_eq!(terminal.state, state);
    assert!(terminal.timestamps.started_at.is_some());
    assert!(terminal.timestamps.finished_at.is_some());
    assert_eq!(
        app.list().unwrap().runs.as_slice(),
        std::slice::from_ref(&terminal)
    );
    assert_eq!(app.inspect(&run.id).unwrap(), terminal);
    let archive = app.archive(&run.id).unwrap();
    assert_eq!(archive.manifest(), &terminal);
    if state == RunState::Cancelled {
        let stored = archive.fields().unwrap();
        assert_eq!(stored.elapsed_s(0), Some(0));
        assert!(stored.frame_count() < 1201);
    }
    #[cfg(target_os = "linux")]
    {
        let deadline = Instant::now() + TIMEOUT;
        while child.exists() {
            assert!(
                Instant::now() < deadline,
                "worker process {pid} was not reaped"
            );
            thread::sleep(Duration::from_millis(1));
        }
    }
}

#[test]
fn cancelling_an_active_worker_publishes_a_partial_archive() {
    assert_stopped(StopRequest::Cancel, RunState::Cancelled);
}

#[test]
fn interrupting_an_active_worker_publishes_an_interrupted_archive() {
    assert_stopped(StopRequest::Interrupt, RunState::Interrupted);
}

#[cfg(target_os = "linux")]
#[test]
fn a_direct_stop_signal_publishes_an_interrupted_archive() {
    assert_stopped(StopRequest::Signal, RunState::Interrupted);
}

#[test]
fn spawn_failure_publishes_a_failed_archive() {
    let directory = TestDirectory::new();
    let app = Application::new(
        &directory.0.join("runs"),
        &directory.0.join("missing-worker"),
    )
    .unwrap();
    let run = TestRun::launch(&app, &validate_study(DUMMY).unwrap());
    let manifest = run.wait();
    manifest.validate().unwrap();
    assert_eq!(manifest.state, RunState::Failed);
    assert!(manifest.timestamps.started_at.is_none());
    assert!(manifest.timestamps.finished_at.is_some());
    assert_eq!(manifest.exit_code, None);
    assert_eq!(
        app.list().unwrap().runs.as_slice(),
        std::slice::from_ref(&manifest)
    );
    let archive = app.archive(&run.id).unwrap();
    assert_eq!(archive.manifest(), &manifest);
    assert!(archive.fields().is_none());
}

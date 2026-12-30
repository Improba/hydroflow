use super::*;
use std::path::PathBuf;

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture() -> (Scratch, Application, RunManifest, File) {
    let study: Study =
        serde_json::from_str(include_str!("../../../hydroflow-model/examples/dummy.json")).unwrap();
    let record = queued(
        resolved_study_sha256(&study).unwrap(),
        &study,
        runner_identity(study.threads()).unwrap(),
    )
    .unwrap();
    let path = std::env::temp_dir().join(format!("hydroflow-{}", record.run_id.as_str()));
    fs::create_dir(&path).unwrap();
    let scratch = Scratch(path);
    let app = Application::new(&scratch.0, Path::new("unused")).unwrap();
    let live = app.live(&record.run_id);
    fs::create_dir(&live).unwrap();
    let lock = File::create_new(live.join("lease")).unwrap();
    lock.lock_shared().unwrap();
    File::create_new(live.join("events.jsonl")).unwrap();
    write_json(&live.join("study.json"), &study).unwrap();
    write_json(&live.join("manifest.json"), &record).unwrap();
    (scratch, app, record, lock)
}

#[test]
fn cancellation_before_start_uses_no_threads() {
    let (_scratch, app, record, _lock) = fixture();
    app.cancel(&record.run_id).unwrap();
    crate::execute(app.root(), &record.run_id).unwrap();
    let archive = app.archive(&record.run_id).unwrap();
    assert_eq!(archive.manifest().state, RunState::Cancelled);
    assert!(archive.manifest().timestamps.started_at.is_none());
    assert_eq!(archive.manifest().resources.cpu_threads.get(), 0);
}

#[test]
fn only_recover_when_both_host_and_worker_have_gone() {
    let (_scratch, app, mut record, lock) = fixture();
    let id = &record.run_id;
    let live = app.live(id);
    let worker = File::open(live.join("lease")).unwrap();
    worker.lock_shared().unwrap();
    record.state = RunState::Running;
    record.timestamps.started_at = Some(now());
    record.resources.cpu_threads = Index::new(1).unwrap();
    write_json(&live.join("manifest.json"), &record).unwrap();
    fs::write(
        live.join("events.jsonl"),
        b"{\"step\":1,\"total_steps\":4,\"elapsed_s\":1}\n{\"step\":2",
    )
    .unwrap();
    drop(lock);
    assert_eq!(app.inspect(id).unwrap().state, RunState::Running);
    assert_eq!(app.events(id).unwrap().len(), 1);
    drop(worker);
    let recovered = app.wait(id, Duration::from_secs(2)).unwrap();
    assert_eq!(recovered.state, RunState::Interrupted);
    assert_eq!(app.inspect(id).unwrap(), recovered);
    let events = app.events(id).unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].step, 1);
    assert!(!live.exists());
}

#[cfg(unix)]
#[test]
fn nonzero_exit_after_start_is_failed() {
    use std::os::unix::process::ExitStatusExt;
    let (_scratch, app, mut record, _lock) = fixture();
    record.state = RunState::Running;
    record.timestamps.started_at = Some(now());
    record.resources.cpu_threads = Index::new(1).unwrap();
    write_json(&app.live(&record.run_id).join("manifest.json"), &record).unwrap();
    app.publish_failure(&record.run_id, Some(ExitStatus::from_raw(7 << 8)))
        .unwrap();
    let failed = app.inspect(&record.run_id).unwrap();
    assert_eq!(failed.state, RunState::Failed);
    assert_eq!(failed.exit_code, Some(ExitCode(7)));
}

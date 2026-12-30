use std::{
    fs::{self, File},
    path::Path,
    process::{Child, Command, ExitStatus, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    thread::{self, JoinHandle},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use hydroflow_model::{
    contract::{Count, Index, Label, SafeUint, Version1},
    manifest::{
        EngineProvenance, ExitCode, FloatPrecision, GitCommit, RunId, RunManifest, RunResources,
        RunState, RunTimestamps, Sha256,
    },
    study::{Model, Study},
};
use hydroflow_store::{ArchiveWriter, RunArchive, resolved_study_sha256};
use rustix::process::{Pid, Signal, kill_process};
#[cfg(unix)]
use std::os::unix::process::CommandExt;

use crate::{Application, Error, Result, now, write_json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchPolicy {
    Fresh,
    /// Reuse an identical queued, running or completed study in this root.
    Reuse,
}

type Enqueued = (RunId, Sha256, Option<JoinHandle<()>>);

impl Application {
    pub fn launch(&self, study: &Study, policy: LaunchPolicy) -> Result<RunId> {
        self.launch_with_digest(study, policy, None)
            .map(|(id, _)| id)
    }

    pub(crate) fn launch_with_digest(
        &self,
        study: &Study,
        policy: LaunchPolicy,
        expected: Option<&Sha256>,
    ) -> Result<(RunId, Sha256)> {
        self.enqueue(study, policy, None, None, expected)
            .map(|(id, digest, _)| (id, digest))
    }

    /// Launch a fresh study under an ID assigned by a verified batch.
    pub fn launch_fresh_with_id(&self, study: &Study, id: &RunId) -> Result<RunId> {
        self.enqueue(study, LaunchPolicy::Fresh, None, Some(id), None)
            .map(|(id, _, _)| id)
    }

    /// Keep a supervisor handle so a campaign only releases a slot after reaping.
    pub(crate) fn launch_supervised(&self, study: &Study) -> Result<(RunId, JoinHandle<()>)> {
        let (id, _, supervisor) = self.enqueue(study, LaunchPolicy::Fresh, None, None, None)?;
        Ok((
            id,
            supervisor.expect("a fresh launch always has a supervisor"),
        ))
    }

    /// Resume the most recent checkpoint of this immutable interrupted run.
    /// A continuation has a new ID and a fresh wall-clock allowance.
    pub fn resume(&self, id: &RunId) -> Result<RunId> {
        self.resume_with_digest(id).map(|(id, _)| id)
    }

    pub(crate) fn resume_with_digest(&self, id: &RunId) -> Result<(RunId, Sha256)> {
        let parent = self.archive(id)?;
        if parent.manifest().state != RunState::Interrupted || parent.study().model != Model::Swe2d
        {
            return Err(Error::Conflict(
                "Resume requires an interrupted hydraulic run with a checkpoint.".into(),
            ));
        }
        self.enqueue(
            parent.study(),
            LaunchPolicy::Fresh,
            Some(&parent),
            None,
            None,
        )
        .map(|(id, digest, _)| (id, digest))
    }

    fn enqueue(
        &self,
        study: &Study,
        policy: LaunchPolicy,
        parent: Option<&RunArchive>,
        assigned_id: Option<&RunId>,
        expected_digest: Option<&Sha256>,
    ) -> Result<Enqueued> {
        let hash = resolved_study_sha256(study)?;
        if expected_digest.is_some_and(|expected| *expected != hash) {
            return Err(Error::Conflict(
                "Study changed after validation. Validate again before launching.".into(),
            ));
        }
        let mut manifest = queued(hash, study)?;
        if let Some(id) = assigned_id {
            manifest.run_id = id.clone();
        }
        if let Some(parent) = parent {
            if manifest.resolved_study_sha256 != parent.manifest().resolved_study_sha256 {
                return Err(Error::invalid(
                    "resume requires the original resolved study digest",
                ));
            }
            // Validate before allocating a live directory. The worker verifies
            // everything again before it copies the prefix or steps the solver.
            crate::worker::check_resume(parent, &manifest.engine)?;
            manifest.resumed_from = Some(parent.manifest().run_id.clone());
            manifest.validate()?;
        }
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.root.join(".active/launch.lock"))?;
        lock.lock()?;
        if policy == LaunchPolicy::Reuse
            && let Some(run) = self.list()?.into_iter().find(|run| {
                matches!(
                    run.state,
                    RunState::Queued | RunState::Running | RunState::Completed
                ) && run.resumed_from.is_none()
                    && run.resolved_study_sha256 == manifest.resolved_study_sha256
                    && run.engine == manifest.engine
            })
        {
            return Ok((run.run_id, run.resolved_study_sha256, None));
        }
        let id = manifest.run_id.clone();
        let conflict = || Error::Conflict(format!("run ID {} already exists", id.as_str()));
        match fs::symlink_metadata(self.root.join(id.as_str())) {
            Ok(_) => return Err(conflict()),
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => (),
            Err(why) => return Err(why.into()),
        }
        let live = self.live(&id);
        match fs::create_dir(&live) {
            Ok(()) => (),
            Err(why) if why.kind() == std::io::ErrorKind::AlreadyExists => return Err(conflict()),
            Err(why) => return Err(why.into()),
        }
        let prepare = || -> Result<File> {
            let lease = File::create_new(live.join("lease"))?;
            lease.lock_shared()?;
            write_json(&live.join("study.json"), study)?;
            File::create_new(live.join("events.jsonl"))?;
            write_json(&live.join("manifest.json"), &manifest)?;
            Ok(lease)
        };
        let lease = prepare().inspect_err(|_| {
            let _ = fs::remove_dir_all(&live);
        })?;
        let app = self.clone();
        let run_id = id.clone();
        let launch = thread::Builder::new()
            .name(format!("worker-{}", id.as_str()))
            .spawn(move || {
                let _lease = lease;
                let live = app.live(&run_id);
                match app.supervise(&run_id) {
                    Ok(()) => {
                        let _ = fs::remove_dir_all(live);
                    }
                    Err(why) => {
                        let _ = fs::write(live.join("error"), why.to_string());
                    }
                }
            });
        let supervisor = match launch {
            Ok(supervisor) => supervisor,
            Err(err) => {
                fs::remove_dir_all(live)?;
                return Err(err.into());
            }
        };
        Ok((id, manifest.resolved_study_sha256, Some(supervisor)))
    }

    /// Reconcile a lost host only after both host and worker released their locks.
    /// The PID file is observational and cannot establish process ownership.
    pub(crate) fn recover(&self, id: &RunId) -> Result<()> {
        let live = self.live(id);
        if !live.join("manifest.json").try_exists()? {
            return Ok(());
        }
        if !fs::symlink_metadata(&live)
            .map(|m| m.is_dir())
            .unwrap_or(false)
        {
            if !live.try_exists()? {
                return Ok(());
            }
            return Err(Error::invalid("unexpected live run path"));
        }
        let lease = match File::open(live.join("lease")) {
            Ok(file) => file,
            Err(e)
                if e.kind() == std::io::ErrorKind::NotFound
                    && (!live.join("manifest.json").try_exists()?
                        || self.root.join(id.as_str()).try_exists()?) =>
            {
                return Ok(());
            }
            Err(e) => return Err(e.into()),
        };
        match lease.try_lock() {
            Ok(()) => (),
            Err(fs::TryLockError::WouldBlock) => return Ok(()),
            Err(fs::TryLockError::Error(err)) => return Err(err.into()),
        }
        if !live.join("manifest.json").try_exists()? {
            return Ok(());
        }
        if !self.root.join(id.as_str()).try_exists()? {
            self.publish_failure(id, None)?;
        }
        self.archive(id)?;
        // Keep unexpected exit evidence separate from future discovery.
        fs::rename(
            &live,
            self.root
                .join(".active")
                .join(format!(".recovered-{}", id.as_str())),
        )?;
        Ok(())
    }

    fn supervise(&self, id: &RunId) -> Result<()> {
        let live = self.live(id);
        let stderr = if cfg!(feature = "measure-output")
            && std::env::var_os("HYDROFLOW_MEASURE_OUTPUT").is_some_and(|value| value == "1")
        {
            Stdio::inherit()
        } else {
            Stdio::null()
        };
        let mut command = Command::new(&self.worker);
        command
            .arg(&self.root)
            .arg(id.as_str())
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(stderr);
        // The supervisor forwards terminal stops once the worker has installed handlers.
        #[cfg(unix)]
        command.process_group(0);
        let status = match command.spawn() {
            Err(_) => None,
            Ok(mut child) => {
                let _ = fs::write(live.join("pid"), child.id().to_string());
                Some(monitor(&mut child, &live).inspect_err(|_| {
                    let _ = child.kill();
                    let _ = child.wait();
                })?)
            }
        };
        if !self.root.join(id.as_str()).try_exists()? {
            self.publish_failure(id, status)?;
        }
        Ok(())
    }

    /// Recover a launch failure or an exit before the worker's atomic publication.
    fn publish_failure(&self, id: &RunId, status: Option<ExitStatus>) -> Result<()> {
        let live = self.live(id);
        let mut record: RunManifest =
            serde_json::from_slice(&fs::read(live.join("manifest.json"))?)?;
        let study: Study = serde_json::from_slice(&fs::read(live.join("study.json"))?)?;
        record.validate()?;
        if record.run_id != *id
            || record.state.is_terminal()
            || record.model != study.model
            || record.terrain_metadata != study.domain.terrain_metadata
            || resolved_study_sha256(&study)? != record.resolved_study_sha256
        {
            return Err(Error::invalid("cannot recover an inconsistent live run"));
        }
        let started = record.timestamps.started_at.as_ref();
        let mut writer =
            ArchiveWriter::new(&self.root, id.clone(), &study, record.engine.precision)?;
        // Keep the complete lines the host could observe, even after an abrupt exit.
        for event in self.read_events(id)? {
            writer.append_event(&event)?;
        }
        record.timestamps.finished_at =
            Some(now().max(started.unwrap_or(&record.timestamps.queued_at).clone()));
        let message = if status.is_none() && started.is_none() {
            "Worker could not start. Check the hydroflow-runner path and permissions."
        } else {
            "Worker exited before publication. Check available disk space and the worker installation."
        };
        record.warnings.push(Label::new(message)?);
        if started.is_some() && status.is_none_or(|s| s.code().is_none()) {
            record.state = RunState::Interrupted;
        } else {
            record.state = RunState::Failed;
            if started.is_some() {
                record.exit_code = status
                    .and_then(|s| s.code())
                    .filter(|&n| n != 0)
                    .map(ExitCode);
            }
        }
        writer.finish(record)?;
        Ok(())
    }
}

fn monitor(child: &mut Child, live: &Path) -> Result<ExitStatus> {
    let mut signalled = false;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        if !signalled {
            let request = if live.join("interrupt").exists() {
                Some(Signal::TERM)
            } else if live.join("cancel").exists() {
                Some(Signal::USR1)
            } else {
                None
            };
            if let Some(signal) = request
                && let Ok(bytes) = fs::read(live.join("manifest.json"))
                && let Ok(record) = serde_json::from_slice::<RunManifest>(&bytes)
                && record.state == RunState::Running
                && let Some(pid) = Pid::from_raw(child.id() as i32)
            {
                // Only this thread can reap this child. Never signal a PID loaded from disk.
                let _ = kill_process(pid, signal);
                signalled = true;
            }
        }
        thread::sleep(Duration::from_millis(2));
    }
}

pub(crate) fn allocate_id(prefix: &str) -> Result<RunId> {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::invalid("correct the system clock"))?
        .as_nanos();
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    Ok(RunId::new(&format!(
        "{prefix}-{stamp:x}-{:x}-{sequence:x}",
        std::process::id()
    ))?)
}

fn queued(resolved_study_sha256: Sha256, study: &Study) -> Result<RunManifest> {
    let run_id = allocate_id("run")?;
    let cpu = fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|text| {
            text.lines()
                .filter_map(|line| line.split_once(':'))
                .find(|(key, _)| key.trim() == "model name")
                .map(|(_, value)| value.trim().to_owned())
        })
        .unwrap_or_default();
    let machine = format!(
        "{} {} {}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        cpu
    );
    let record = RunManifest {
        model: study.model,
        schema_version: Version1,
        run_id,
        state: RunState::Queued,
        timestamps: RunTimestamps {
            queued_at: now(),
            started_at: None,
            finished_at: None,
        },
        resolved_study_sha256,
        terrain_metadata: study.domain.terrain_metadata.clone(),
        inputs: vec![],
        engine: EngineProvenance {
            version: Label::new(env!("CARGO_PKG_VERSION"))?,
            commit: GitCommit::new(env!("HYDROFLOW_COMMIT"))?,
            toolchain: Label::new(env!("HYDROFLOW_COMPILER"))?,
            machine: Label::new(machine.trim())?,
            threads: Count::new(study.threads())?,
            precision: FloatPrecision::F64,
        },
        resources: RunResources {
            cpu_threads: Index::new(0)?,
            field_bytes: SafeUint::new(0)?,
        },
        exit_code: None,
        diagnostics: None,
        resumed_from: None,
        warnings: vec![],
        artefacts: vec![],
    };
    record.validate()?;
    Ok(record)
}

#[cfg(test)]
mod tests {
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
            serde_json::from_str(include_str!("../../hydroflow-model/examples/dummy.json"))
                .unwrap();
        let record = queued(resolved_study_sha256(&study).unwrap(), &study).unwrap();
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
}

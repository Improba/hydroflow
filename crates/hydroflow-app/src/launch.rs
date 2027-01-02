use std::{
    fs::{self, File},
    path::Path,
    process::{Child, ExitStatus, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    thread::{self, JoinHandle},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use hydroflow_model::{
    contract::{Index, Label, SafeUint, Version1},
    manifest::{
        EngineProvenance, ExecutionTarget, ExitCode, RunId, RunManifest, RunResources, RunState,
        RunTimestamps, Sha256,
    },
    study::Study,
};
use hydroflow_store::{ArchiveWriter, RunArchive, resolved_study_sha256};
use rustix::process::{Pid, Signal, kill_process};
#[cfg(unix)]
use std::os::unix::process::CommandExt;

use crate::{Application, Error, Result, now, write_json};

mod runner;

use runner::Runner;
pub use runner::{Target, runner_identity};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchPolicy {
    Fresh,
    /// Reuse an identical queued, running or completed study in this root.
    Reuse,
}

/// The last one is an identical run that could not be reused, because its verification failed.
type Enqueued = (RunId, Sha256, Option<JoinHandle<()>>, Option<RunId>);

impl Application {
    pub fn launch(&self, study: &Study, policy: LaunchPolicy) -> Result<RunId> {
        self.launch_on(study, policy, Target::Cpu)
    }

    /// Request a specific local execution target.
    pub fn launch_on(&self, study: &Study, policy: LaunchPolicy, target: Target) -> Result<RunId> {
        self.launch_with_digest(study, policy, target, None)
            .map(|(id, ..)| id)
    }

    pub(crate) fn launch_with_digest(
        &self,
        study: &Study,
        policy: LaunchPolicy,
        target: Target,
        expected: Option<&Sha256>,
    ) -> Result<(RunId, Sha256, Option<RunId>)> {
        self.enqueue(study, policy, target, None, None, expected)
            .map(|(id, digest, _, damaged)| (id, digest, damaged))
    }

    /// Launch a fresh study under an ID assigned by a verified batch.
    pub fn launch_fresh_with_id(&self, study: &Study, id: &RunId) -> Result<RunId> {
        self.enqueue(
            study,
            LaunchPolicy::Fresh,
            Target::Cpu,
            None,
            Some(id),
            None,
        )
        .map(|(id, ..)| id)
    }

    /// Keep a supervisor handle so a campaign only releases a slot after reaping.
    pub(crate) fn launch_supervised(&self, study: &Study) -> Result<(RunId, JoinHandle<()>)> {
        let (id, _, supervisor, _) =
            self.enqueue(study, LaunchPolicy::Fresh, Target::Cpu, None, None, None)?;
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
        let parent = self.resume_archive(id)?;
        self.enqueue(
            parent.study(),
            LaunchPolicy::Fresh,
            Target::from(&parent.manifest().engine.execution),
            Some(&parent),
            None,
            None,
        )
        .map(|(id, digest, ..)| (id, digest))
    }

    fn enqueue(
        &self,
        study: &Study,
        policy: LaunchPolicy,
        target: Target,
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
        let (runner, engine) = Runner::select(&self.worker, study, target)?;
        let mut manifest = queued(hash, study, engine)?;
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
        let (reusable, damaged) = match policy {
            LaunchPolicy::Reuse => self.reusable(&manifest)?,
            LaunchPolicy::Fresh => (None, None),
        };
        if let Some(id) = reusable {
            return Ok((id, manifest.resolved_study_sha256, None, None));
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
                match app.supervise(&run_id, &runner) {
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
        Ok((
            id,
            manifest.resolved_study_sha256,
            Some(supervisor),
            damaged,
        ))
    }

    /// The latest identical run that still passes its verification, or else one that failed it.
    fn reusable(&self, wanted: &RunManifest) -> Result<(Option<RunId>, Option<RunId>)> {
        let same = |run: &RunManifest| {
            matches!(
                run.state,
                RunState::Queued | RunState::Running | RunState::Completed
            ) && run.resumed_from.is_none()
                && run.resolved_study_sha256 == wanted.resolved_study_sha256
                && run.engine == wanted.engine
        };
        let mut damaged = None;
        for id in self.run_ids()?.into_iter().rev() {
            let live = self.live(&id).join("manifest.json");
            let bytes = fs::read(live).or_else(|_| fs::read(self.manifest_path(&id)));
            let recorded = bytes.map(|bytes| serde_json::from_slice(&bytes));
            if !matches!(recorded, Ok(Ok(run)) if same(&run)) {
                continue;
            }
            match self.inspect(&id) {
                Ok(run) if same(&run) => return Ok((Some(id), None)),
                Ok(_) => (),
                Err(_) => damaged = Some(id),
            }
        }
        Ok((None, damaged))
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

    fn supervise(&self, id: &RunId, runner: &Runner) -> Result<()> {
        let live = self.live(id);
        let stderr = if cfg!(feature = "measure-output")
            && std::env::var_os("HYDROFLOW_MEASURE_OUTPUT").is_some_and(|value| value == "1")
        {
            Stdio::inherit()
        } else {
            Stdio::null()
        };
        let mut command = runner.command();
        command
            .arg(&self.root)
            .arg(id.as_str())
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
            match record.engine.execution {
                ExecutionTarget::Cpu {} => {
                    "Worker could not start. Check the hydroflow-runner path and permissions."
                }
                ExecutionTarget::Cuda { .. } => {
                    "Worker could not start. Check the hydroflow-cuda-runner path and permissions."
                }
            }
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

fn queued(
    resolved_study_sha256: Sha256,
    study: &Study,
    engine: EngineProvenance,
) -> Result<RunManifest> {
    let run_id = allocate_id("run")?;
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
        engine,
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
mod tests;

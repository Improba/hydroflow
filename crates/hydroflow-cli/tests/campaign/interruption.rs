use std::{
    fs::{self, File},
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Child, Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

use rustix::{
    fd::OwnedFd,
    process::{Pid, PidfdFlags, Signal, kill_process, pidfd_open, pidfd_send_signal},
};
use serde_json::{Value, json};

use super::{
    INPUT, Workspace, archived_manifest, binary, check_cost, fixture, json_output, link_binary,
    read_json, report_rows, run_id,
};

const ROOT: &str = "interrupted runs";
const STDOUT: &str = "interrupt.stdout";
const STDERR: &str = "interrupt.stderr";

#[test]
fn sigterm_reaps_the_active_worker_and_leaves_the_queued_worker_unlaunched() {
    let workspace = Workspace::new();
    let study_path = workspace.0.join("bundle").join(fixture::ENTRIES[0].1);
    let mut study = read_json(&study_path);
    // Keep the worker active while the test waits for its first event.
    study["conditions"]["duration_s"] = json!(20_000);
    study["outputs"]["every_steps"] = json!(20_000);
    fixture::write_json(&study_path, &study);

    let installed = workspace.0.canonicalize().unwrap().join("observed");
    fs::create_dir(&installed).unwrap();
    let cli = installed.join("hydroflow");
    link_binary(binary(), &cli);
    link_binary(
        &binary().with_file_name("hydroflow-runner"),
        &installed.join("real-runner"),
    );
    let shim = installed.join("hydroflow-runner");
    fs::write(
        &shim,
        r#"#!/bin/sh
set -eu
printf '%s %s\n' "$2" "$$" >> "$1/worker-launches"
exec "${0%/*}/real-runner" "$@"
"#,
    )
    .unwrap();
    fs::set_permissions(shim, fs::Permissions::from_mode(0o755)).unwrap();

    let mut command = CampaignProcess::start(&workspace, &cli);
    let root = workspace.0.join(ROOT);
    let launches = root.join("worker-launches");
    let (active_id, worker) = until("the first worker to start", || {
        command.assert_running(&workspace);
        let observed = fs::read_to_string(&launches).ok()?;
        let (id, pid) = observed.strip_suffix('\n')?.split_once(' ')?;
        Some((id.to_owned(), Pid::from_raw(pid.parse().unwrap()).unwrap()))
    });
    assert!(command.owns_worker(worker));
    command.worker = Some(pidfd_open(worker, PidfdFlags::empty()).unwrap());
    let active = root.join(".active").join(&active_id);
    until("the real worker's first event", || {
        command.assert_running(&workspace);
        let events = fs::read(active.join("events.jsonl")).ok()?;
        events.contains(&b'\n').then_some(())
    });

    pidfd_send_signal(command.worker.as_ref().unwrap(), Signal::STOP).unwrap();
    until("the active worker to be held", || {
        command.assert_running(&workspace);
        let status = worker_status(worker)?;
        status
            .lines()
            .any(|line| line.starts_with("State:\tT"))
            .then_some(())
    });

    kill_process(command.pid(), Signal::TERM).unwrap();
    until("the interrupt request to reach the held worker", || {
        command.assert_running(&workspace);
        active.join("interrupt").is_file().then_some(())
    });
    pidfd_send_signal(command.worker.as_ref().unwrap(), Signal::CONT).unwrap();
    let report = json_output(&command.finish(&workspace), 130);

    let rows = report_rows(&report);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["id"], fixture::ENTRIES[0].0);
    assert_eq!(rows[0]["state"], "interrupted");
    assert_eq!(run_id(&rows[0]), active_id);
    let manifest = archived_manifest(&workspace, ROOT, &rows[0]);
    check_cost(&rows[0], &manifest);

    assert_eq!(rows[1]["id"], fixture::ENTRIES[1].0);
    assert_eq!(rows[1]["state"], "interrupted");
    assert!(
        rows[1]["error"]
            .as_str()
            .is_some_and(|error| error.contains("before launch"))
    );
    for key in ["run_id", "archive", "wall_time_s", "compute_cost_thread_s"] {
        assert_eq!(rows[1].get(key), Some(&Value::Null), "{key}");
    }

    assert_eq!(
        fs::read_to_string(&launches).unwrap(),
        format!("{active_id} {}\n", worker.as_raw_nonzero()),
    );
    assert!(worker_status(worker).is_none(), "worker was not reaped");
    assert!(!active.exists(), "transient worker directory was retained");
    assert_eq!(
        json_output(&workspace.execute(ROOT, &["list"]), 0),
        json!([manifest])
    );
}

struct CampaignProcess {
    child: Child,
    worker: Option<OwnedFd>,
}

impl CampaignProcess {
    fn start(workspace: &Workspace, cli: &Path) -> Self {
        let child = Command::new(cli)
            .current_dir(&workspace.0)
            .args(["--root", ROOT, "campaign", "run", INPUT])
            .stdin(Stdio::null())
            .stdout(File::create(workspace.0.join(STDOUT)).unwrap())
            .stderr(File::create(workspace.0.join(STDERR)).unwrap())
            .spawn()
            .unwrap();
        Self {
            child,
            worker: None,
        }
    }

    fn pid(&self) -> Pid {
        Pid::from_raw(self.child.id().try_into().unwrap()).unwrap()
    }

    fn owns_worker(&self, worker: Pid) -> bool {
        let expected = format!("PPid:\t{}", self.child.id());
        worker_status(worker).is_some_and(|status| status.lines().any(|line| line == expected))
    }

    fn assert_running(&mut self, workspace: &Workspace) {
        assert!(
            self.child.try_wait().unwrap().is_none(),
            "campaign exited early: {}",
            fs::read_to_string(workspace.0.join(STDERR)).unwrap()
        );
    }

    fn finish(&mut self, workspace: &Workspace) -> Output {
        let status = until("the interrupted campaign to exit", || {
            self.child.try_wait().unwrap()
        });
        Output {
            status,
            stdout: fs::read(workspace.0.join(STDOUT)).unwrap(),
            stderr: fs::read(workspace.0.join(STDERR)).unwrap(),
        }
    }
}

impl Drop for CampaignProcess {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = kill_process(self.pid(), Signal::TERM);
            if let Some(worker) = &self.worker {
                let _ = pidfd_send_signal(worker, Signal::CONT);
            }
            let deadline = Instant::now() + Duration::from_secs(2);
            while matches!(self.child.try_wait(), Ok(None)) && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(5));
            }
            if matches!(self.child.try_wait(), Ok(None)) {
                let _ = self.child.kill();
                let _ = self.child.wait();
            }
        }
        // If a regression killed the coordinator early, its held worker can be orphaned.
        if let Some(worker) = &self.worker {
            let _ = pidfd_send_signal(worker, Signal::KILL);
        }
    }
}

fn worker_status(pid: Pid) -> Option<String> {
    fs::read_to_string(format!("/proc/{}/status", pid.as_raw_nonzero())).ok()
}

fn until<T>(event: &str, mut poll: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(value) = poll() {
            return value;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {event}");
        thread::sleep(Duration::from_millis(5));
    }
}

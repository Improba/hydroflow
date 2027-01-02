use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::atomic::{AtomicU64, Ordering},
};

use serde_json::{Value, json};

#[path = "study_tools/fine_zones.rs"]
mod fine_zones;
#[path = "study_tools/hazard.rs"]
mod hazard;
mod hydraulics;
#[path = "study_tools/place.rs"]
mod place;
#[path = "study_tools/portions.rs"]
mod portions;
#[path = "study_tools/screen.rs"]
mod screen;
#[path = "study_tools/workflow.rs"]
mod study_tools;
#[path = "study_tools/summary.rs"]
mod summary;
mod verification;

const DUMMY: &str = include_str!("../../hydroflow-model/examples/dummy.json");

struct Workspace(PathBuf);

impl Workspace {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.work/cli-tests");
        fs::create_dir_all(&parent).unwrap();
        let path = parent.join(format!(
            "{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fs::write(path.join("dummy.json"), DUMMY).unwrap();
        Self(path)
    }

    fn command(&self, executable: &Path) -> Command {
        let mut command = Command::new(executable);
        command.current_dir(&self.0).stdin(Stdio::null());
        command
    }

    fn cli(&self) -> Command {
        self.command(binary())
    }

    fn isolated_cli(&self) -> Command {
        let isolated = fs::canonicalize(&self.0).unwrap().join("hydroflow");
        fs::hard_link(binary(), &isolated)
            .or_else(|_| fs::copy(binary(), &isolated).map(|_| ()))
            .unwrap();
        self.command(&isolated)
    }

    fn execute(&self, args: &[&str]) -> Output {
        self.cli().args(args).output().unwrap()
    }

    fn in_root(&self, args: &[&str]) -> Output {
        self.cli()
            .args(["--root", "run records"])
            .args(args)
            .output()
            .unwrap()
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn binary() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_hydroflow"))
}

fn assert_exit(output: &Output, code: i32) {
    assert_eq!(
        output.status.code(),
        Some(code),
        "stderr: {}\nstdout: {}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
}

fn output_json(output: &Output, code: i32) -> Value {
    assert_exit(output, code);
    assert!(output.stdout.ends_with(b"\n"));
    serde_json::from_slice(&output.stdout).unwrap()
}

fn stderr(output: &Output) -> &str {
    std::str::from_utf8(&output.stderr).unwrap()
}

fn diagnostic(output: &Output, code: i32, message: &str) {
    assert_exit(output, code);
    assert!(output.stdout.is_empty());
    assert!(stderr(output).contains(message), "{output:?}");
}

fn run_id(manifest: &Value) -> &str {
    manifest["run_id"].as_str().unwrap()
}

#[test]
fn validates_runs_inspects_and_compares_archived_dummy_studies() {
    assert!(
        binary().with_file_name("hydroflow-runner").is_file(),
        "build hydroflow-app --bin hydroflow-runner with the same Cargo profile and target directory"
    );
    let workspace = Workspace::new();
    let valid = workspace.execute(&["validate", "dummy.json"]);
    assert_eq!(
        output_json(&valid, 0),
        serde_json::from_str::<Value>(DUMMY).unwrap()
    );
    assert_eq!(stderr(&valid), "dummy.json: the study is valid.\n");
    assert!(!workspace.0.join("run records").exists());
    assert_eq!(output_json(&workspace.in_root(&["list"]), 0), json!([]));

    let first = workspace.in_root(&["run", "dummy.json"]);
    let left = output_json(&first, 0);
    let id = run_id(&left);
    assert_eq!(left["state"], "completed");
    assert_eq!(left["exit_code"], 0);
    assert_eq!(
        stderr(&first),
        format!(
            "run_id={id}\nSynthetic dummy model\nwarning: {}\nresult_quality=complete run_id={id}\n",
            left["warnings"][0].as_str().unwrap()
        )
    );
    assert_eq!(output_json(&workspace.in_root(&["inspect", id]), 0), left);
    let archive = workspace.0.join("run records").join(id);
    let archived = fs::read(archive.join("manifest.json")).unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&archived).unwrap(), left);

    let events = output_json(&workspace.in_root(&["events", id]), 0);
    let records = events.as_array().unwrap();
    assert_eq!(records.len(), 5);
    assert_eq!(
        records[0],
        json!({"step": 1, "total_steps": 4, "elapsed_s": 1})
    );
    assert_eq!(records[2]["warning"], left["warnings"][0]);

    let right = output_json(
        &workspace.in_root(&["run", "dummy.json", "--target", "cpu"]),
        0,
    );
    let second = run_id(&right);
    assert_ne!(id, second);
    assert_eq!(
        left["resolved_study_sha256"],
        right["resolved_study_sha256"]
    );
    assert_eq!(left["artefacts"], right["artefacts"]);
    assert_eq!(left["engine"], right["engine"]);
    let listed = output_json(&workspace.in_root(&["list"]), 0);
    assert_eq!(listed, json!([right, left]));

    let comparison = output_json(&workspace.in_root(&["compare", id, second]), 0);
    assert_eq!(comparison["left_run_id"], id);
    assert_eq!(comparison["right_run_id"], second);
    assert_eq!(comparison["left_quality"], "complete");
    assert_eq!(comparison["right_quality"], "complete");
    assert_eq!(comparison["frame_count"], 3);
    let variables = comparison["variables"].as_array().unwrap();
    assert_eq!(variables.len(), 3);
    assert_eq!(
        variables[0],
        json!({
            "name": "dummy_signal", "unit": "1", "sample_count": 36,
            "max_absolute_difference": 0.0, "mean_absolute_difference": 0.0, "signed_bias": 0.0
        })
    );

    let completed = workspace.in_root(&["cancel", id]);
    diagnostic(&completed, 5, "run already finished");
}

#[test]
fn help_usage_invalid_study_and_missing_run_have_distinct_statuses() {
    let workspace = Workspace::new();
    let help = workspace.execute(&["--help"]);
    diagnostic(&help, 0, "Usage:");
    assert!(stderr(&help).starts_with("Usage:\n"));
    diagnostic(
        &workspace.execute(&["run", "dummy.json"]),
        2,
        "--root PATH run FILE",
    );
    diagnostic(
        &workspace.in_root(&["inspect", "../dummy"]),
        2,
        "expected a run ID",
    );
    diagnostic(
        &workspace.in_root(&["inspect", "unknown-run"]),
        4,
        "no run with ID unknown-run",
    );
    diagnostic(
        &workspace.execute(&["validate", "missing.json"]),
        1,
        "read missing.json",
    );

    let invalid = DUMMY.replacen(
        "\"schema_version\": 1",
        "\"schema_version\": 1, \"schema_version\": 1",
        1,
    );
    let invalid_file = "invalid.json";
    fs::write(workspace.0.join(invalid_file), invalid).unwrap();
    for command in [
        workspace.execute(&["validate", invalid_file]),
        workspace.execute(&["--root", "new root", "run", invalid_file]),
    ] {
        diagnostic(&command, 3, "remove the duplicate key");
    }
    assert!(!workspace.0.join("new root").exists());
}

#[test]
fn malformed_targets_are_rejected_before_reading_the_study_or_creating_the_root() {
    let workspace = Workspace::new();
    for args in [
        &["run", "missing.json", "--target", "gpu"][..],
        &["run", "missing.json", "--target"],
        &["run", "missing.json", "--target", "cpu", "--target", "cpu"],
        &["run", "missing.json", "--target", "cuda", "--target", "cpu"],
        &["run", "--target", "cuda"],
    ] {
        diagnostic(&workspace.in_root(args), 2, "[--target cpu|cuda]");
        assert!(!workspace.0.join("run records").exists());
    }
}

#[test]
fn missing_runner_publishes_a_failed_manifest() {
    let workspace = Workspace::new();
    let failed = workspace
        .isolated_cli()
        .args(["--root", "run records", "run", "dummy.json"])
        .output()
        .unwrap();
    let manifest = output_json(&failed, 1);
    assert_eq!(manifest["state"], "failed");
    assert!(stderr(&failed).contains("result_quality=failed"));
    assert!(
        manifest["warnings"][0]
            .as_str()
            .unwrap()
            .contains("hydroflow-runner")
    );
    assert_eq!(
        output_json(&workspace.in_root(&["inspect", run_id(&manifest)]), 0),
        manifest
    );
}

#[cfg(target_os = "linux")]
mod stops {
    use super::*;
    use rustix::process::{Pid, Signal, getpgid, kill_process, kill_process_group};
    use std::{
        os::unix::process::CommandExt,
        process::Child,
        thread,
        time::{Duration, Instant},
    };

    struct Foreground {
        child: Child,
        stdout: PathBuf,
        stderr: PathBuf,
    }

    impl Foreground {
        fn start(workspace: &Workspace) -> Self {
            let mut study: Value = serde_json::from_str(DUMMY).unwrap();
            study["domain"]["grid"]["columns"] = json!(200);
            study["domain"]["grid"]["rows"] = json!(100);
            for boundary in study["conditions"]["boundaries"].as_array_mut().unwrap() {
                boundary["end_index_exclusive"] = match boundary["edge"].as_str() {
                    Some("north" | "south") => json!(200),
                    _ => json!(100),
                };
            }
            study["conditions"]["duration_s"] = json!(1200);
            study["outputs"]["every_steps"] = json!(1);
            fs::write(
                workspace.0.join("active.json"),
                serde_json::to_vec(&study).unwrap(),
            )
            .unwrap();

            let stdout = workspace.0.join("foreground.json");
            let stderr = workspace.0.join("foreground.log");
            let child = workspace
                .cli()
                .args(["--root", "run records", "run", "active.json"])
                .stdout(fs::File::create(&stdout).unwrap())
                .stderr(fs::File::create(&stderr).unwrap())
                .process_group(0)
                .spawn()
                .unwrap();
            Self {
                child,
                stdout,
                stderr,
            }
        }

        fn pid(&self) -> Pid {
            Pid::from_raw(self.child.id().try_into().unwrap()).unwrap()
        }

        fn live_id(&mut self, workspace: &Workspace) -> String {
            let id = until(|| {
                self.assert_active();
                let logs = fs::read_to_string(&self.stderr).unwrap();
                let (line, _) = logs.split_once('\n')?;
                Some(line.strip_prefix("run_id=").unwrap().to_owned())
            });
            until(|| {
                self.assert_active();
                let progress = output_json(&workspace.in_root(&["events", &id]), 0);
                (!progress.as_array().unwrap().is_empty()).then_some(())
            });
            assert!(fs::read(&self.stdout).unwrap().is_empty());
            id
        }

        fn assert_active(&mut self) {
            assert!(
                self.child.try_wait().unwrap().is_none(),
                "foreground command exited early: {}",
                fs::read_to_string(&self.stderr).unwrap()
            );
        }

        fn finish(&mut self) -> Output {
            let status = until(|| self.child.try_wait().unwrap());
            Output {
                status,
                stdout: fs::read(&self.stdout).unwrap(),
                stderr: fs::read(&self.stderr).unwrap(),
            }
        }
    }

    impl Drop for Foreground {
        fn drop(&mut self) {
            if matches!(self.child.try_wait(), Ok(None)) {
                let _ = kill_process(self.pid(), Signal::TERM);
                let deadline = Instant::now() + Duration::from_secs(2);
                while matches!(self.child.try_wait(), Ok(None)) && Instant::now() < deadline {
                    thread::sleep(Duration::from_millis(5));
                }
                if matches!(self.child.try_wait(), Ok(None)) {
                    let _ = self.child.kill();
                    let _ = self.child.wait();
                }
            }
        }
    }

    fn until<T>(mut poll: impl FnMut() -> Option<T>) -> T {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(value) = poll() {
                return value;
            }
            assert!(
                Instant::now() < deadline,
                "timed out waiting for the foreground run"
            );
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn child_pid(workspace: &Workspace, id: &str) -> Pid {
        let pid = fs::read_to_string(workspace.0.join("run records/.active").join(id).join("pid"))
            .unwrap()
            .parse()
            .unwrap();
        Pid::from_raw(pid).unwrap()
    }

    fn assert_stopped(workspace: &Workspace, child: Pid, id: &str, state: &str, terminal: Value) {
        assert_eq!(terminal["state"], state);
        assert_eq!(run_id(&terminal), id);
        assert!(terminal["timestamps"]["finished_at"].is_string());
        let inspection = workspace.in_root(&["inspect", id]);
        assert_eq!(output_json(&inspection, 0), terminal);
        assert!(stderr(&inspection).contains("result_quality=partial"));
        assert!(
            !Path::new("/proc")
                .join(child.as_raw_nonzero().to_string())
                .exists()
        );
    }

    #[test]
    fn monitors_and_cancels_the_foreground_run_from_a_second_process() {
        let workspace = Workspace::new();
        let mut foreground = Foreground::start(&workspace);
        let id = foreground.live_id(&workspace);
        let runs = output_json(&workspace.in_root(&["list"]), 0);
        assert_eq!(run_id(&runs[0]), id);
        assert_eq!(runs[0]["state"], "running");
        let child = child_pid(&workspace, &id);
        diagnostic(
            &workspace.in_root(&["compare", &id, &id]),
            5,
            "run is still active",
        );
        let request = workspace.in_root(&["cancel", &id]);
        assert_eq!(
            output_json(&request, 0),
            json!({"run_id": id, "cancel_requested": true})
        );
        let terminal = output_json(&foreground.finish(), 6);
        assert_stopped(&workspace, child, &id, "cancelled", terminal);
    }

    #[test]
    fn foreground_ctrl_c_and_sigterm_publish_interrupted_manifests() {
        for signal in [Signal::INT, Signal::TERM] {
            let workspace = Workspace::new();
            let mut foreground = Foreground::start(&workspace);
            let id = foreground.live_id(&workspace);
            let child = child_pid(&workspace, &id);
            assert_eq!(getpgid(Some(child)).unwrap(), child);
            if signal == Signal::INT {
                kill_process_group(foreground.pid(), signal).unwrap();
            } else {
                kill_process(foreground.pid(), signal).unwrap();
            }
            let terminal = output_json(&foreground.finish(), 130);
            assert_stopped(&workspace, child, &id, "interrupted", terminal);
        }
    }
}

#[test]
fn discovery_reports_only_real_capabilities_without_enabling_controls() {
    let workspace = Workspace::new();
    let result = workspace.execute(&["capabilities"]);
    assert_eq!(
        output_json(&result, 0),
        json!({"capabilities": ["dummy", "swe-2d", "bc-wall", "wet-dry", "manning",
              "bc-discharge", "bc-level", "bc-supercritical-inflow", "bc-outflow", "bc-periodic", "worker-count"]})
    );
    assert!(result.stderr.is_empty());
    assert_exit(&workspace.execute(&["capabilities", "--all"]), 2);
    assert_exit(&workspace.execute(&["control-smoke"]), 2);
    assert_exit(&workspace.in_root(&["capabilities"]), 2);
    assert!(!workspace.0.join("run records").exists());
}

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

use serde_json::{Value, json};

#[path = "slurm_batch/dispatch.rs"]
mod dispatch;
#[path = "fixtures/campaign/mod.rs"]
mod fixture;
#[path = "slurm_batch/rejection.rs"]
mod rejection;

const CAMPAIGN: &str = "source bundle/campaign.json";
const PREPARED: &str = "prepared batch";
const REPEATED: &str = "repeated batch";
const RELOCATED: &str = "relocated batch; with 'quote' and $dollar";
const SCRIPT: &str = include_str!("fixtures/slurm/array.sh");
const TASKS: &str = include_str!("fixtures/slurm/tasks.json");

struct Workspace(PathBuf);

impl Workspace {
    fn new() -> Self {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.work/cli-slurm-tests");
        fs::create_dir_all(&parent).unwrap();
        let path = parent.join(std::process::id().to_string());
        fs::create_dir(&path).unwrap();
        Self(path.canonicalize().unwrap())
    }

    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_hydroflow"))
            .current_dir(&self.0)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    fn batch(&self, args: &[&str]) -> Output {
        let mut command = vec!["campaign", "slurm"];
        command.extend_from_slice(args);
        self.cli(&command)
    }

    fn array(&self, task: &str) -> Output {
        Command::new("/bin/sh")
            .current_dir(self.0.join(RELOCATED))
            .env("SLURM_ARRAY_TASK_ID", task)
            .arg("./array.sh")
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    fn source(&self, study: &str) -> PathBuf {
        self.0.join("source bundle").join(study)
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn rejects_batch_damage_then_verifies_determinism_and_executes_relocated_tasks() {
    let workspace = Workspace::new();
    let runner = Path::new(env!("CARGO_BIN_EXE_hydroflow")).with_file_name("hydroflow-runner");
    assert!(
        runner.is_file(),
        "build hydroflow-app --bin hydroflow-runner with the same profile and target directory"
    );
    fixture::write(&workspace.0.join("source bundle"));
    for ((_, study), (threads, max_runtime_ms)) in
        fixture::ENTRIES.into_iter().zip([(2, 50_000), (3, 60_001)])
    {
        let source = workspace.source(study);
        let mut value = read_json(&source);
        value["numerics"]["threads"] = json!(threads);
        value["numerics"]["max_runtime_ms"] = json!(max_runtime_ms);
        fixture::write_json(&source, &value);
    }
    rejection::reject_invalid_campaign(&workspace);
    let task_map = json_output(&workspace.batch(&["prepare", CAMPAIGN, PREPARED]));
    rejection::reject_corrupt_batch(&workspace);

    let batch = workspace.0.join(PREPARED);
    assert_eq!(
        fs::read(batch.join("campaign.json")).unwrap(),
        fs::read(workspace.0.join(CAMPAIGN)).unwrap()
    );
    let snapshot = task_snapshot(&batch);
    let expected_map: Value = serde_json::from_str(&snapshot).unwrap();
    assert_eq!(task_map, expected_map);
    assert_eq!(
        fs::read_to_string(batch.join("tasks.json")).unwrap(),
        snapshot
    );
    assert_eq!(fs::read(batch.join("array.sh")).unwrap(), SCRIPT.as_bytes());
    assert_eq!(
        json_output(&workspace.batch(&["verify", PREPARED])),
        expected_map
    );
    check_executable_files(&batch);
    check_inventory(&batch);
    check_repeat_and_optional_time_limit(&workspace, &expected_map);

    let references = fixture::ENTRIES.map(|(id, study)| {
        assert_eq!(
            fs::read(batch.join("studies").join(id).join("source.json")).unwrap(),
            fs::read(workspace.source(study)).unwrap()
        );
        let source = format!("source bundle/{study}");
        json_output(&workspace.cli(&["--root", "standalone", "run", &source]))
    });
    fs::rename(&batch, workspace.0.join(RELOCATED)).unwrap();
    fs::remove_dir_all(workspace.0.join("source bundle")).unwrap();
    dispatch::check_monitor_and_cancel(&workspace, &expected_map);
    fs::remove_dir_all(workspace.0.join(REPEATED)).unwrap();
    assert!(!workspace.0.join(PREPARED).exists());

    rejections_after_move(&workspace);
    assert_eq!(
        json_output(&workspace.batch(&["verify", RELOCATED])),
        expected_map
    );
    for (index, reference) in references.iter().enumerate() {
        let token = index.to_string();
        let output = workspace.array(&token);
        let actual = json_output(&output);
        let task = &expected_map["tasks"][index];
        let run_id = task["run_id"].as_str().unwrap();
        assert_eq!(actual["run_id"], run_id);
        assert_eq!(actual["state"], "completed");
        assert_eq!(
            actual["resolved_study_sha256"],
            task["resolved_study_sha256"]
        );
        assert_eq!(
            actual["resolved_study_sha256"],
            reference["resolved_study_sha256"]
        );
        assert_eq!(actual["resources"]["cpu_threads"], task["threads"]);
        assert_eq!(fields(&actual), fields(reference));

        let root = format!("{RELOCATED}/runs");
        assert_eq!(
            json_output(&workspace.cli(&["--root", &root, "inspect", run_id])),
            actual
        );
        let archive = workspace.0.join(&root).join(run_id);
        let archived_study = read_json(&archive.join("study.resolved.json"));
        assert_eq!(
            archived_study["numerics"]["max_runtime_ms"],
            task["max_runtime_ms"]
        );
        let path = archive.join("manifest.json");
        let before = fs::read(&path).unwrap();
        assert_rejected(&workspace.array(&token), 5, "duplicate task dispatch");
        assert_eq!(fs::read(&path).unwrap(), before);
    }
    assert_eq!(
        json_output(&workspace.batch(&["verify", RELOCATED])),
        expected_map
    );
    dispatch::check_verified_collection(&workspace, &expected_map);
}

fn rejections_after_move(workspace: &Workspace) {
    for (token, code) in [("-1", 2), ("0 1", 2), ("$(printf 0)", 2), ("2", 1)] {
        assert_rejected(&workspace.array(token), code, token);
    }
    assert!(!workspace.0.join(RELOCATED).join("runs").exists());
}

fn task_snapshot(batch: &Path) -> String {
    let digests = fixture::ENTRIES.map(|(id, _)| {
        digest(&fs::read(batch.join("studies").join(id).join("study.resolved.json")).unwrap())
    });
    let mut bound_bytes = fs::read(batch.join("campaign.json")).unwrap();
    for digest in &digests {
        bound_bytes.extend_from_slice(digest.as_bytes());
    }
    let bound_id = digest(&bound_bytes);
    TASKS
        .replace("@CAMPAIGN_PREFIX@", &bound_id[..32])
        .replace("@BASELINE_SHA256@", &digests[0])
        .replace("@ROUGHER_SHA256@", &digests[1])
}

fn check_executable_files(batch: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for path in ["array.sh", "bin/hydroflow", "bin/hydroflow-runner"] {
            assert_ne!(
                fs::metadata(batch.join(path)).unwrap().permissions().mode() & 0o111,
                0,
                "{path}"
            );
        }
    }
}

fn batch_paths() -> [&'static str; 9] {
    [
        "array.sh",
        "bin/hydroflow",
        "bin/hydroflow-runner",
        "campaign.json",
        "studies/baseline/source.json",
        "studies/baseline/study.resolved.json",
        "studies/rougher/source.json",
        "studies/rougher/study.resolved.json",
        "tasks.json",
    ]
}

fn check_inventory(batch: &Path) {
    let expected = batch_paths().map(|path| {
        let bytes = fs::read(batch.join(path)).unwrap();
        json!({"path": path, "size_bytes": bytes.len(), "sha256": digest(&bytes)})
    });
    assert_eq!(
        read_json(&batch.join("inventory.json")),
        json!({"schema_version": 1, "files": expected})
    );
}

fn check_repeat_and_optional_time_limit(workspace: &Workspace, expected: &Value) {
    let prepared = workspace.0.join(PREPARED);
    let repeated = workspace.0.join(REPEATED);
    assert_eq!(
        json_output(&workspace.batch(&["prepare", CAMPAIGN, REPEATED])),
        *expected
    );
    for path in batch_paths().into_iter().chain(["inventory.json"]) {
        assert_eq!(
            fs::read(prepared.join(path)).unwrap(),
            fs::read(repeated.join(path)).unwrap(),
            "{path}"
        );
    }

    let study_file = workspace.source(fixture::ENTRIES[1].1);
    let original = fs::read(&study_file).unwrap();
    let mut unlimited = read_json(&study_file);
    unlimited["numerics"]
        .as_object_mut()
        .unwrap()
        .remove("max_runtime_ms")
        .unwrap();
    fixture::write_json(&study_file, &unlimited);
    let path = "unbounded batch";
    let unbounded = json_output(&workspace.batch(&["prepare", CAMPAIGN, path]));
    assert_eq!(unbounded.get("time_limit_minutes"), Some(&Value::Null));
    assert_eq!(
        unbounded["tasks"][1].get("max_runtime_ms"),
        Some(&Value::Null)
    );
    assert_eq!(unbounded["tasks"][0]["max_runtime_ms"], 50_000);
    assert_eq!(
        fs::read_to_string(workspace.0.join(path).join("array.sh")).unwrap(),
        SCRIPT.replace("#SBATCH --time=3\n", "")
    );
    fs::write(study_file, original).unwrap();
}

fn fields(manifest: &Value) -> Vec<&Value> {
    let entries = manifest["artefacts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["kind"] == "field")
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), 13);
    entries
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn digest(bytes: &[u8]) -> String {
    let mut child = Command::new("python3")
        .args([
            "-c",
            "import hashlib, sys; print(hashlib.sha256(sys.stdin.buffer.read()).hexdigest())",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout)
        .unwrap()
        .trim_end()
        .to_owned()
}

fn assert_rejected(output: &Output, code: i32, context: &str) {
    assert_exit(output, code, context);
    assert!(output.stdout.is_empty(), "{context}");
    assert!(!output.stderr.is_empty(), "{context}");
}

fn assert_exit(output: &Output, code: i32, context: &str) {
    assert_eq!(
        output.status.code(),
        Some(code),
        "{context}\nstderr: {}\nstdout: {}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
}

fn json_output(output: &Output) -> Value {
    assert_exit(output, 0, "CLI JSON response");
    assert!(output.stdout.ends_with(b"\n"));
    serde_json::from_slice(&output.stdout).unwrap()
}

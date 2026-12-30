use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::atomic::{AtomicU64, Ordering},
};

use serde_json::Value;

#[path = "fixtures/campaign/mod.rs"]
mod fixture;
#[cfg(target_os = "linux")]
#[path = "campaign/interruption.rs"]
mod interruption;
#[path = "campaign/rejection.rs"]
mod rejection;

const INPUT: &str = "bundle/campaign.json";
const ROOT: &str = "campaign runs";

struct Workspace(PathBuf);

impl Workspace {
    fn new() -> Self {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.work/cli-campaign-tests");
        fs::create_dir_all(&parent).unwrap();
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = parent.join(format!(
            "{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fixture::write(&path.join("bundle"));
        Self(path)
    }

    fn execute(&self, root: &str, args: &[&str]) -> Output {
        self.execute_with(binary(), root, args)
    }

    fn execute_with(&self, cli: &Path, root: &str, args: &[&str]) -> Output {
        Command::new(cli)
            .current_dir(&self.0)
            .args(["--root", root])
            .args(args)
            .stdin(Stdio::null())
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

fn json_output(output: &Output, code: i32) -> Value {
    assert_exit(output, code);
    assert!(output.stdout.ends_with(b"\n"));
    serde_json::from_slice(&output.stdout).unwrap()
}

fn run_id(manifest: &Value) -> &str {
    manifest["run_id"].as_str().unwrap()
}

#[test]
fn rejects_bundles_then_validates_campaign_archives_and_replays_a_copy() {
    let workspace = Workspace::new();
    let runner = binary().with_file_name("hydroflow-runner");
    assert!(
        runner.is_file(),
        "build hydroflow-app --bin hydroflow-runner with the same Cargo profile and target directory"
    );

    rejection::reject_before_dispatch(&workspace);
    #[cfg(unix)]
    check_worker_failure(&workspace, &runner);

    let report = json_output(&workspace.execute(ROOT, &["campaign", "run", INPUT]), 0);
    let rows = report_rows(&report);
    assert_eq!(rows.len(), 2);

    let snapshot = workspace
        .0
        .join(ROOT)
        .join(".campaigns")
        .join(report["campaign_id"].as_str().unwrap());
    assert_eq!(
        fs::read(snapshot.join("campaign.json")).unwrap(),
        fs::read(workspace.0.join(INPUT)).unwrap()
    );

    let saved_report = read_json(&snapshot.join("result.json"));
    assert_eq!(saved_report, report);
    let inputs = read_json(&snapshot.join("inputs.json"));
    assert_eq!(inputs["schema_version"], 1);
    let inventory = inputs["runs"].as_array().unwrap();
    assert_eq!(inventory.len(), rows.len());

    let mut manifests = Vec::new();
    for ((row, (id, study)), snapshot_entry) in rows.iter().zip(fixture::ENTRIES).zip(inventory) {
        assert_eq!(row["id"], id);
        assert_eq!(row["study"], study);
        assert_eq!(row["state"], "completed", "{row:?}");
        assert_eq!(row.get("error"), Some(&Value::Null));
        let manifest = archived_manifest(&workspace, ROOT, row);
        assert_eq!(manifest["model"], "swe_2d");
        assert_eq!(manifest["exit_code"], 0);
        check_cost(row, &manifest);
        let reference = json_output(
            &workspace.execute("standalone", &["run", &format!("bundle/{study}")]),
            0,
        );
        assert_eq!(
            manifest["resolved_study_sha256"],
            reference["resolved_study_sha256"]
        );
        assert_eq!(field_inventory(&manifest), field_inventory(&reference));
        assert_eq!(
            fs::read(snapshot.join("studies").join(id).join("source.json")).unwrap(),
            fs::read(workspace.0.join("bundle").join(study)).unwrap()
        );
        assert_eq!(snapshot_entry["id"], id);
        assert_eq!(snapshot_entry["study"], study);
        assert_eq!(
            snapshot_entry["resolved_study_sha256"],
            manifest["resolved_study_sha256"]
        );
        assert_eq!(
            fs::read(
                snapshot
                    .join("studies")
                    .join(id)
                    .join("study.resolved.json")
            )
            .unwrap(),
            fs::read(
                workspace
                    .0
                    .join(ROOT)
                    .join(run_id(row))
                    .join("study.resolved.json")
            )
            .unwrap()
        );
        manifests.push(manifest);
    }

    let [baseline, rougher] = manifests.as_slice() else {
        unreachable!("two expected campaign archives")
    };
    assert_ne!(run_id(baseline), run_id(rougher));
    assert_ne!(
        baseline["resolved_study_sha256"],
        rougher["resolved_study_sha256"]
    );
    assert!(
        timestamp(baseline, "finished_at") <= timestamp(rougher, "started_at"),
        "worker intervals overlap: {baseline_timestamps:?} and {rougher_timestamps:?}",
        baseline_timestamps = baseline["timestamps"],
        rougher_timestamps = rougher["timestamps"]
    );
    let study_path = |manifest: &Value| {
        workspace
            .0
            .join(ROOT)
            .join(run_id(manifest))
            .join("study.resolved.json")
    };
    let mut baseline_study = read_json(&study_path(baseline));
    let rougher_study = read_json(&study_path(rougher));
    let manning = &mut baseline_study["numerics"]["manning"]["default"]["n"];
    let variant_n = &rougher_study["numerics"]["manning"]["default"]["n"];
    assert_eq!(manning.as_f64(), Some(0.03));
    assert_eq!(variant_n.as_f64(), Some(0.04));
    *manning = variant_n.clone();
    assert_eq!(baseline_study, rougher_study);
    let comparison = compare(&workspace, ROOT, run_id(baseline), run_id(rougher));
    assert!(
        comparison["variables"]
            .as_array()
            .unwrap()
            .iter()
            .any(|variable| { variable["max_absolute_difference"].as_f64().unwrap() > 0.0 }),
        "changing Manning roughness should change at least one stored field"
    );
    check_copied_replay(&workspace, baseline);
}

#[cfg(unix)]
fn check_worker_failure(workspace: &Workspace, runner: &Path) {
    use std::os::unix::fs::PermissionsExt;

    let isolated = workspace.0.canonicalize().unwrap().join("instrumented");
    fs::create_dir(&isolated).unwrap();
    let cli = isolated.join("hydroflow");
    link_binary(binary(), &cli);
    link_binary(runner, &isolated.join("real-runner"));
    let shim = isolated.join("hydroflow-runner");
    fs::write(
        &shim,
        r#"#!/bin/sh
exec 2>"$1/worker-$2.log"
set -eu
set -- "$1" "$2" "$1"/.campaigns/campaign-*/inputs.json
test "$#" -eq 3
test -s "$3"
study="$1/.active/$2/study.json"
if /usr/bin/grep -Eq '"n"[[:space:]]*:[[:space:]]*0\.04' "$study"; then
    echo "$2" > "$1/worker-failure"
    exit 42
fi
exec "${0%/*}/real-runner" "$1" "$2"
"#,
    )
    .unwrap();
    fs::set_permissions(shim, fs::Permissions::from_mode(0o755)).unwrap();

    let mut entries = fixture::ENTRIES.to_vec();
    entries.push(("after-failure", fixture::ENTRIES[0].1));
    fixture::write_json(
        &workspace.0.join("bundle/mixed.json"),
        &fixture::campaign(&entries),
    );
    let root = "mixed runs";
    let output = workspace.execute_with(&cli, root, &["campaign", "run", "bundle/mixed.json"]);
    let report = json_output(&output, 1);
    let rows = report_rows(&report);
    assert_eq!(rows.len(), entries.len());
    for (row, (id, study)) in rows.iter().zip(entries) {
        assert_eq!(row["id"], id);
        assert_eq!(row["study"], study);
    }
    for row in [&rows[0], &rows[2]] {
        assert_eq!(
            row["state"],
            "completed",
            "{row:?}\n{}",
            fs::read_to_string(
                workspace
                    .0
                    .join(root)
                    .join(format!("worker-{}.log", run_id(row)))
            )
            .unwrap_or_default()
        );
        check_cost(row, &archived_manifest(workspace, root, row));
    }

    let failed = &rows[1];
    let failed_manifest = archived_manifest(workspace, root, failed);
    assert_eq!(failed["state"], "failed");
    assert!(
        failed["error"]
            .as_str()
            .is_some_and(|error| !error.is_empty())
    );
    assert_eq!(failed.get("wall_time_s"), Some(&Value::Null));
    assert_eq!(failed.get("compute_cost_thread_s"), Some(&Value::Null));
    assert!(failed_manifest["timestamps"]["started_at"].is_null());
    assert_eq!(
        fs::read_to_string(workspace.0.join(root).join("worker-failure"))
            .unwrap()
            .trim(),
        run_id(failed),
    );
    let retained = compare(workspace, root, run_id(&rows[0]), run_id(&rows[2]));
    assert_no_field_difference(&retained);
}

#[cfg(unix)]
fn link_binary(from: &Path, to: &Path) {
    fs::hard_link(from, to)
        .or_else(|_| fs::copy(from, to).map(|_| ()))
        .unwrap();
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn archived_manifest(workspace: &Workspace, root: &str, row: &Value) -> Value {
    let archive = row["archive"].as_str().unwrap();
    assert_eq!(run_id(row), archive);
    let archived = read_json(&workspace.0.join(root).join(archive).join("manifest.json"));
    assert_eq!(
        archived,
        json_output(&workspace.execute(root, &["inspect", run_id(row)]), 0)
    );
    assert_eq!(archived["state"], row["state"]);
    archived
}

fn report_rows(report: &Value) -> &[Value] {
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["max_parallel"], 1);
    assert!(
        report["campaign_id"]
            .as_str()
            .unwrap()
            .starts_with("campaign-")
    );
    report["runs"].as_array().unwrap()
}

fn check_cost(row: &Value, manifest: &Value) {
    let start = timestamp(manifest, "started_at");
    let finish = timestamp(manifest, "finished_at");
    assert!(finish >= start);
    let duration = (finish - start) as f64 / 1000.0;
    let threads = manifest["resources"]["cpu_threads"].as_u64().unwrap();
    assert_eq!(threads, 2);
    // Nanosecond-to-second arithmetic can differ by one floating-point rounding.
    let actual_wall = row["wall_time_s"].as_f64().unwrap();
    let actual_cost = row["compute_cost_thread_s"].as_f64().unwrap();
    assert!((actual_wall - duration).abs() <= 1e-12, "{row:?}");
    assert!(
        (actual_cost - duration * threads as f64).abs() <= 1e-12,
        "{row:?}"
    );
}

// Convert UTC with a Gregorian calendar independently of campaign accounting.
fn timestamp(manifest: &Value, key: &str) -> i64 {
    let utc = manifest["timestamps"][key].as_str().unwrap();
    assert_eq!(utc.len(), 24, "{utc}");
    let decimal = |lo, hi| utc[lo..hi].parse::<i64>().unwrap();
    let year = decimal(0, 4);
    let month = decimal(5, 7) as usize;
    let days_before_month = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let prior = year - 1;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = 365 * prior + prior / 4 - prior / 100
        + prior / 400
        + days_before_month[month - 1]
        + i64::from(leap && month > 2)
        + decimal(8, 10)
        - 1;
    let seconds = days * 86_400 + decimal(11, 13) * 3600 + decimal(14, 16) * 60 + decimal(17, 19);
    seconds * 1000 + decimal(20, 23)
}

fn field_inventory(manifest: &Value) -> Vec<&Value> {
    let fields = manifest["artefacts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["kind"] == "field")
        .collect::<Vec<_>>();
    // One group descriptor, three array descriptors and nine frame chunks.
    assert_eq!(fields.len(), 13);
    fields
}

fn compare(workspace: &Workspace, root: &str, left: &str, right: &str) -> Value {
    let comparison = json_output(&workspace.execute(root, &["compare", left, right]), 0);
    assert_eq!(comparison["left_run_id"], left);
    assert_eq!(comparison["right_run_id"], right);
    assert_eq!(comparison["frame_count"], 3);
    assert_eq!(comparison["variables"].as_array().unwrap().len(), 3);
    comparison
}

fn assert_no_field_difference(comparison: &Value) {
    for variable in comparison["variables"].as_array().unwrap() {
        assert_eq!(variable["max_absolute_difference"].as_f64(), Some(0.0));
    }
}

fn copy_directory(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_directory(&entry.path(), &target);
        } else {
            assert!(entry.file_type().unwrap().is_file());
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn check_copied_replay(workspace: &Workspace, baseline: &Value) {
    let id = run_id(baseline);
    let root = "relocated archives";
    let copied = workspace.0.join(root).join(id);
    copy_directory(&workspace.0.join(ROOT).join(id), &copied);
    for original in ["bundle", "standalone", ROOT] {
        fs::remove_dir_all(workspace.0.join(original)).unwrap();
    }
    assert!(!workspace.0.join(INPUT).exists());

    let chunk = copied.join("fields/depth/c/0/0/0");
    let bytes = fs::read(&chunk).unwrap();
    let mut altered = bytes.clone();
    altered[0] ^= 1;
    fs::write(&chunk, altered).unwrap();
    let rejected = workspace.execute(root, &["inspect", id]);
    assert_exit(&rejected, 1);
    assert!(rejected.stdout.is_empty());
    assert!(!rejected.stderr.is_empty());
    fs::write(&chunk, bytes).unwrap();
    assert_eq!(
        json_output(&workspace.execute(root, &["inspect", id]), 0),
        *baseline
    );

    let study = format!("{root}/{id}/study.resolved.json");
    let replay = json_output(&workspace.execute(root, &["run", &study]), 0);
    assert_ne!(run_id(&replay), id);
    assert_eq!(
        replay["resolved_study_sha256"],
        baseline["resolved_study_sha256"]
    );
    assert_eq!(field_inventory(&replay), field_inventory(baseline));
    assert_no_field_difference(&compare(workspace, root, id, run_id(&replay)));
}

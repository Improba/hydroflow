use std::{fs, path::Path, process::Output};

use serde_json::{Value, json};

#[path = "scheduler_fixture.rs"]
mod scheduler_fixture;

use super::{
    RELOCATED, REPEATED, Workspace, assert_exit, assert_rejected, fixture, json_output, read_json,
};
use scheduler_fixture::Scheduler;

const DESTINATION: &str = "collected archives";

pub(super) fn check_monitor_and_cancel(workspace: &Workspace, map: &Value) {
    let batch = workspace.0.join(REPEATED);
    let scheduler = Scheduler::new(workspace, REPEATED);
    assert_refused(&scheduler.cli("status", &[]), "unsubmitted status");
    assert_refused(&scheduler.cli("cancel", &[]), "unsubmitted cancellation");
    assert!(scheduler.calls("scancel").is_empty());

    let study = batch.join("studies/rougher/source.json");
    let original = fs::read(&study).unwrap();
    let mut changed = original.clone();
    changed[0] ^= 1;
    fs::write(&study, changed).unwrap();
    assert_refused(&scheduler.cli("submit", &["--hold"]), "changed input");
    assert!(scheduler.calls("sbatch").is_empty());
    fs::write(&study, original).unwrap();

    let submission = submit(&scheduler, &batch, map, true);
    assert_refused(
        &scheduler.cli("submit", &["--hold"]),
        "duplicate submission",
    );
    assert_eq!(scheduler.calls("sbatch").len(), 1);
    let name = submission["job_name"].as_str().unwrap();
    let good = job(name, 1, "PENDING");
    scheduler.reply("scontrol.42_0", &job(name, 0, "PENDING"));
    for (reason, bad) in [
        ("foreign job name", job("foreign-array", 1, "PENDING")),
        (
            "foreign array ID",
            good.replace("ArrayJobId=42", "ArrayJobId=71"),
        ),
        ("wrong task index", job(name, 0, "PENDING")),
        ("unknown state", job(name, 1, "NO_SUCH_STATE")),
        ("missing live record", String::new()),
    ] {
        scheduler.reply("scontrol.42_1", &bad);
        assert_refused(&scheduler.cli("status", &[]), reason);
        assert_refused(&scheduler.cli("cancel", &[]), reason);
        assert!(scheduler.calls("scancel").is_empty(), "{reason}");
    }
    scheduler.reply("scontrol.42_1", &good);
    assert_states(&json_output(&scheduler.cli("status", &[])), map, "PENDING");

    let record_path = batch.join("submission/job.json");
    let original = fs::read(&record_path).unwrap();
    let mut record = read_json(&record_path);
    record["batch_directory"] = json!(workspace.0.join("foreign batch"));
    fixture::write_json(&record_path, &record);
    let query_count = scheduler.calls("scontrol").len();
    assert_refused(&scheduler.cli("cancel", &[]), "stale batch location");
    assert!(scheduler.calls("scancel").is_empty());
    assert_eq!(scheduler.calls("scontrol").len(), query_count);
    fs::write(record_path, original).unwrap();

    for index in 0..2 {
        scheduler.reply(
            &format!("scontrol.42_{index}.cancelled"),
            &job(name, index, "CANCELLED"),
        );
    }
    let cancelled = json_output(&scheduler.cli("cancel", &[]));
    assert_states(&cancelled, map, "CANCELLED");
    assert_eq!(scheduler.calls("scancel"), [vec!["42"]]);
    assert_eq!(json_output(&scheduler.cli("cancel", &[])), cancelled);
    assert_eq!(scheduler.calls("scancel"), [vec!["42"]]);
    let report = collection(&scheduler, 1);
    assert_states(&report, map, "CANCELLED");
    assert_collections(&report, ["cancelled", "cancelled"]);
}

pub(super) fn check_verified_collection(workspace: &Workspace, map: &Value) {
    let batch = workspace.0.join(RELOCATED);
    let scheduler = Scheduler::new(workspace, RELOCATED);
    let submission = submit(&scheduler, &batch, map, false);
    let name = submission["job_name"].as_str().unwrap();
    let source = batch.join("submission/runs");
    let ids = [run_id(map, 0), run_id(map, 1)];
    for id in ids {
        fs::rename(batch.join("runs").join(id), source.join(id)).unwrap();
    }
    scheduler.reply("scontrol.42_0", &job(name, 0, "RUNNING"));
    scheduler.reply("scontrol.42_1", &job(name, 1, "FAILED"));
    assert_collections(&collection(&scheduler, 1), ["pending", "failed"]);
    let destination = workspace.0.join(DESTINATION);
    for id in ids {
        assert!(
            !destination.join(id).exists(),
            "published noncompleted {id}"
        );
    }
    for index in 0..2 {
        scheduler.reply(
            &format!("scontrol.42_{index}"),
            &job(name, index, "COMPLETED"),
        );
    }

    let missing = source.join(ids[0]);
    let withheld = workspace.0.join("withheld archive");
    fs::rename(&missing, &withheld).unwrap();
    let archive = source.join(ids[1]);
    let manifest = read_json(&archive.join("manifest.json"));
    let field = &manifest["artefacts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["kind"] == "field")
        .unwrap()["path"];
    let field = archive.join(field.as_str().unwrap());
    let original = fs::read(&field).unwrap();
    let mut changed = original.clone();
    *changed.last_mut().unwrap() ^= 1;
    fs::write(&field, changed).unwrap();
    let report = collection(&scheduler, 1);
    assert_states(&report, map, "COMPLETED");
    assert_collections(&report, ["missing", "invalid"]);
    for id in ids {
        assert!(!destination.join(id).exists(), "published unverified {id}");
    }
    fs::write(field, original).unwrap();
    let second = source.join(ids[1]);
    fs::rename(&second, &missing).unwrap();
    fs::rename(&withheld, &second).unwrap();
    assert_collections(&collection(&scheduler, 1), ["invalid", "invalid"]);
    for id in ids {
        assert!(!destination.join(id).exists(), "published misbound {id}");
    }
    fs::rename(&second, &withheld).unwrap();
    fs::rename(&missing, &second).unwrap();
    fs::rename(withheld, missing).unwrap();

    let report = collection(&scheduler, 0);
    assert_states(&report, map, "COMPLETED");
    assert_collections(&report, ["verified", "verified"]);
    for (index, id) in ids.into_iter().enumerate() {
        assert_eq!(
            report["tasks"][index]["archive"],
            json!(destination.join(id))
        );
        let manifest = destination.join(id).join("manifest.json");
        assert_eq!(
            fs::read(&manifest).unwrap(),
            fs::read(source.join(id).join("manifest.json")).unwrap()
        );
        assert_eq!(
            json_output(&workspace.cli(&["--root", DESTINATION, "inspect", id])),
            read_json(&manifest)
        );
    }

    // Tamper with the already-published destination while leaving a good source.
    let published = destination.join(ids[0]).join("manifest.json");
    let before = fs::read(&published).unwrap();
    let mut changed = before.clone();
    changed[0] ^= 1;
    fs::write(&published, &changed).unwrap();
    assert_collections(&collection(&scheduler, 1), ["invalid", "verified"]);
    assert_eq!(fs::read(&published).unwrap(), changed);
    fs::write(published, before).unwrap();
    assert_collections(&collection(&scheduler, 0), ["verified", "verified"]);
}

fn submit(scheduler: &Scheduler<'_>, batch: &Path, map: &Value, hold: bool) -> Value {
    scheduler.reply("sbatch", "42\n");
    let options: &[&str] = if hold { &["--hold"] } else { &[] };
    let submission = json_output(&scheduler.cli("submit", options));
    assert_eq!(submission["schema_version"], 1);
    assert_eq!(submission["job_id"], 42);
    assert_eq!(submission["tasks"], map["tasks"]);
    let name = submission["job_name"].as_str().unwrap();
    assert!(name.starts_with("hydroflow-"));
    let calls = scheduler.calls("sbatch");
    assert_eq!(calls.len(), 1);
    for arg in [
        "--parsable".to_owned(),
        "--hold".to_owned(),
        format!("--job-name={name}"),
        format!("--chdir={}", batch.display()),
        batch.join("array.sh").to_str().unwrap().to_owned(),
    ] {
        assert!(calls[0].contains(&arg), "missing argument {arg:?}");
    }
    let calls = scheduler.calls("scontrol");
    if hold {
        assert!(calls.is_empty());
    } else {
        assert_eq!(calls, [vec!["release", "42"]]);
    }
    let record = read_json(&batch.join("submission/job.json"));
    assert_eq!(record["job_id"], 42);
    assert_eq!(record["job_name"], name);
    assert_eq!(record["tasks"], map["tasks"]);
    submission
}

fn job(name: &str, index: usize, state: &str) -> String {
    let element_job = 42 + (1 - index);
    format!(
        "JobId={element_job} ArrayJobId=42 ArrayTaskId={index} JobName={name} JobState={state}\n"
    )
}

fn assert_refused(output: &Output, context: &str) {
    assert_rejected(output, 1, context);
}

fn collection(scheduler: &Scheduler<'_>, code: i32) -> Value {
    let output = scheduler.cli("collect", &[DESTINATION]);
    assert_exit(&output, code, "archive collection");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn assert_states(report: &Value, map: &Value, state: &str) {
    assert_eq!(report["job_id"], 42);
    let tasks = report["tasks"].as_array().unwrap();
    assert_eq!(tasks.len(), 2);
    for (index, row) in tasks.iter().enumerate() {
        let task = &map["tasks"][index];
        assert_eq!(row["index"], index);
        assert_eq!(row["id"], task["id"]);
        assert_eq!(row["run_id"], task["run_id"]);
        assert_eq!(row["state"], state);
    }
}

fn assert_collections(report: &Value, expected: [&str; 2]) {
    for (row, label) in report["tasks"].as_array().unwrap().iter().zip(expected) {
        assert_eq!(row["collection"], label, "{row}");
        assert_eq!(row["archive"].is_string(), label == "verified", "{row}");
    }
}

fn run_id(map: &Value, index: usize) -> &str {
    map["tasks"][index]["run_id"].as_str().unwrap()
}

//! Scientific capability gates and control report isolation.

mod common;

use common::{READY, READY_ID, Repo};
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;

const CONTROL: &str = "validation/reports/control/smoke.json";
const NORMAL: &str = "validation/reports/smoke.json";

fn fixture() -> Repo {
    let repo = Repo::plain();
    repo.case(READY_ID, READY);
    let lock = run(&repo, &["lock"]);
    assert_eq!(lock.code, 0, "{}", lock.stderr);
    repo
}

fn cli(repo: &Repo, script: &str) {
    repo.write("test-cli", script);
    let path = repo.dir.join("test-cli");
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

fn run(repo: &Repo, args: &[&str]) -> common::Run {
    let mut command = vec!["--root", repo.dir.to_str().unwrap(), "--no-git"];
    command.extend(args);
    repo.run(&command)
}

#[test]
fn normal_run_reports_the_missing_capability_without_launching() {
    let repo = fixture();
    cli(
        &repo,
        "#!/bin/sh\n[ \"$1\" = capabilities ] || { touch unexpected-launch; exit 1; }\n\
         printf '%s\\n' '{\"capabilities\":[\"dummy\"]}'\n",
    );
    let result = run(&repo, &["run", "smoke", "--cli", "test-cli"]);
    assert_eq!(result.code, 0, "{}", result.stderr);
    let evidence: Value = serde_json::from_str(&repo.read(NORMAL)).unwrap();
    let case = &evidence["cases"][0];
    assert_eq!(case["verdict"], "skipped");
    assert_eq!(case["missing_capabilities"], serde_json::json!(["swe-2d"]));
    assert_eq!(case["metrics"], serde_json::json!([]));
    assert_eq!(case["duration_s"], Value::Null);
    assert_eq!(evidence["scientific_evidence"], false);
    assert!(!repo.dir.join("unexpected-launch").exists());
    assert!(!repo.dir.join(CONTROL).exists());
}

#[test]
fn a_control_without_an_archive_cannot_report_successful_rejection() {
    let repo = fixture();
    cli(
        &repo,
        r#"#!/bin/sh
if [ "$1" = capabilities ]; then
    printf '%s\n' '{"capabilities":["dummy"]}'
else
    printf '%s\n' '{"run_id":"missing-run","state":"completed","exit_code":0}'
fi
"#,
    );
    repo.write(NORMAL, "existing scientific report\n");
    let result = run(&repo, &["control-smoke", "--cli", "test-cli"]);
    assert_eq!(result.code, 2, "{}", result.stderr);
    let report: Value = serde_json::from_str(&repo.read(CONTROL)).unwrap();
    let case = &report["cases"][0];
    assert_eq!(case["verdict"], "execution-error");
    assert!(case["reason"].as_str().unwrap().contains("manifest.json"));
    assert_eq!(report["scientific_evidence"], false);
    assert_eq!(repo.read(NORMAL), "existing scientific report\n");
}

#[test]
fn scientific_run_requires_a_valid_capability_response() {
    let repo = fixture();
    cli(
        &repo,
        "#!/bin/sh\nprintf '%s\\n' '{\"capabilities\":[\"dummy\",\"dummy\"]}'\n",
    );
    let result = run(&repo, &["run", "smoke", "--cli", "test-cli"]);
    assert_eq!(result.code, 2, "{}", result.stderr);
    assert!(result.stderr.contains("declared more than once"));
    assert!(!repo.dir.join(NORMAL).exists());
}

#[test]
fn a_declared_capability_requires_a_scientific_adapter() {
    let repo = fixture();
    cli(
        &repo,
        "#!/bin/sh\n[ \"$1\" = capabilities ] || exit 1\n\
         printf '%s\\n' '{\"capabilities\":[\"swe-2d\"]}'\n",
    );
    let result = run(&repo, &["run", "smoke", "--cli", "test-cli"]);
    assert_eq!(result.code, 0, "{}", result.stderr);
    let evidence: Value = serde_json::from_str(&repo.read(NORMAL)).unwrap();
    let case = &evidence["cases"][0];
    assert_eq!(case["verdict"], "skipped");
    assert_eq!(case["missing_capabilities"], serde_json::json!([]));
    assert!(case["reason"].as_str().unwrap().contains("no scientific"));
}

#[test]
fn a_broken_lock_cannot_signal_completed_negative_controls() {
    let repo = fixture();
    repo.write("validation/cases.lock", "broken lock\n");
    let result = run(&repo, &["control-smoke", "--cli", "test-cli"]);
    assert_eq!(result.code, 2, "{}", result.stderr);
    assert!(!repo.dir.join(CONTROL).exists());
}

#[test]
fn an_incomplete_wet_trace_fails_the_scientific_command() {
    let repo = Repo::plain();
    let id = "a01-lac-au-repos-immerge";
    repo.case(
        id,
        include_str!("../../validation/cases/a01-lac-au-repos-immerge/case.toml"),
    );
    repo.write("docs/science/models/shallow-water-2d.md", "# Wet solver\n");
    let lock = run(&repo, &["lock"]);
    assert_eq!(lock.code, 0, "{}", lock.stderr);
    cli(
        &repo,
        r#"#!/bin/sh
if [ "$1" = capabilities ]; then
    printf '%s\n' '{"capabilities":["dummy","swe-2d","bc-wall"]}'
elif [ "$1" = verify-2d ] && [ -f "$2" ] && mkdir "$3"; then
    printf 'partial record' > "$3/trace.bin"
    printf '%s\n' '{"steps":200,"elapsed_s":12.5}'
else
    exit 1
fi
"#,
    );
    let result = run(&repo, &["run", "smoke", "--cli", "test-cli"]);
    assert_eq!(result.code, 2, "{}", result.stderr);
    let evidence: Value = serde_json::from_str(&repo.read(NORMAL)).unwrap();
    let case = &evidence["cases"][0];
    assert_eq!(case["verdict"], "execution-error");
    assert!(
        case["reason"]
            .as_str()
            .unwrap()
            .contains("complete trace record for step 0"),
        "{case}"
    );
    assert_eq!(case["metrics"], serde_json::json!([]));
    assert_eq!(evidence["scientific_evidence"], false);
}

#[test]
fn l08_explains_the_missing_worker_count_control() {
    let repo = Repo::plain();
    let id = "l08-identite-fils";
    repo.case(
        id,
        include_str!("../../validation/cases/l08-identite-fils/case.toml"),
    );
    repo.write(
        "docs/science/models/shallow-water-2d.md",
        "# Shallow water\n",
    );
    let lock = run(&repo, &["lock"]);
    assert_eq!(lock.code, 0, "{}", lock.stderr);
    cli(
        &repo,
        r#"#!/bin/sh
[ "$1" = capabilities ] || { touch unexpected-launch; exit 1; }
printf '%s\n' '{"capabilities":["dummy","swe-2d","wet-dry","bc-wall"]}'
"#,
    );
    let result = run(&repo, &["run", "rapide", "--cli", "test-cli"]);
    assert_eq!(result.code, 0, "{}", result.stderr);
    let report: Value = serde_json::from_str(&repo.read("validation/reports/rapide.json")).unwrap();
    let case = &report["cases"][0];
    assert_eq!(case["verdict"], "skipped");
    assert_eq!(
        case["missing_capabilities"],
        serde_json::json!(["worker-count"])
    );
    assert!(case["reason"].as_str().unwrap().contains("D1-7"));
    assert!(!repo.dir.join("unexpected-launch").exists());
}

#[test]
fn incomplete_l07_draw_reports_replay_identity_and_no_volume_verdict() {
    let repo = Repo::plain();
    let id = "l07-robustesse";
    repo.case(
        id,
        include_str!("../../validation/cases/l07-robustesse/case.toml"),
    );
    repo.write(
        "docs/science/models/shallow-water-2d.md",
        "# Shallow water\n",
    );
    let lock = run(&repo, &["lock"]);
    assert_eq!(lock.code, 0, "{}", lock.stderr);
    cli(
        &repo,
        r#"#!/bin/sh
if [ "$1" = capabilities ]; then
    printf '%s\n' '{"capabilities":["swe-2d","wet-dry","manning","bc-wall"]}'
elif [ "$1" = verify-2d ] && [ -f "$2" ] && mkdir "$3"; then
    printf 'partial record' > "$3/trace.bin"
    printf '%s\n' '{"steps":2000,"elapsed_s":12.5}'
else
    exit 1
fi
"#,
    );
    let result = run(
        &repo,
        &["run", "standard", "--case", id, "--cli", "test-cli"],
    );
    assert_eq!(result.code, 2, "{}", result.stderr);
    let path = "validation/reports/partial/standard--l07-robustesse.json";
    let report: Value = serde_json::from_str(&repo.read(path)).unwrap();
    let case = &report["cases"][0];
    let replay = &case["input_replay"];
    assert_eq!(replay["seed"], 20261229);
    assert_eq!(replay["draws"], 200);
    assert_eq!(replay["generator"], "lcg32-grid-v1");
    assert_eq!(
        replay["corpus_sha256"],
        "44ba396a8b4cf620345d27b7fda898750779767cf5adcffe47e53c9061e9a52e"
    );
    assert_eq!(case["verdict"], "execution-error");
    assert_eq!(case["metrics"], serde_json::json!([]));
    assert_eq!(case["runs"], serde_json::json!([]));
    assert_eq!(report["scientific_evidence"], false);
    let reason = case["reason"].as_str().unwrap();
    for text in [
        "seed 20261229 draw 0",
        "input SHA-256 655c15179d882baa1da0374594de2da91a6c951612a76e2e15dd5f735961403e",
        replay["case_sha256"].as_str().unwrap(),
        "complete trace record for step 0",
    ] {
        assert!(reason.contains(text), "{reason}");
    }
}

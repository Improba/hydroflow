use super::{Workspace, fixture};
use serde_json::{Value, json};
use std::fs;

pub(super) fn reject_before_dispatch(workspace: &Workspace) {
    let bundle = workspace.0.join("bundle");
    let entry = fixture::ENTRIES[0];
    let valid = fixture::campaign(&fixture::ENTRIES);
    let bad_value = |key: &str, value: Value| {
        let mut bad = valid.clone();
        bad[key] = value;
        bad
    };
    let with_study = |study: &str| fixture::campaign(&[entry, ("second", study)]);
    let outside = workspace.0.join("outside.json");
    fs::copy(bundle.join(entry.1), &outside).unwrap();
    fs::write(
        bundle.join("duplicate-study.json"),
        fs::read_to_string(bundle.join(entry.1)).unwrap().replacen(
            "\"schema_version\":1",
            "\"schema_version\":1, \"schema_version\":1",
            1,
        ),
    )
    .unwrap();
    let cases = [
        ("invalid UTF-8", b"\xff".to_vec()),
        ("invalid JSON", b"{".to_vec()),
        (
            "duplicate campaign key",
            valid
                .to_string()
                .replacen(
                    "\"max_parallel\":1",
                    "\"max_parallel\":1,\"max_parallel\":1",
                    1,
                )
                .into_bytes(),
        ),
        (
            "duplicate run key",
            valid
                .to_string()
                .replacen(
                    "\"id\":\"rougher\"",
                    "\"id\":\"first\",\"id\":\"rougher\"",
                    1,
                )
                .into_bytes(),
        ),
        (
            "unsupported version",
            bad_value("schema_version", json!(2))
                .to_string()
                .into_bytes(),
        ),
        (
            "zero cap",
            bad_value("max_parallel", json!(0)).to_string().into_bytes(),
        ),
        (
            "fractional cap",
            bad_value("max_parallel", json!(1.5))
                .to_string()
                .into_bytes(),
        ),
        (
            "empty runs",
            bad_value("runs", json!([])).to_string().into_bytes(),
        ),
        (
            "unknown member",
            bad_value("typo", json!(1)).to_string().into_bytes(),
        ),
        (
            "unsafe run ID",
            fixture::campaign(&[entry, ("../escape", entry.1)])
                .to_string()
                .into_bytes(),
        ),
        (
            "duplicate run ID",
            fixture::campaign(&[entry, (entry.0, fixture::ENTRIES[1].1)])
                .to_string()
                .into_bytes(),
        ),
        (
            "missing study",
            with_study("missing.json").to_string().into_bytes(),
        ),
        (
            "invalid study",
            with_study("duplicate-study.json").to_string().into_bytes(),
        ),
        (
            "escape by parent",
            with_study("../outside.json").to_string().into_bytes(),
        ),
        (
            "absolute study",
            with_study(outside.canonicalize().unwrap().to_str().unwrap())
                .to_string()
                .into_bytes(),
        ),
    ];
    for (label, bytes) in cases {
        reject_campaign(workspace, label, bytes);
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("../outside.json", bundle.join("escape.json")).unwrap();
        reject_campaign(
            workspace,
            "escape by symlink",
            with_study("escape.json").to_string(),
        );
        std::os::unix::fs::symlink("..", bundle.join("outside-directory")).unwrap();
        reject_campaign(
            workspace,
            "escape by symlinked directory",
            with_study("outside-directory/outside.json").to_string(),
        );
    }
}

fn reject_campaign(workspace: &Workspace, label: &str, bytes: impl AsRef<[u8]>) {
    fs::write(workspace.0.join("bundle/rejected.json"), bytes).unwrap();
    let root = "rejected runs";
    let output = workspace.execute(root, &["campaign", "run", "bundle/rejected.json"]);
    assert_eq!(
        output.status.code(),
        Some(3),
        "{label}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty(), "{label}");
    assert!(!output.stderr.is_empty(), "{label}");
    assert!(
        !workspace.0.join(root).exists(),
        "{label} created a run root"
    );
}

use std::{fs, os::unix::fs::symlink, path::PathBuf, thread};

use serde_json::json;

use super::*;
use crate::decode_json;

struct TestRoot(PathBuf);

impl TestRoot {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("hydroflow-activity-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn app(&self) -> Application {
        Application::new(&self.0, Path::new("unused-test-worker")).unwrap()
    }

    fn log(&self, study: &Sha256) -> PathBuf {
        self.0
            .join(DIRECTORY)
            .join(format!("{}.jsonl", study.as_str()))
    }
}

impl Drop for TestRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn input(study: &Sha256, cursor: u64) -> ActivityInput {
    ActivityInput {
        study_sha256: study.clone(),
        cursor: Some(SafeUint::new(cursor).unwrap()),
    }
}

fn append(app: &Application, study: &Sha256) -> Result<()> {
    app.record_activity(study, ActivityTool::Validate, None, ActivityOutcome::Ok)
}

#[test]
fn concurrent_writers_preserve_every_entry_and_read_pages() {
    let root = TestRoot::new("writers");
    let study = Sha256::new(&"a".repeat(64)).unwrap();
    let app = root.app();
    assert!(
        app.study_activity(input(&study, 0))
            .unwrap()
            .entries
            .is_empty()
    );
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                let other = root.app();
                for _ in 0..20 {
                    append(&other, &study).unwrap();
                }
            });
        }
    });
    let first = app.study_activity(input(&study, 0)).unwrap();
    let cursor = first.next_cursor.unwrap().get();
    let second = app.study_activity(input(&study, cursor)).unwrap();
    assert_eq!(first.entries.len(), PAGE_SIZE);
    assert_eq!(second.entries.len(), 80 - PAGE_SIZE);
    assert!(second.next_cursor.is_none());
    assert!(app.study_activity(input(&study, cursor + 1)).is_err());
    assert!(app.study_activity(input(&study, cursor * 2)).is_err());
    let empty = Sha256::new(&"b".repeat(64)).unwrap();
    assert!(app.study_activity(input(&empty, cursor)).is_err());
}

#[test]
fn rejects_symlink_directories_symlink_files_and_shared_inodes() {
    let root = TestRoot::new("links");
    let other = TestRoot::new("link-target");
    let a = Sha256::new(&"a".repeat(64)).unwrap();
    let b = Sha256::new(&"b".repeat(64)).unwrap();
    let app = root.app();
    append(&other.app(), &a).unwrap();
    let target = other.log(&a);
    let bytes = fs::read(&target).unwrap();
    let directory = root.0.join(DIRECTORY);
    symlink(other.0.join(DIRECTORY), &directory).unwrap();
    assert!(app.study_activity(input(&a, 0)).is_err());
    assert!(append(&app, &a).is_err());
    fs::remove_file(&directory).unwrap();
    fs::create_dir(&directory).unwrap();
    symlink(&target, root.log(&a)).unwrap();
    assert!(app.study_activity(input(&a, 0)).is_err());
    assert!(append(&app, &a).is_err());
    fs::hard_link(&target, root.log(&b)).unwrap();
    assert!(app.study_activity(input(&b, 0)).is_err());
    assert!(append(&app, &b).is_err());
    assert_eq!(fs::read(&target).unwrap(), bytes);
}

#[test]
fn rejects_malformed_records_and_read_inputs() {
    let root = TestRoot::new("bad-records");
    let app = root.app();
    let a = Sha256::new(&"a".repeat(64)).unwrap();
    let b = Sha256::new(&"b".repeat(64)).unwrap();
    append(&app, &a).unwrap();
    let bytes = fs::read(root.log(&a)).unwrap();
    fs::write(root.log(&b), &bytes).unwrap();
    assert!(app.study_activity(input(&b, 0)).is_err(), "digest mismatch");

    let log = root.log(&a);
    let mut unexpected: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    unexpected["raw_body"] = json!("private value");
    fs::write(&log, format!("{unexpected}\n")).unwrap();
    assert!(
        app.study_activity(input(&a, 0)).is_err(),
        "unexpected field"
    );
    fs::write(&log, format!("{}\n", " ".repeat(LINE_LIMIT))).unwrap();
    assert!(
        app.study_activity(input(&a, 0)).is_err(),
        "oversized record"
    );
    fs::write(&log, &bytes[..bytes.len() - 1]).unwrap();
    assert!(app.study_activity(input(&a, 0)).is_err(), "partial record");
    assert!(append(&app, &a).is_err(), "partial tail blocks append");
    for cursor in [json!(null), json!(1.0), json!(-1), json!("1")] {
        let request = json!({"study_sha256":a,"cursor":cursor});
        assert!(decode_json::<ActivityInput>(request.to_string().as_bytes()).is_err());
    }
    assert!(decode_json::<ActivityInput>(br#"{"study_sha256":"../../outside"}"#).is_err());
}

#[test]
fn run_attribution_rejects_malformed_manifests_and_mismatched_study_bytes() {
    let root = TestRoot::new("run-attribution");
    let app = root.app();
    let study = crate::validate_study(include_bytes!(
        "../../../hydroflow-model/examples/dummy.json"
    ))
    .unwrap();
    let resolved = hydroflow_store::resolved_study_bytes(&study).unwrap();
    let digest = crate::resolved_study_sha256(&study).unwrap();
    let directory = root.0.join("dummy-run-01");
    fs::create_dir(&directory).unwrap();
    let manifest = directory.join("manifest.json");
    let study_path = directory.join("study.resolved.json");
    fs::write(&study_path, &resolved).unwrap();
    let arguments = json!({"run_id":"dummy-run-01"});
    let lookup = || activity_studies(&app, ActivityTool::Cancel, &arguments, None);

    let minimum =
        json!({"schema_version":1, "run_id":"dummy-run-01", "resolved_study_sha256":digest});
    fs::write(&manifest, minimum.to_string()).unwrap();
    assert!(lookup().studies.is_empty());
    assert!(lookup().storage_error.is_none());

    let mut full: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../hydroflow-model/examples/manifest.json"
    ))
    .unwrap();
    full["resolved_study_sha256"] = json!(digest);
    full["artefacts"].as_array_mut().unwrap().push(json!({
        "path":"study.resolved.json", "kind":"other", "size_bytes":resolved.len(), "sha256":digest,
    }));
    full["exit_code"] = json!(1);
    fs::write(&manifest, full.to_string()).unwrap();
    assert!(lookup().studies.is_empty(), "invalid lifecycle");
    full["exit_code"] = json!(0);
    fs::write(&manifest, full.to_string()).unwrap();
    assert_eq!(lookup().studies.into_iter().collect::<Vec<_>>(), [digest]);
    fs::write(study_path, b"{}\n").unwrap();
    assert!(lookup().studies.is_empty(), "mismatched study bytes");
}

#[test]
fn campaign_attribution_requires_a_consistent_snapshot() {
    use sha2::{Digest, Sha256 as Hasher};

    let root = TestRoot::new("campaign-attribution");
    let app = root.app();
    let directory = root.0.join(".campaigns/campaign-01");
    let entry = directory.join("studies/base");
    fs::create_dir_all(&entry).unwrap();
    let original = include_bytes!("../../../hydroflow-model/examples/dummy.json");
    let resolved =
        hydroflow_store::resolved_study_bytes(&crate::validate_study(original).unwrap()).unwrap();
    let digest = |bytes: &[u8]| Sha256::new(&format!("{:x}", Hasher::digest(bytes))).unwrap();
    fs::write(entry.join("source.json"), original).unwrap();
    fs::write(entry.join("study.resolved.json"), &resolved).unwrap();
    let campaign =
        json!({"schema_version":1, "max_parallel":1, "runs":[{"id":"base", "study":"base.json"}]})
            .to_string();
    fs::write(directory.join("campaign.json"), &campaign).unwrap();
    let inventory = directory.join("inputs.json");
    let arguments = json!({"campaign_id":"campaign-01"});
    let lookup = || activity_studies(&app, ActivityTool::CampaignResult, &arguments, None);

    let minimum = json!({"schema_version":1, "runs":[{"resolved_study_sha256":digest(&resolved)}]});
    fs::write(&inventory, minimum.to_string()).unwrap();
    assert!(lookup().studies.is_empty());
    assert!(lookup().storage_error.is_none());

    let mut complete = json!({"schema_version":1, "campaign_sha256":digest(campaign.as_bytes()),
        "runs":[{"id":"base", "study":"nonmatching.json", "original_sha256":digest(original),
                 "resolved_study_sha256":digest(&resolved)}]});
    fs::write(&inventory, complete.to_string()).unwrap();
    assert!(lookup().studies.is_empty(), "different study path");
    complete["runs"][0]["study"] = json!("base.json");
    fs::write(&inventory, complete.to_string()).unwrap();
    assert_eq!(
        lookup().studies.into_iter().collect::<Vec<_>>(),
        [digest(&resolved)]
    );
    fs::write(entry.join("source.json"), b"{}\n").unwrap();
    assert!(lookup().studies.is_empty(), "mismatched source bytes");
}

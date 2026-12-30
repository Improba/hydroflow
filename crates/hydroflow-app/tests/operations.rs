use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use hydroflow_app::{
    Application, Error, LaunchPolicy, SYNTHETIC_LABEL,
    model::{
        manifest::{RunId, RunState},
        study::Model,
    },
    model_label,
    operations::{Operation, list_response},
};
use serde_json::{Value, json};

const DUMMY: &str = include_str!("../../hydroflow-model/examples/dummy.json");
const HYDRAULIC: &[u8] = include_bytes!("../../hydroflow-model/examples/hydraulic.json");
const WORKER: &str = env!("CARGO_BIN_EXE_hydroflow-runner");

struct TestRoot(PathBuf);

impl TestRoot {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("hydroflow-api-{}-{id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create test directory {}: {error}", path.display()),
            }
        }
    }

    fn app(&self) -> Application {
        Application::new(&self.0, Path::new(WORKER)).unwrap()
    }
}

impl Drop for TestRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn dispatch_retains_duplicate_and_integer_token_checks() {
    let root = TestRoot::new();
    let app = root.app();
    for operation in [Operation::Validate, Operation::Launch] {
        for (replacement, expected) in [
            (r#""rows": 42.0"#, "floating point"),
            (r#""rows": 3, "r\u006fws": 3"#, "duplicate key"),
        ] {
            let study = DUMMY.replacen(r#""rows": 3"#, replacement, 1);
            let error = operation
                .invoke(&app, study.as_bytes(), LaunchPolicy::Fresh)
                .unwrap_err();
            assert!(matches!(error, Error::Invalid(_)));
            assert!(error.to_string().contains(expected), "{error}");
        }
    }
    assert!(app.list().unwrap().is_empty());

    for invalid in [
        "[]",
        r#"["queued"]"#,
        r#"{"state":null}"#,
        r#"{"state":"unknown"}"#,
        r#"{"other":1}"#,
        r#"{"state":"running","st\u0061te":"running"}"#,
    ] {
        assert!(matches!(
            list_response(&[], invalid.as_bytes()),
            Err(Error::Invalid(_))
        ));
    }
    assert_eq!(list_response(&[], b"{}").unwrap()["runs"], json!([]));
    assert_eq!(
        list_response(&[], br#"{"state":"queued"}"#).unwrap()["runs"],
        json!([])
    );

    for operation in [Operation::Events, Operation::Field] {
        assert!(matches!(
            operation.invoke(&app, b"{}", LaunchPolicy::Fresh),
            Err(Error::Invalid(_))
        ));
    }
}

#[test]
fn dispatched_run_shares_digest_and_reports_bounded_summaries() {
    let root = TestRoot::new();
    let app = root.app();
    let invoke = |operation: Operation, input: &[u8]| {
        operation.invoke(&app, input, LaunchPolicy::Reuse).unwrap()
    };

    let validated = invoke(Operation::Validate, DUMMY.as_bytes());
    let launched = invoke(Operation::Launch, DUMMY.as_bytes());
    let id = RunId::new(launched["run_id"].as_str().unwrap()).unwrap();
    let manifest = app.wait(&id, Duration::from_secs(10)).unwrap();
    assert_eq!(manifest.state, RunState::Completed);
    assert_eq!(launched, invoke(Operation::Launch, DUMMY.as_bytes()));
    assert_eq!(validated["label"], SYNTHETIC_LABEL);
    assert_eq!(launched["label"], SYNTHETIC_LABEL);
    assert_eq!(
        launched["resolved_study_sha256"],
        validated["resolved_study_sha256"]
    );
    assert_eq!(
        launched["resolved_study_sha256"],
        manifest.resolved_study_sha256.as_str()
    );

    let input = json!({"run_id": id}).to_string();
    let inspection = invoke(Operation::Inspect, input.as_bytes());
    assert_eq!(inspection["label"], SYNTHETIC_LABEL);
    assert_eq!(
        inspection["manifest"],
        serde_json::to_value(&manifest).unwrap()
    );
    assert!(
        inspection["manifest"]["artefacts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| {
                entry["kind"] == "field" && entry["sha256"].as_str().unwrap().len() == 64
            })
    );

    let monitor = invoke(Operation::Monitor, input.as_bytes());
    assert_eq!(
        monitor,
        json!({
            "label": SYNTHETIC_LABEL,
            "run_id": id,
            "state": "completed",
            "step": 4,
            "total_steps": 4,
            "elapsed_s": 4,
            "warning": manifest.warnings[0],
        })
    );
    assert!(matches!(
        Operation::Cancel.invoke(&app, input.as_bytes(), LaunchPolicy::Fresh),
        Err(Error::Conflict(_))
    ));

    let listed = invoke(Operation::List, b"{}");
    assert_eq!(listed, invoke(Operation::List, br#"{"state":"completed"}"#));
    assert_eq!(
        listed,
        list_response(std::slice::from_ref(&manifest), b"{}").unwrap()
    );
    assert_eq!(
        listed,
        json!({
            "label": SYNTHETIC_LABEL,
            "runs": [{
                "run_id": id,
                "model": "dummy",
                "state": "completed",
                "queued_at": manifest.timestamps.queued_at,
                "resolved_study_sha256": manifest.resolved_study_sha256,
            }],
        })
    );
    assert_eq!(
        invoke(Operation::List, br#"{"state":"running"}"#)["runs"],
        json!([])
    );

    let input = json!({"left_run_id": id, "right_run_id": id}).to_string();
    let compared = invoke(Operation::Compare, input.as_bytes());
    assert_eq!(compared["label"], SYNTHETIC_LABEL);
    let variables = compared["comparison"]["variables"].as_array().unwrap();
    assert_eq!(variables.len(), 3);
    assert!(
        variables
            .iter()
            .all(|variable| variable["max_absolute_difference"] == 0.0)
    );
}

#[test]
fn hydraulic_run_uses_the_same_operations_and_keeps_its_label() {
    let root = TestRoot::new();
    let app = root.app();
    let invoke = |operation: Operation, input: &[u8]| {
        operation.invoke(&app, input, LaunchPolicy::Reuse).unwrap()
    };
    let label = model_label(Model::Swe2d);
    assert_ne!(label, SYNTHETIC_LABEL);
    assert!(label.contains("research"));

    let validated = invoke(Operation::Validate, HYDRAULIC);
    let launched = invoke(Operation::Launch, HYDRAULIC);
    let id = RunId::new(launched["run_id"].as_str().unwrap()).unwrap();
    let result = app.wait(&id, Duration::from_secs(10)).unwrap();
    assert_eq!(result.state, RunState::Completed);
    assert_eq!(result.model, Model::Swe2d);
    assert_eq!(launched, invoke(Operation::Launch, HYDRAULIC));
    for response in [&validated, &launched] {
        assert_eq!(response["label"], label);
        assert_eq!(
            response["resolved_study_sha256"],
            result.resolved_study_sha256.as_str()
        );
    }

    let input = json!({"run_id": id}).to_string();
    let inspected = invoke(Operation::Inspect, input.as_bytes());
    assert_eq!(inspected["label"], label);
    assert_eq!(inspected["manifest"], json!(result));
    let monitored = invoke(Operation::Monitor, input.as_bytes());
    assert_eq!(monitored["label"], label);
    assert_eq!(monitored["state"], "completed");
    let list = invoke(Operation::List, b"{}");
    assert_eq!(list["label"], label);
    assert_eq!(list["runs"][0]["model"], "swe_2d");
    let input = json!({"left_run_id": id, "right_run_id": id}).to_string();
    let compared = invoke(Operation::Compare, input.as_bytes());
    assert_eq!(compared["label"], label);
    assert_eq!(compared["comparison"]["frame_count"], 3);
}

#[test]
fn operation_schemas_are_standalone_and_list_state_is_optional_nonnullable() {
    let mut names = BTreeSet::new();
    let mut routes = BTreeSet::new();
    for operation in Operation::ALL {
        assert!(names.insert(operation.name()));
        assert!(routes.insert((operation.method(), operation.path())));
        for schema in [operation.input_schema(), operation.output_schema()] {
            assert_eq!(
                schema["$schema"],
                "https://json-schema.org/draft/2020-12/schema"
            );
            check_references(&schema, &schema);
        }
    }

    let schema = Operation::List.input_schema();
    assert_eq!(schema["additionalProperties"], false);
    assert!(schema.get("required").is_none());
    let state = &schema["properties"]["state"];
    assert!(state.get("default").is_none(), "{state}");
    let state = match state.get("$ref").and_then(Value::as_str) {
        Some(reference) => schema
            .pointer(reference.strip_prefix('#').unwrap())
            .unwrap(),
        None => state,
    };
    assert_eq!(state["type"], "string");
    assert_eq!(
        state["enum"],
        json!([
            "queued",
            "running",
            "completed",
            "failed",
            "cancelled",
            "interrupted"
        ])
    );
    assert_eq!(Operation::Field.output_schema()["format"], "binary");
    for operation in [Operation::Validate, Operation::Launch] {
        let schema = operation.input_schema();
        let models = schema["$defs"]["Model"]["oneOf"].as_array().unwrap();
        assert_eq!(models.len(), 2);
        assert_eq!(models[0]["const"], "dummy");
        assert_eq!(models[1]["const"], "swe_2d");
    }
}

fn check_references(root: &Value, schema: &Value) {
    match schema {
        Value::Object(object) => {
            if let Some(reference) = object.get("$ref").and_then(Value::as_str) {
                assert!(reference.starts_with("#/$defs/"), "{reference}");
                assert!(
                    root.pointer(reference.strip_prefix('#').unwrap()).is_some(),
                    "{reference}"
                );
            }
            for value in object.values() {
                check_references(root, value);
            }
        }
        Value::Array(values) => {
            for value in values {
                check_references(root, value);
            }
        }
        _ => (),
    }
}

use super::*;
use hydroflow_model::manifest::ExecutionTarget;

#[test]
fn explicit_and_implicit_cpu_use_the_same_study_digest() {
    let root = TestRoot::new();
    let server = root.start();
    let validated = server.post(VALIDATE, STUDY).json(200);
    let mut ids = Vec::new();
    for path in [RUNS, "/api/v1/runs?target=cpu"] {
        let launched = server.post(path, STUDY).json(202);
        assert_keys(&launched, &["label", "resolved_study_sha256", "run_id"]);
        assert_eq!(
            launched["resolved_study_sha256"],
            validated["resolved_study_sha256"]
        );
        let id = launched["run_id"].as_str().unwrap();
        let run_path = format!("{RUNS}/{id}");
        assert_terminal_events(server.get(&format!("{run_path}/events")));
        let inspected = server.get(&run_path).json(200);
        let manifest: RunManifest = serde_json::from_value(inspected["manifest"].clone()).unwrap();
        manifest.validate().unwrap();
        assert_eq!(manifest.state, RunState::Completed);
        assert_eq!(manifest.engine.execution, ExecutionTarget::Cpu {});
        assert_eq!(
            manifest.resolved_study_sha256.as_str(),
            launched["resolved_study_sha256"].as_str().unwrap()
        );
        ids.push(manifest.run_id);
    }
    assert_ne!(ids[0], ids[1]);
}

#[test]
fn rejects_unknown_invalid_and_repeated_target_queries() {
    let root = TestRoot::new();
    let server = root.start();
    for query in [
        "target",
        "target=",
        "target=gpu",
        "target=CPU",
        "backend=cuda",
        "target=cpu&other=x",
        "target=cpu&target=cuda",
        "target=cpu&target=cpu",
        "target=cpu%26target=cuda",
    ] {
        let error = server.post(&format!("{RUNS}?{query}"), STUDY).json(400);
        assert_keys(&error, &["message"]);
        assert!(
            error["message"]
                .as_str()
                .unwrap()
                .contains("target=cpu or target=cuda")
        );
    }
    assert_eq!(server.post(LIST, "{}").json(200)["runs"], json!([]));
}

#[test]
fn rejects_absent_cuda_runner_before_creating_a_run() {
    let binaries = TestRoot::new();
    let program = Path::new(env!("CARGO_BIN_EXE_hydroflow-server"));
    let isolated = binaries.0.join(program.file_name().unwrap());
    fs::hard_link(program, &isolated)
        .or_else(|_| fs::copy(program, &isolated).map(|_| ()))
        .unwrap();
    let root = TestRoot::new();
    let server = root.start_program(&isolated, None);
    let error = server.post("/api/v1/runs?target=cuda", HYDRAULIC).json(400);
    assert_keys(&error, &["message"]);
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("Install hydroflow-cuda-runner")
    );
    assert_eq!(server.post(LIST, "{}").json(200)["runs"], json!([]));
    assert!(
        fs::read_dir(root.0.join(".active"))
            .unwrap()
            .next()
            .is_none()
    );
}

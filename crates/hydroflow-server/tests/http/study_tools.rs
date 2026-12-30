use super::*;

#[test]
fn estimates_variants_and_downloads_verified_exports() {
    let root = TestRoot::new();
    let server = root.start();
    let study: Value = serde_json::from_str(STUDY).unwrap();
    let estimate = server.post("/api/v1/studies/estimate", STUDY).json(200);
    let original = server.post(VALIDATE, STUDY).json(200);
    assert_eq!(
        estimate["resolved_study_sha256"],
        original["resolved_study_sha256"]
    );
    assert_eq!(estimate["cells"], 12);
    let variant = server
        .post(
            "/api/v1/studies/variant",
            &json!({"study": study, "name": "Alternative"}).to_string(),
        )
        .json(200);
    let mut expected = study;
    expected["name"] = json!("Alternative");
    assert_eq!(variant, expected);
    assert_eq!(server.post(LIST, "{}").json(200)["runs"], json!([]));

    let manifest = launch_and_inspect(&server, &variant.to_string());
    let id = manifest.run_id.as_str();
    server
        .post(
            "/api/v1/exports",
            &json!({"run_id": id, "kind": "series", "path":"/tmp/test"}).to_string(),
        )
        .assert_status(400);
    for (kind, content_type) in [
        ("series", "text/csv; charset=utf-8"),
        ("fields", "application/zip"),
        ("study", "application/zip"),
    ] {
        let reference = server
            .post(
                "/api/v1/exports",
                &json!({"run_id": id, "kind": kind}).to_string(),
            )
            .json(200);
        let artifact = &reference["artifact"];
        assert_eq!(artifact["quality"], "complete");
        let download_path = reference["download_path"].as_str().unwrap();
        let response = server.get(download_path);
        response.assert_status(200);
        assert_eq!(response.header("content-type"), Some(content_type));
        assert_eq!(
            response.header("hydroflow-result-quality"),
            Some("complete")
        );
        assert_eq!(artifact["size_bytes"], response.body.len());
        assert_eq!(
            artifact["sha256"],
            format!("{:x}", Sha256::digest(&response.body))
        );
        if kind == "series" {
            let payload = root
                .0
                .join(".exports")
                .join(id)
                .join(artifact["sha256"].as_str().unwrap())
                .join("payload");
            let mut corrupted = response.body;
            corrupted[0] ^= 1;
            fs::write(payload, corrupted).unwrap();
            server.get(download_path).assert_status(409);
        }
    }

    server
        .get(&format!("{RUNS}/{id}/exports/{}", "0".repeat(64)))
        .assert_status(404);
    server
        .get(&format!("{RUNS}/{id}/exports/not-a-digest"))
        .assert_status(400);
}

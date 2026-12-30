use super::*;

fn invoke(server: &Server, name: &str, arguments: &str) -> Response {
    let request = format!(
        r#"{{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{{"name":"{name}","arguments":{arguments}}}}}"#
    );
    server.request(
        "POST",
        "/mcp",
        &[
            ("Content-Type", "application/json"),
            ("Accept", "application/json, text/event-stream"),
            ("MCP-Protocol-Version", "2025-11-25"),
        ],
        &request,
    )
}

#[test]
fn mcp_requests_preserve_key_uniqueness_and_number_tokens() {
    let root = TestRoot::new();
    let server = root.start();
    let duplicate = STUDY.replace("\"columns\": 4", "\"columns\": 4, \"columns\": 4");
    let integer = STUDY.replace("\"duration_s\": 4", "\"duration_s\": 42");
    let float = STUDY.replace("\"duration_s\": 4", "\"duration_s\": 42.0");
    let rejected = invoke(&server, "validate", &duplicate).json(400);
    assert_eq!(rejected["id"], 9);
    assert_eq!(rejected["error"]["code"], -32600);
    let valid = invoke(&server, "validate", &integer).json(200);
    assert_eq!(
        valid["result"]["structuredContent"]["label"],
        SYNTHETIC_LABEL
    );
    let invalid = invoke(&server, "validate", &float).json(200);
    assert_eq!(invalid["result"]["isError"], true);
    for args in ["{}", r#"{"state":"completed"}"#] {
        let response = invoke(&server, "list", args).json(200);
        assert_eq!(response["result"]["structuredContent"]["runs"], json!([]));
    }
    let null = invoke(&server, "list", r#"{"state":null}"#).json(200);
    assert_eq!(null["result"]["isError"], true);
}

#[test]
fn mcp_exposes_hydraulic_operations_over_http() {
    let root = TestRoot::new();
    let server = root.start();
    let validated = invoke(&server, "validate", HYDRAULIC).json(200);
    let output = &validated["result"]["structuredContent"];
    assert_eq!(output, &server.post(VALIDATE, HYDRAULIC).json(200));
    let model_list = invoke(&server, "models", "{}").json(200);
    assert_eq!(
        model_list["result"]["structuredContent"],
        server.post("/api/v1/models", "{}").json(200)
    );
    let input = r#"{"document":"limits"}"#;
    let limits = invoke(&server, "document", input).json(200);
    assert_eq!(
        limits["result"]["structuredContent"],
        server.post("/api/v1/document", input).json(200)
    );
    let missing = invoke(&server, "resume", r#"{"run_id":"run-1-2-3"}"#).json(200);
    assert_eq!(missing["result"]["isError"], true);
}

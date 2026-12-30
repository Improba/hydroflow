use serde_json::{Value, json};

const RESULT_LIMIT: usize = 128 * 1024;
const STUDY: &str = include_str!("../../../hydroflow-model/examples/dummy.json");

pub fn assert_result_size(response: &Value) {
    if let Some(result) = response.get("result") {
        let size = serde_json::to_vec(result).unwrap().len();
        assert!(size <= RESULT_LIMIT, "MCP result occupied {size} bytes");
    }
}

pub fn structured(response: Value) -> Value {
    assert_result_size(&response);
    let result = &response["result"];
    assert_ne!(result["isError"], true, "{response}");
    assert!(result["structuredContent"].is_object(), "{response}");
    result["structuredContent"].clone()
}

pub fn assert_tool_error(response: Value) -> String {
    assert_result_size(&response);
    assert_eq!(response["result"]["isError"], true, "{response}");
    response["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_owned()
}

pub fn plan_args(tool: &str, arguments: &Value) -> Value {
    json!({"tool": tool, "arguments": arguments})
}

pub fn execute_args(plan: &Value, arguments: &Value) -> Value {
    assert!(plan["plan_id"].as_str().is_some_and(|id| !id.is_empty()));
    json!({"plan_id": plan["plan_id"], "arguments": arguments})
}

pub fn assert_launch_gate(
    mut call: impl FnMut(&str, &str) -> Value,
    mut foreign: impl FnMut(&str, &str) -> Value,
) {
    let baseline: Value = serde_json::from_str(STUDY).unwrap();
    let mut study = baseline.clone();
    study["conditions"]["duration_s"] = json!(6);
    let input = study.to_string();
    for (tool, arguments) in [
        ("launch", input.as_str()),
        ("resume", r#"{"run_id":"run-1-2-3"}"#),
        ("cancel", r#"{"run_id":"run-1-2-3"}"#),
        ("export_series", r#"{"run_id":"run-1-2-3"}"#),
        ("campaign_launch", "{}"),
        ("import_terrain", "{}"),
    ] {
        assert_tool_error(call(tool, arguments));
    }
    let forbidden = json!({
        "tool": "cancel", "arguments": {"run_id": "run-1-2-3"}, "baseline": baseline
    });
    assert!(assert_tool_error(call("plan", &forbidden.to_string())).contains("baseline"));
    let plan_input = json!({"tool": "launch", "arguments": study, "baseline": baseline});
    let plan = structured(call("plan", &plan_input.to_string()));
    let preview = &plan["preview"];
    let estimate = structured(call("estimate", &input));
    assert_eq!(preview["operation"], "launch");
    assert_eq!(preview["estimate"], estimate);
    assert_eq!(
        preview["source"]["resolved_study_sha256"],
        estimate["resolved_study_sha256"]
    );
    assert_eq!(preview["assumptions"]["conditions.duration_s"], 6);
    let changes = &preview["changed_assumptions"];
    let original = structured(call("validate", &baseline.to_string()));
    assert_eq!(
        changes["baseline_sha256"],
        original["resolved_study_sha256"]
    );
    assert_eq!(
        changes["changes"],
        json!({"conditions.duration_s": {"before": 4, "after": 6}})
    );
    assert_eq!(preview["resources"]["requested_threads"], 1);
    assert_eq!(structured(call("list", "{}"))["runs"], json!([]));

    let execute = execute_args(&plan, &study).to_string();
    assert!(assert_tool_error(foreign("launch", &execute)).contains("Unknown"));
    assert!(assert_tool_error(call("cancel", &execute)).contains("does not match"));
    let wrong_arguments = execute_args(&plan, &baseline).to_string();
    assert!(assert_tool_error(call("launch", &wrong_arguments)).contains("does not match"));
    let unknown = json!({"plan_id": "unissued-plan", "arguments": study});
    assert_tool_error(call("launch", &unknown.to_string()));
    assert_eq!(structured(call("list", "{}"))["runs"], json!([]));

    let started = structured(call("launch", &execute));
    assert_eq!(
        started["resolved_study_sha256"],
        estimate["resolved_study_sha256"]
    );
    assert!(assert_tool_error(call("launch", &execute)).contains("used execution plan"));
    let fresh = structured(call("plan", &plan_args("launch", &study).to_string()));
    let repeated = structured(call("launch", &execute_args(&fresh, &study).to_string()));
    assert_eq!(repeated, started);
    assert_eq!(
        structured(call("list", "{}"))["runs"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

pub fn assert_oversized_error(mut call: impl FnMut(&str, &str) -> Value) {
    let huge = json!({"document": "\\\"\n".repeat(RESULT_LIMIT / 2)});
    let message = assert_tool_error(call("document", &huge.to_string()));
    assert!(message.contains("MCP size limit"), "{message}");
}

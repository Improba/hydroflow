//! Generate OpenAPI from the operation definitions used at runtime.
use crate::runs::success_status;
use hydroflow_app::operations::Operation;
use serde_json::{Map, Value, json};

/// Responses that can carry codes beside their sentences. MCP and the command line have none.
pub(crate) const CODED: [Operation; 8] = [
    Operation::Estimate,
    Operation::Inspect,
    Operation::Monitor,
    Operation::ReadPlace,
    Operation::DraftCreate,
    Operation::DraftAnswer,
    Operation::DraftRead,
    Operation::DraftFinish,
];

pub fn document() -> Value {
    let mut schemas = Map::new();
    let mut paths = json!({});
    schemas.insert(
        "OutputTerminalEvent".into(),
        json!({
            "type":"object","additionalProperties":false,"required":["state","quality"],
            "properties":{
                "state":{"enum":["completed","cancelled","failed","interrupted"]},
                "quality":{"$ref":"#/components/schemas/OutputResultQuality"}
            }
        }),
    );
    schemas.insert(
        "OutputStreamError".into(),
        json!({
            "type":"object","additionalProperties":false,"required":["message"],
            "properties":{"message":{"type":"string"}}
        }),
    );
    schemas.insert(
        "OutputCodes".into(),
        json!({
            "type":"object",
            "description":"Stable codes of the sentences of this response, by sentence. A sentence without a code is absent.",
            "additionalProperties":{"$ref":"#/components/schemas/OutputPhrase"}
        }),
    );
    schemas.insert(
        "OutputPhrase".into(),
        json!({
            "type":"object","additionalProperties":false,"required":["code","values"],
            "properties":{
                "code":{"type":"string"},
                "values":{"type":"array","items":{"anyOf":[
                    {"type":"string"},{"$ref":"#/components/schemas/OutputPhrase"}
                ]}}
            }
        }),
    );
    let mut coded = Vec::new();
    for &op in Operation::ALL {
        let input = register(op.input_schema(), "Input", &mut schemas);
        let output = register(op.output_schema(), "Output", &mut schemas);
        if CODED.contains(&op) {
            coded.push(
                output["$ref"]
                    .as_str()
                    .unwrap()
                    .replace("#/components/schemas/", ""),
            );
        }
        let status = success_status(op);
        let status = status.as_str();
        let (media, schema) = match op {
            Operation::Events => (
                "text/event-stream",
                json!({
                    "type":"string",
                    "description":"SSE progress and warning events use the linked JSON data schema. A terminal state or error event closes the stream.",
                    "x-event-data":{
                        "progress":output,
                        "warning":{"allOf":[output,{"type":"object","required":["warning"]}]},
                        "state":{"$ref":"#/components/schemas/OutputTerminalEvent"},
                        "error":{"$ref":"#/components/schemas/OutputStreamError"}
                    }
                }),
            ),
            Operation::Field => ("application/octet-stream", output),
            Operation::DownloadExport => ("application/zip", output),
            _ => ("application/json", output),
        };
        let mut route = json!({
            "operationId":op.name(),
            "summary":op.description(),
            "responses":{
                status:{"description":op.description(),"content":{media:{"schema":schema}}},
                "400":{"description":"Invalid input. Correct the indicated field or JSON syntax."},
                "403":{"description":"The host or origin is disallowed."},
                "404":{"description":"Unknown run, field or export."},
                "409":{"description":"The run state or archive does not permit the operation."},
                "415":{"description":"A JSON body requires application/json."},
                "500":{"description":"Local operation failed."}
            }
        });
        if matches!(op, Operation::Field | Operation::DownloadExport) {
            route["responses"][status]["headers"] = json!({
                "HydroFlow-Result-Quality":{
                    "description":"Quality of the archived result.",
                    "schema":{"$ref":"#/components/schemas/OutputResultQuality"}
                },
                "ETag":{"description":"Quoted SHA-256 digest of the bytes.","schema":{"type":"string"}}
            });
        }
        if op == Operation::DownloadExport {
            route["responses"][status]["content"]["text/csv"] = json!({"schema":schema});
            route["responses"][status]["headers"]["Content-Disposition"] = json!({
                "description":"Attachment filename including the run ID and result quality.",
                "schema":{"type":"string"}
            });
        }
        if op.path().contains('{') {
            let input_key = input["$ref"].as_str().unwrap().rsplit('/').next().unwrap();
            let properties = schemas[input_key]["properties"].as_object().unwrap();
            route["parameters"] = Value::Array(
                properties
                    .iter()
                    .map(|(name, schema)| {
                        assert!(op.path().contains(&format!("{{{name}}}")));
                        json!({"name":name,"in":"path","required":true,"schema":schema})
                    })
                    .collect(),
            );
        } else {
            route["requestBody"] =
                json!({"required":true,"content":{"application/json":{"schema":input}}});
        }
        match op {
            Operation::Launch => {
                route["parameters"] = json!([{
                    "name":"target",
                    "in":"query",
                    "required":false,
                    "description":"Execution target. Specify at most one value. CUDA requires an available companion runner and device.",
                    "schema":{"type":"string","enum":["cpu","cuda"],"default":"cpu"}
                }]);
                route["responses"]["400"] = json!({
                    "description":"Invalid study or query, or the requested execution target is unavailable."
                });
            }
            Operation::CampaignLaunch => {
                route["responses"]["409"] = json!({"description":"A campaign coordinator is already active or the host is shutting down."});
                route["responses"]["413"] =
                    json!({"description":"The request body exceeds 2 MiB."});
            }
            Operation::CampaignResult => {
                route["responses"]["404"] = json!({"description":"Unknown campaign."});
                route["responses"]["409"] = json!({"description":"The campaign report is inconsistent or the coordinator stopped before saving a terminal report."});
            }
            _ => {}
        }
        paths[op.path()][op.method().to_lowercase()] = route;
    }
    for name in coded {
        schemas[&name]["properties"]["codes"] = json!({"$ref":"#/components/schemas/OutputCodes"});
    }
    // MCP keeps one flat object, as its clients refuse alternatives at the root.
    let submitted = &mut schemas["InputSubmittedStudy"];
    let digest = submitted["properties"]["study_sha256"].take();
    *submitted = json!({
        "title":submitted["title"], "description":submitted["description"],
        "oneOf":[
            {"$ref":"#/components/schemas/InputStudy"},
            {"type":"object","additionalProperties":false,"required":["study_sha256"],
                "properties":{"study_sha256":digest}}
        ]
    });
    json!({
        "openapi":"3.1.0",
        "info":{"title":"HydroFlow local API","version":"1.0.0",
            "description":"Local synthetic and hydraulic runs. Integer fields require integer tokens. Duplicate keys and explicit null filters are rejected."},
        "paths":paths,
        "components":{"schemas":schemas}
    })
}

fn register(mut root: Value, prefix: &str, schemas: &mut Map<String, Value>) -> Value {
    let object = root.as_object_mut().expect("root object schema");
    object.remove("$schema");
    let title = object
        .get("title")
        .and_then(Value::as_str)
        .expect("named root schema");
    let name = format!("{prefix}{title}");
    if let Some(Value::Object(definitions)) = object.remove("$defs") {
        for (key, value) in definitions {
            insert(format!("{prefix}{key}"), value, prefix, schemas);
        }
    }
    insert(name.clone(), root, prefix, schemas);
    json!({"$ref":format!("#/components/schemas/{name}")})
}

fn insert(name: String, mut schema: Value, prefix: &str, schemas: &mut Map<String, Value>) {
    relocate(&mut schema, prefix);
    if let Some(previous) = schemas.get_mut(&name) {
        // A type can appear both as a titled root and as a nested definition.
        if let Some(title) = schema
            .get("title")
            .or_else(|| previous.get("title"))
            .cloned()
        {
            schema
                .as_object_mut()
                .unwrap()
                .entry("title")
                .or_insert_with(|| title.clone());
            previous
                .as_object_mut()
                .unwrap()
                .entry("title")
                .or_insert(title);
        }
        assert_eq!(&schema, previous, "conflicting definition for {name}");
    } else {
        schemas.insert(name, schema);
    }
}

fn relocate(value: &mut Value, prefix: &str) {
    match value {
        Value::Array(values) => {
            for child in values {
                relocate(child, prefix)
            }
        }
        Value::Object(object) => {
            if let Some(Value::String(reference)) = object.get_mut("$ref") {
                let name = reference
                    .strip_prefix("#/$defs/")
                    .expect("local schema reference");
                *reference = format!("#/components/schemas/{prefix}{name}");
            }
            for child in object.values_mut() {
                relocate(child, prefix);
            }
        }
        _ => (),
    }
}

pub fn encoded() -> String {
    serde_json::to_string_pretty(&document()).expect("serialize OpenAPI") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check_refs(root: &Value, node: &Value) {
        match node {
            Value::Object(map) => {
                if let Some(reference) = map.get("$ref").and_then(Value::as_str) {
                    assert!(
                        root.pointer(reference.strip_prefix('#').unwrap()).is_some(),
                        "{reference}"
                    );
                }
                for v in map.values() {
                    check_refs(root, v);
                }
            }
            Value::Array(values) => {
                for v in values {
                    check_refs(root, v)
                }
            }
            _ => (),
        }
    }

    #[test]
    fn published_description_matches_the_registered_operations() {
        let root = document();
        check_refs(&root, &root);
        for &op in Operation::ALL {
            let route = &root["paths"][op.path()][op.method().to_lowercase()];
            assert_eq!(route["operationId"], op.name());
        }
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/contracts/openapi.json");
        assert!(
            std::fs::read_to_string(path).unwrap() == encoded(),
            "regenerate docs/contracts/openapi.json"
        );
    }

    #[test]
    fn document_describes_hydraulic_studies_and_path_only_resume() {
        let root = document();
        let paths = &root["paths"];
        let schemas = &root["components"]["schemas"];
        let launch = &paths["/api/v1/runs"]["post"];
        let resume = &paths["/api/v1/runs/{run_id}/resume"]["post"];
        let target = &launch["parameters"][0];
        assert_eq!(target["name"], "target");
        assert_eq!(target["in"], "query");
        assert_eq!(target["required"], false);
        assert_eq!(target["schema"]["enum"], json!(["cpu", "cuda"]));
        assert_eq!(target["schema"]["default"], "cpu");
        assert_eq!(
            launch["requestBody"]["content"]["application/json"]["schema"]["$ref"],
            "#/components/schemas/InputSubmittedStudy"
        );
        let forms = &schemas["InputSubmittedStudy"]["oneOf"];
        assert_eq!(forms[0]["$ref"], "#/components/schemas/InputStudy");
        assert_eq!(forms[1]["required"], json!(["study_sha256"]));
        for closed in [&schemas["InputStudy"], &forms[1]] {
            assert_eq!(closed["additionalProperties"], false);
        }
        let answers = schemas["InputDraftAnswers"]["properties"].as_object();
        assert!(
            answers
                .unwrap()
                .values()
                .all(|answer| answer.get("default").is_none())
        );
        assert!(resume.get("requestBody").is_none());
        assert_eq!(resume["parameters"][0]["name"], "run_id");
        assert_eq!(resume["parameters"][0]["in"], "path");
        assert_eq!(resume["parameters"][0]["required"], true);
        assert_eq!(
            resume["responses"]["202"]["content"],
            launch["responses"]["202"]["content"]
        );
        let models: Vec<_> = schemas["InputModel"]["oneOf"]
            .as_array()
            .unwrap()
            .iter()
            .map(|model| model["const"].as_str().unwrap())
            .collect();
        assert_eq!(models, ["dummy", "swe_2d"]);
        assert!(
            schemas["OutputRunSummary"]["required"]
                .as_array()
                .unwrap()
                .contains(&json!("model"))
        );
        assert_eq!(
            schemas["InputDocument"]["enum"],
            json!(["sheet", "limits", "matrix", "report"])
        );
    }
}

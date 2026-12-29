//! Generate OpenAPI from the operation definitions used at runtime.
use hydroflow_app::operations::Operation;
use serde_json::{Map, Value, json};

pub fn document() -> Value {
    let mut schemas = Map::new();
    let mut paths = json!({});
    schemas.insert(
        "OutputTerminalEvent".into(),
        json!({
            "type":"object","additionalProperties":false,"required":["state"],
            "properties":{"state":{"enum":["completed","cancelled","failed","interrupted"]}}
        }),
    );
    schemas.insert(
        "OutputStreamError".into(),
        json!({
            "type":"object","additionalProperties":false,"required":["message"],
            "properties":{"message":{"type":"string"}}
        }),
    );
    for op in Operation::ALL {
        let input = register(op.input_schema(), "Input", &mut schemas);
        let output = register(op.output_schema(), "Output", &mut schemas);
        let status = if matches!(op, Operation::Launch | Operation::Cancel) {
            "202"
        } else {
            "200"
        };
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
            _ => ("application/json", output),
        };
        let mut route = json!({
            "operationId":op.name(),
            "summary":op.description(),
            "responses":{
                status:{"description":op.description(),"content":{media:{"schema":schema}}},
                "400":{"description":"Invalid input. Correct the indicated field or JSON syntax."},
                "403":{"description":"The host or origin is disallowed."},
                "404":{"description":"Unknown run or field."},
                "409":{"description":"The run state or archive does not permit the operation."},
                "415":{"description":"A JSON body requires application/json."},
                "500":{"description":"Local operation failed."}
            }
        });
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
        paths[op.path()][op.method().to_lowercase()] = route;
    }
    json!({
        "openapi":"3.1.0",
        "info":{"title":"HydroFlow local synthetic runs","version":"1.0.0",
            "description":"Synthetic results only. Integer fields require integer tokens. Duplicate keys and explicit null filters are rejected."},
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
    if let Some(previous) = schemas.get(&name) {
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
        for op in Operation::ALL {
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
}

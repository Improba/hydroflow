//! Adapter schemas for approval envelopes and lightweight references.
use std::sync::Arc;

use hydroflow_app::{
    activity::{ActivityInput, ActivityPage},
    operations::Operation,
    summary::SummaryInput,
};
use rmcp::model::{JsonObject, Tool};
use schemars::{JsonSchema, generate::SchemaSettings};
use serde_json::{Value, json};

use crate::{
    plans::OPERATIONS,
    references::{DocumentReference, VariantReceipt},
    summary::SummaryReceipt,
};

const ASK_THE_PERSON: &str =
    "Ask the person for any missing value, such as the bed friction. Never invent one.";

#[derive(Clone, Copy)]
pub(crate) enum Dispatch {
    Operation(Operation),
    Plan,
    StudyActivity,
    StudySummary,
}

pub(crate) struct RegisteredTool {
    pub(crate) dispatch: Dispatch,
    pub(crate) tool: Tool,
}

pub(crate) fn tools() -> Vec<RegisteredTool> {
    Operation::ALL
        .iter()
        .copied()
        .filter(|op| {
            !matches!(
                op,
                Operation::Events
                    | Operation::Field
                    | Operation::Export
                    | Operation::DownloadExport
            )
        })
        .map(operation_tool)
        .chain([plan_tool(), activity_tool(), summary_tool()])
        .collect()
}

fn operation_tool(operation: Operation) -> RegisteredTool {
    let mut input = operation.input_schema();
    if matches!(
        operation,
        Operation::Estimate | Operation::Launch | Operation::Variant
    ) {
        // Validate already includes the full Study annotations.
        strip_descriptions(&mut input);
    }
    let (description, input): (String, _) = if OPERATIONS.contains(&operation) {
        let description = format!(
            "Execute a reviewed plan. {} Get the plan_id from the plan tool.",
            operation.description()
        );
        let input = embed(
            input,
            "arguments",
            json!({
                "type":"object", "additionalProperties":false,
                "properties":{"plan_id":plan_id()}, "required":["plan_id", "arguments"],
            }),
        );
        (description, input)
    } else {
        let description = match operation {
            Operation::Document => {
                "Get a reference to the model sheet of a calculation, the limitations, the validation matrix or a validation report for retrieval through the local HTTP API or CLI."
            }
            Operation::Variant => {
                "Validate a separately named copy of a study and return its digest. Apply the name to your local study document to edit it."
            }
            _ => operation.description(),
        };
        (description.into(), input)
    };
    let description = if matches!(
        operation,
        Operation::Validate | Operation::Estimate | Operation::Launch
    ) {
        format!("{description} {ASK_THE_PERSON}")
    } else {
        description
    };
    let output = match operation {
        Operation::Document => output_schema::<DocumentReference>(),
        Operation::Variant => output_schema::<VariantReceipt>(),
        _ => operation.output_schema(),
    };
    RegisteredTool {
        dispatch: Dispatch::Operation(operation),
        tool: make_tool(operation.name(), description, input, output),
    }
}

fn summary_tool() -> RegisteredTool {
    let input = SchemaSettings::default()
        .into_generator()
        .into_root_schema_for::<SummaryInput>()
        .to_value();
    RegisteredTool {
        dispatch: Dispatch::StudySummary,
        tool: make_tool(
            "study_summary",
            "Read a reproducible summary of archived runs with assumptions, results, provenance and limits.",
            input,
            output_schema::<SummaryReceipt>(),
        ),
    }
}

fn plan_tool() -> RegisteredTool {
    let operations: Vec<_> = OPERATIONS.into_iter().map(Operation::name).collect();
    // Discovery would exceed its budget with one more copy of the study schema.
    let input = json!({
        "type":"object", "additionalProperties":false,
        "properties":{
            "tool":{"type":"string", "enum":operations},
            "arguments":{
                "type":"object",
                "description":"Use the named tool's schema for its nested arguments object."
            },
            "baseline":{
                "type":"object",
                "description":"Study to compare with, for launch only. Use the schema of validate."
            }
        },
        "required":["tool", "arguments"],
        "if":{"properties":{"tool":{"const":"launch"}}},
        "else":{"not":{"required":["baseline"]}},
    });
    let output = json!({
        "type":"object", "additionalProperties":false,
        "properties":{
            "plan_id":plan_id(),
            "preview":{
                "type":"object", "additionalProperties":false,
                "properties":{
                    "operation":{"type":"string", "enum":operations},
                    "effects":{"type":"string"}, "label":{"type":"string"},
                    "resources":{"type":"object"}, "assumptions":{"type":"object"},
                    "source":{"type":"object"}, "estimate":{"type":"object"},
                    "changed_assumptions":{"type":["object", "null"]},
                },
                "required":["operation", "effects", "resources", "assumptions", "source", "changed_assumptions"],
            }
        },
        "required":["plan_id", "preview"],
    });
    RegisteredTool {
        dispatch: Dispatch::Plan,
        tool: make_tool(
            "plan",
            "Preview effects, resources and changed assumptions. Use the resulting plan ID once within five minutes with the same tool and arguments.",
            input,
            output,
        ),
    }
}

fn activity_tool() -> RegisteredTool {
    RegisteredTool {
        dispatch: Dispatch::StudyActivity,
        tool: make_tool(
            "study_activity",
            "Read a page of recorded MCP actions for a resolved study SHA-256 in this root.",
            SchemaSettings::default()
                .into_generator()
                .into_root_schema_for::<ActivityInput>()
                .to_value(),
            output_schema::<ActivityPage>(),
        ),
    }
}

fn plan_id() -> Value {
    json!({"type":"string", "pattern":"^[0-9a-f]{32}$"})
}

fn make_tool(
    name: &'static str,
    description: impl Into<std::borrow::Cow<'static, str>>,
    input: Value,
    output: Value,
) -> Tool {
    Tool::new(name, description, schema_object(input))
        .with_raw_output_schema(Arc::new(schema_object(output)))
}

fn output_schema<T: JsonSchema>() -> Value {
    SchemaSettings::default()
        .for_serialize()
        .into_generator()
        .into_root_schema_for::<T>()
        .to_value()
}

fn embed(schema: Value, field: &str, mut wrapper: Value) -> Value {
    let mut schema = schema_object(schema);
    // Hoist definitions so the shared schema's root-local references remain valid.
    for key in ["$schema", "$defs"] {
        if let Some(value) = schema.remove(key) {
            wrapper[key] = value;
        }
    }
    wrapper["properties"][field] = Value::Object(schema);
    wrapper
}

// The validate schema documents the shared Study fields in detail.
// Keep the full shape without repeating those annotations, except the choice of calculation.
fn strip_descriptions(schema: &mut Value) {
    match schema {
        Value::Array(values) => values.iter_mut().for_each(strip_descriptions),
        Value::Object(object) => {
            if object.get("description").is_some_and(Value::is_string) {
                object.remove("description");
            }
            for (name, value) in object {
                let kept = (name == "scheme")
                    .then(|| value.get("description").cloned())
                    .flatten();
                strip_descriptions(value);
                if let Some(description) = kept {
                    value["description"] = description;
                }
            }
        }
        _ => (),
    }
}

// Rust integer format annotations have no portable JSON Schema meaning.
fn normalize_formats(node: &mut Value) {
    match node {
        Value::Array(values) => values.iter_mut().for_each(normalize_formats),
        Value::Object(object) => {
            if object.get("type").and_then(Value::as_str) == Some("integer")
                && matches!(
                    object.get("format").and_then(Value::as_str),
                    Some("uint" | "uint32" | "uint64" | "int32")
                )
            {
                object.remove("format");
            }
            object.values_mut().for_each(normalize_formats);
        }
        _ => (),
    }
}

fn schema_object(mut schema: Value) -> JsonObject {
    normalize_formats(&mut schema);
    match schema {
        Value::Object(object) => object,
        _ => unreachable!("operation schemas have object roots"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_schemas_keep_every_study_constraint() {
        let validate = operation_tool(Operation::Validate).tool;
        let estimate = operation_tool(Operation::Estimate).tool;
        let mut annotated = Value::Object((*validate.input_schema).clone());
        let compact = Value::Object((*estimate.input_schema).clone());
        assert_ne!(annotated, compact);
        strip_descriptions(&mut annotated);
        assert_eq!(annotated, compact);
        let numerics = compact["$defs"]["Numerics"].to_string();
        assert!(numerics.contains("Every new study sets"), "{numerics}");

        let launch = operation_tool(Operation::Launch).tool;
        let mut launch_study = launch.input_schema["properties"]["arguments"].clone();
        for key in ["$schema", "$defs"] {
            if let Some(value) = launch.input_schema.get(key) {
                launch_study[key] = value.clone();
            }
        }
        assert_eq!(launch_study, compact);
    }
}

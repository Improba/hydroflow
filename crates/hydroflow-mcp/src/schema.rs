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
    references::{DocumentReference, PAGE, VariantReceipt},
    summary::SummaryReceipt,
};

/// Validate describes the study in full. The list of tools has no room for other copies.
const STUDY: &str = "The study, with the fields that the validate tool describes. \
    Every new study sets numerics.scheme.kind to staggered.";

/// The OpenAPI document describes each value. The list of tools has no room for it.
const READING: &str = "Units end the names, and times count from the start. An absent value does not \
    exist, as max_depth_m where it stayed dry. If open_at_end is true, duration_s is a lower bound. \
    Tell the person at_end_note and maximum_note.";

const ANSWERS: &str =
    "Answers of the person, with the fields that the draft_answer tool describes.";

const ASK_THE_PERSON: &str = "Send a full study, or study_sha256 alone for one that draft_finish saved. \
    Ask the person for any missing value, such as the bed friction. Never invent one.";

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
    let study = || json!({"type":"object", "description":STUDY});
    let mut input = operation.input_schema();
    match operation {
        Operation::Estimate | Operation::Launch => {
            input = study();
            input["properties"] = json!({"study_sha256":{"type":"string"}});
        }
        Operation::DraftCreate => {
            input = json!({"type":"object", "additionalProperties":false,
                "properties":{"answers":{"type":"object", "description":ANSWERS}}});
        }
        Operation::DraftRead => {
            let what = format!(
                "First point to read of a series, from 0. A longer one than {PAGE} comes by pages, with points: how many it has. Read them all before you send it back whole."
            );
            input["properties"]["from_point"] =
                json!({"type":"integer", "minimum":0, "description":what});
        }
        Operation::Variant => {
            input["properties"]["study"] = study();
            input["$defs"] = json!({"Label": input["$defs"]["Label"]});
        }
        _ => (),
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
        Operation::ReadPlace => json!({"type":"object", "description":READING}),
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
                "description":"Study to compare with, for launch only. Use the schema of validate, or study_sha256 alone."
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
    fn one_tool_describes_the_study_and_the_others_refer_to_it() {
        let input = |operation| {
            let schema = (*operation_tool(operation).tool.input_schema).clone();
            Value::Object(schema)
        };
        let full = input(Operation::Validate);
        assert!(full["$defs"]["Numerics"].to_string().contains("staggered"));
        let variant = input(Operation::Variant);
        assert!(variant["$defs"]["Label"].is_object());
        for reference in [
            &input(Operation::Estimate),
            &input(Operation::Launch)["properties"]["arguments"],
            &variant["properties"]["study"],
        ] {
            let text = reference["description"].as_str().unwrap();
            assert!(text.contains("validate") && text.contains("staggered"));
        }
    }
}

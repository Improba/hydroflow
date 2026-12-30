//! Registered local MCP tools.
mod stdio;

use std::sync::Arc;

use hydroflow_app::{Application, Error, LaunchPolicy, operations::Operation};
use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    handler::server::common::reject_cursor,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ErrorCode,
        Implementation, JsonObject, ListToolsResult, PaginatedRequestParams, ServerCapabilities,
        ServerConfig, Tool,
    },
    service::RequestContext,
};
use serde_json::Value;

pub use stdio::serve_stdio;

const TOOL_RESULT_LIMIT: usize = 128 * 1024;
// Model discovery also exposes the existing bundled, versioned validation report.
const DOCUMENT_RESULT_LIMIT: usize = 5 * 1024 * 1024;

#[derive(Clone)]
pub struct HydroTools {
    app: Application,
    tools: Arc<[(Operation, Tool)]>,
}

impl HydroTools {
    pub fn new(app: Application) -> Self {
        let tools = Operation::ALL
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
            .map(|op| {
                let tool = Tool::new(
                    op.name(),
                    op.description(),
                    schema_object(op.input_schema()),
                )
                .with_raw_output_schema(Arc::new(schema_object(op.output_schema())));
                (op, tool)
            })
            .collect();
        Self { app, tools }
    }

    fn find(&self, name: &str) -> Option<&(Operation, Tool)> {
        self.tools.iter().find(|(op, _)| op.name() == name)
    }
}

impl ServerHandler for HydroTools {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("hydroflow", env!("CARGO_PKG_VERSION")))
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        self.find(name).map(|(_, tool)| tool.clone())
    }

    async fn list_tools(
        &self,
        request: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        reject_cursor(request.as_ref())?;
        Ok(ListToolsResult::with_all_items(
            self.tools.iter().map(|(_, tool)| tool.clone()).collect(),
        ))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let (op, _) = self.find(&request.name).ok_or_else(|| {
            ErrorData::new(ErrorCode::METHOD_NOT_FOUND, "Unknown HydroFlow tool", None)
        })?;
        let op = *op;
        let app = self.app.clone();
        let arguments = request.arguments.unwrap_or_default();
        let result = tokio::task::spawn_blocking(move || {
            let bytes = serde_json::to_vec(&arguments)?;
            op.invoke(&app, &bytes, LaunchPolicy::Reuse)
        })
        .await;
        let response = match result {
            Ok(Ok(value)) => CallToolResult::structured(value),
            Ok(Err(
                Error::Invalid(message) | Error::NotFound(message) | Error::Conflict(message),
            )) => tool_error(message),
            Ok(Err(Error::Storage(_))) => tool_error("Run archive verification failed"),
            Ok(Err(Error::Timeout)) => tool_error(Error::Timeout.to_string()),
            Ok(Err(Error::Io(_) | Error::Json(_))) | Err(_) => tool_error("Local operation failed"),
        };
        Ok(bounded_result(op, response).into())
    }
}

fn bounded_result(op: Operation, response: CallToolResult) -> CallToolResult {
    let limit = if op == Operation::Document {
        DOCUMENT_RESULT_LIMIT
    } else {
        TOOL_RESULT_LIMIT
    };
    match serde_json::to_vec(&response) {
        Ok(bytes) if bytes.len() <= limit => response,
        _ => tool_error(
            "Result exceeds the MCP size limit. Use the local HTTP API or CLI for details.",
        ),
    }
}

// These Rust integer format annotations have no portable JSON Schema meaning.
// Keep structural types, bounds, references and all date/time formats intact.
fn normalize_formats(node: &mut Value) {
    match node {
        Value::Array(values) => {
            for value in values {
                normalize_formats(value);
            }
        }
        Value::Object(object) => {
            if object.get("type").and_then(Value::as_str) == Some("integer")
                && matches!(
                    object.get("format").and_then(Value::as_str),
                    Some("uint" | "uint32" | "uint64" | "int32")
                )
            {
                object.remove("format");
            }
            for child in object.values_mut() {
                normalize_formats(child);
            }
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

fn tool_error(message: impl Into<String>) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_limit_includes_text_and_structured_content() {
        let value = serde_json::json!({"detail": "x".repeat(TOOL_RESULT_LIMIT / 2)});
        assert!(serde_json::to_vec(&value).unwrap().len() < TOOL_RESULT_LIMIT);
        let response = bounded_result(Operation::Inspect, CallToolResult::structured(value));
        assert_eq!(response.is_error, Some(true));
        assert!(serde_json::to_vec(&response).unwrap().len() < 1024);
    }
}

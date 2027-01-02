//! Registered local MCP tools for stdio and HTTP.
mod activity;
mod limits;
mod plans;
mod references;
mod schema;
mod stdio;
mod summary;

use std::{
    io,
    sync::{Arc, Mutex},
};

use hydroflow_app::{Application, Error, LaunchPolicy, Result, operations::Operation};
use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    handler::server::common::reject_cursor,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ErrorCode, Implementation,
        JsonObject, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig,
        ServerResult, Tool,
    },
    service::RequestContext,
};

pub use limits::{MCP_RESPONSE_LIMIT, bound_rpc_error, oversized_rpc_response, request_id_error};
use plans::Plans;
use schema::{Dispatch, RegisteredTool};
use serde_json::Value;
pub use stdio::serve_stdio;

#[derive(Clone)]
pub struct HydroTools {
    app: Application,
    tools: Arc<[RegisteredTool]>,
    plans: Arc<Mutex<Plans>>,
}

impl HydroTools {
    pub fn new(app: Application) -> Self {
        Self {
            app,
            tools: schema::tools().into(),
            plans: Arc::default(),
        }
    }

    fn find(&self, name: &str) -> Option<&RegisteredTool> {
        self.tools
            .iter()
            .find(|registered| registered.tool.name == name)
    }

    fn invoke(&self, dispatch: Dispatch, arguments: JsonObject) -> Result<CallToolResult> {
        let arguments = Value::Object(arguments);
        let bytes = serde_json::to_vec(&arguments)?;
        let result = self.dispatch(dispatch, &bytes);
        activity::record(&self.app, dispatch, &arguments, &result)?;
        result
    }

    fn dispatch(&self, dispatch: Dispatch, bytes: &[u8]) -> Result<CallToolResult> {
        let lock_plans = || {
            self.plans
                .lock()
                .map_err(|_| io::Error::other("execution plan state is unavailable"))
        };
        let operation = match dispatch {
            Dispatch::Plan => return lock_plans()?.create(&self.app, bytes),
            Dispatch::StudyActivity => {
                let page = self
                    .app
                    .study_activity(hydroflow_app::decode_json(bytes)?)?;
                return limits::structured(serde_json::to_value(page)?);
            }
            Dispatch::StudySummary => return summary::invoke(&self.app, bytes),
            Dispatch::Operation(operation) => operation,
        };
        if plans::OPERATIONS.contains(&operation) {
            return lock_plans()?.execute(&self.app, operation, bytes);
        }
        if operation == Operation::DraftRead {
            let (input, from) = references::page(bytes)?;
            let view = operation.invoke(&self.app, &input, LaunchPolicy::Reuse)?;
            return limits::structured(references::draft(view, Some(from)));
        }
        let value = operation.invoke(&self.app, bytes, LaunchPolicy::Reuse)?;
        let result = match operation {
            Operation::Document => references::document(value)?,
            Operation::Variant => references::variant(value)?,
            Operation::DraftCreate | Operation::DraftAnswer => references::draft(value, None),
            _ => value,
        };
        limits::structured(result)
    }
}

impl ServerHandler for HydroTools {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("hydroflow", env!("CARGO_PKG_VERSION")))
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        self.find(name).map(|registered| registered.tool.clone())
    }

    async fn list_tools(
        &self,
        request: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> std::result::Result<ListToolsResult, ErrorData> {
        reject_cursor(request.as_ref())?;
        list_tools(&self.tools)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> std::result::Result<CallToolResponse, ErrorData> {
        let dispatch = self
            .find(&request.name)
            .ok_or_else(|| {
                ErrorData::new(ErrorCode::METHOD_NOT_FOUND, "Unknown HydroFlow tool", None)
            })?
            .dispatch;
        let handler = self.clone();
        let arguments = request.arguments.unwrap_or_default();
        let result = tokio::task::spawn_blocking(move || handler.invoke(dispatch, arguments)).await;
        let response = match result {
            Ok(Ok(response)) => response,
            Ok(Err(
                Error::Invalid(message) | Error::NotFound(message) | Error::Conflict(message),
            )) => limits::failure(message),
            Ok(Err(Error::Storage(_))) => limits::failure("Run archive verification failed"),
            Ok(Err(Error::Timeout)) => limits::failure(Error::Timeout.to_string()),
            Ok(Err(Error::Io(_) | Error::Json(_))) | Err(_) => {
                limits::failure("Local operation failed")
            }
        };
        Ok(response.into())
    }
}

fn list_tools(tools: &[RegisteredTool]) -> std::result::Result<ListToolsResult, ErrorData> {
    let response = ListToolsResult::with_all_items(
        tools
            .iter()
            .map(|registered| registered.tool.clone())
            .collect(),
    );
    // Measure the SDK's largest shape, including current protocol cache hints.
    let mut current = ServerResult::ListToolsResult(response.clone());
    current.fill_missing_cache_hints();
    if limits::fits_result(&current) {
        Ok(response)
    } else {
        Err(ErrorData::internal_error(
            "Tool discovery exceeds the MCP size limit",
            None,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_fits_the_result_budget() {
        let tools = schema::tools();
        let discovery = list_tools(&tools).expect("all tool schemas fit one discovery response");
        let size = serde_json::to_vec(&discovery).unwrap().len();
        assert_eq!(discovery.tools.len(), tools.len());
        assert!(size <= MCP_RESPONSE_LIMIT, "tool discovery is {size} bytes");
    }
}

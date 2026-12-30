//! Measure the serialized result, including escaped text and structured content.
use std::io::{self, Write};

use hydroflow_app::{Error, Result};
use rmcp::{
    ErrorData,
    model::{CallToolResult, ContentBlock, JsonRpcError, RequestId},
};
use serde::Serialize;
use serde_json::Value;

pub const MCP_RESPONSE_LIMIT: usize = 128 * 1024;
const REQUEST_ID_LIMIT: usize = 1024;
// Reserve the complete success envelope and the largest admitted serialized ID.
const RESULT_LIMIT: usize =
    MCP_RESPONSE_LIMIT - br#"{"jsonrpc":"2.0","id":,"result":}"#.len() - REQUEST_ID_LIMIT;
const OVERSIZED: &str =
    "Result exceeds the MCP size limit. Use the local HTTP API or CLI for details.";

struct Budget(usize);

impl Write for Budget {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 = self
            .0
            .checked_sub(bytes.len())
            .ok_or_else(|| io::Error::other(OVERSIZED))?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(crate) fn fits(value: &impl Serialize) -> bool {
    fits_within(value, MCP_RESPONSE_LIMIT)
}

pub(crate) fn fits_result(value: &impl Serialize) -> bool {
    fits_within(value, RESULT_LIMIT)
}

fn fits_within(value: &impl Serialize, budget: usize) -> bool {
    serde_json::to_writer(Budget(budget), value).is_ok()
}

pub(crate) fn structured(value: Value) -> Result<CallToolResult> {
    // Avoid allocating an unbounded text representation before measuring the envelope.
    if fits_result(&value) {
        let response = CallToolResult::structured(value);
        if fits_result(&response) {
            return Ok(response);
        }
    }
    Err(Error::invalid(OVERSIZED))
}

pub(crate) fn failure(message: impl Into<String>) -> CallToolResult {
    let error = |message| CallToolResult::error(vec![ContentBlock::text(message)]);
    let response = error(message.into());
    if fits_result(&response) {
        response
    } else {
        error(OVERSIZED.into())
    }
}

/// Reject an ID that would consume the space reserved for the result.
pub fn request_id_error(id: &RequestId) -> Option<JsonRpcError> {
    (!fits_within(id, REQUEST_ID_LIMIT)).then(|| {
        JsonRpcError::new(
            None,
            ErrorData::invalid_request("MCP request ID exceeds the 1024-byte JSON limit", None),
        )
    })
}

/// Produce a bounded fallback when an SDK response exceeds the reserved budget.
pub fn oversized_rpc_response(id: Option<RequestId>) -> JsonRpcError {
    bound_rpc_error(JsonRpcError::new(
        id,
        ErrorData::internal_error(OVERSIZED, None),
    ))
}

/// Bound the complete JSON-RPC error, including the escaped diagnostic and request ID.
pub fn bound_rpc_error(mut response: JsonRpcError) -> JsonRpcError {
    if !fits(&response) {
        response.error = ErrorData::new(
            response.error.code,
            "Error details exceed the MCP size limit.",
            None,
        );
        if !fits(&response) {
            response.id = None;
        }
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_budget_accounts_for_the_serialized_rpc_envelope() {
        use rmcp::model::{JsonRpcResponse, JsonRpcVersion2_0};

        let id = RequestId::String("\\".repeat((REQUEST_ID_LIMIT - 2) / 2).into());
        let result = "x".repeat(RESULT_LIMIT - 2);
        assert!(request_id_error(&id).is_none());
        assert!(fits_result(&result));
        let response = JsonRpcResponse {
            jsonrpc: JsonRpcVersion2_0,
            id,
            result,
        };
        assert_eq!(
            serde_json::to_vec(&response).unwrap().len(),
            MCP_RESPONSE_LIMIT
        );
    }

    #[test]
    fn measured_limit_includes_escaped_text_and_structured_content() {
        let value = serde_json::json!({"detail": "\"".repeat(MCP_RESPONSE_LIMIT / 4)});
        assert!(fits(&value));
        let unbounded = CallToolResult::structured(value.clone());
        assert!(serde_json::to_vec(&unbounded).unwrap().len() > MCP_RESPONSE_LIMIT);
        assert_eq!(structured(value).unwrap_err().to_string(), OVERSIZED);
        let response = structured(serde_json::json!({"detail": "ok"})).unwrap();
        assert!(serde_json::to_vec(&response).unwrap().len() <= MCP_RESPONSE_LIMIT);
    }

    #[test]
    fn errors_obey_the_same_limit() {
        let response = failure("\u{0001}".repeat(MCP_RESPONSE_LIMIT / 2));
        assert_eq!(response.is_error, Some(true));
        assert!(serde_json::to_vec(&response).unwrap().len() < 1024);
        assert!(
            serde_json::to_string(&response)
                .unwrap()
                .contains(OVERSIZED)
        );
    }
}

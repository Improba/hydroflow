//! Measure the serialized result, including escaped text and structured content.
use std::io::{self, Write};

use hydroflow_app::{Error, Result};
use rmcp::{
    ErrorData,
    model::{CallToolResult, ContentBlock, JsonRpcError},
};
use serde::Serialize;
use serde_json::Value;

pub const MCP_RESPONSE_LIMIT: usize = 128 * 1024;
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
    serde_json::to_writer(Budget(MCP_RESPONSE_LIMIT), value).is_ok()
}

pub(crate) fn structured(value: Value) -> Result<CallToolResult> {
    // Avoid allocating an unbounded text representation before measuring the envelope.
    if fits(&value) {
        let response = CallToolResult::structured(value);
        if fits(&response) {
            return Ok(response);
        }
    }
    Err(Error::invalid(OVERSIZED))
}

pub(crate) fn failure(message: impl Into<String>) -> CallToolResult {
    let error = |message| CallToolResult::error(vec![ContentBlock::text(message)]);
    let response = error(message.into());
    if fits(&response) {
        response
    } else {
        error(OVERSIZED.into())
    }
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

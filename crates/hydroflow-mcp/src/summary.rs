//! Deliver the same bytes as the CLI within the MCP response budget.
use std::io;

use hydroflow_app::{
    Application, Result,
    activity::{ActivityScope, ActivityTool, activity_studies},
    decode_json,
    model::manifest::{RunId, Sha256},
    summary::SummaryInput,
};
use rmcp::model::CallToolResult;
use schemars::JsonSchema;
use serde::Serialize;
use sha2::{Digest, Sha256 as Hasher};

use crate::limits::{self, MCP_RESPONSE_LIMIT};

const RETRIEVE: &str = concat!(
    "Run hydroflow --root PATH study-summary RUN_ID [RUN_ID ...] ",
    "with this server's local run root and the listed run_ids. ",
    "Verify the SHA-256 and length of stdout."
);

#[derive(JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SummaryReceipt<'a> {
    run_ids: Vec<&'a RunId>,
    media_type: &'static str,
    size_bytes: usize,
    sha256: Sha256,
    /// Exact UTF-8 JSON text when it fits in the response budget.
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<&'a str>,
    /// Local reconstruction instructions when inline content exceeds the response budget.
    #[serde(skip_serializing_if = "Option::is_none")]
    retrieve: Option<&'static str>,
}

pub(crate) fn invoke(app: &Application, arguments: &[u8]) -> Result<CallToolResult> {
    let input: SummaryInput = decode_json(arguments)?;
    input.validate()?;
    let tool = ActivityTool::StudySummary;
    let (scope, result) = match app.study_summary(&input) {
        Ok(summary) => {
            let mut scope = ActivityScope::default();
            for run in &summary.runs {
                scope
                    .studies
                    .insert(run.provenance.resolved_study.sha256.clone());
            }
            let run_ids = summary.runs.iter().map(|run| &run.run_id).collect();
            let result = summary
                .to_bytes()
                .and_then(|bytes| response(run_ids, &bytes));
            (scope, result)
        }
        Err(error) => {
            let scope = activity_studies(app, tool, &serde_json::to_value(input)?, None);
            (scope, Err(error))
        }
    };
    crate::activity::record_scope(app, scope, tool, None, &result)?;
    result
}

fn response(run_ids: Vec<&RunId>, bytes: &[u8]) -> Result<CallToolResult> {
    let mut receipt = SummaryReceipt {
        run_ids,
        media_type: "application/json",
        size_bytes: bytes.len(),
        sha256: Sha256::new(&format!("{:x}", Hasher::digest(bytes)))?,
        content: None,
        retrieve: None,
    };
    if bytes.len() < MCP_RESPONSE_LIMIT {
        receipt.content = Some(std::str::from_utf8(bytes).map_err(io::Error::other)?);
        if let Ok(inline) = limits::structured(serde_json::to_value(&receipt)?) {
            return Ok(inline);
        }
        receipt.content = None;
    }
    receipt.retrieve = Some(RETRIEVE);
    limits::structured(serde_json::to_value(receipt)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measured_wire_size_selects_local_retrieval() {
        // The UTF-8 bytes fit on their own, but the SDK sends escaped copies.
        let payload = format!(
            "{{\"message\":\"{}\"}}\n",
            "\\\"".repeat(MCP_RESPONSE_LIMIT / 8)
        );
        assert!(payload.len() < MCP_RESPONSE_LIMIT);
        let id = RunId::new("run-1-2-3").unwrap();
        let reply = response(vec![&id], payload.as_bytes()).unwrap();
        assert!(limits::fits_result(&reply));
        let data = reply.structured_content.unwrap();
        assert_eq!(data["run_ids"], serde_json::json!([id]));
        assert_eq!(data["media_type"], "application/json");
        assert_eq!(data["size_bytes"], payload.len());
        assert_eq!(data["sha256"], format!("{:x}", Hasher::digest(payload)));
        assert_eq!(data["retrieve"], RETRIEVE);
        assert!(data.get("content").is_none());
    }
}

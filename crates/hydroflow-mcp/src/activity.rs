//! Study attribution and outcome capture at the shared MCP tool boundary.
use hydroflow_app::{
    Application, Error, Result,
    activity::{ActivityOutcome, ActivityScope, ActivityTool, activity_studies},
    operations::Operation,
};
use rmcp::model::CallToolResult;
use serde_json::Value;

use crate::{plans::OPERATIONS, schema::Dispatch};

pub(crate) fn record(
    app: &Application,
    dispatch: Dispatch,
    arguments: &Value,
    result: &Result<CallToolResult>,
) -> Result<()> {
    let output = result
        .as_ref()
        .ok()
        .and_then(|call| call.structured_content.as_ref());
    let (tool, arguments, output, plan) = match dispatch {
        Dispatch::Plan => {
            let target = arguments["tool"].as_str().and_then(|name| {
                OPERATIONS
                    .into_iter()
                    .find(|operation| operation.name() == name)
            });
            (
                target.and_then(activity_tool),
                &arguments["arguments"],
                output.and_then(|out| out.pointer("/preview/source")),
                true,
            )
        }
        Dispatch::Operation(operation) if OPERATIONS.contains(&operation) => {
            let submitted = arguments.get("arguments").unwrap_or(arguments);
            (activity_tool(operation), submitted, output, false)
        }
        Dispatch::Operation(operation) => (activity_tool(operation), arguments, output, false),
        Dispatch::StudySummary => return Ok(()), // The summary records its verified identities directly.
        Dispatch::StudyActivity => return Ok(()),
    };
    let Some(tool) = tool else {
        return Ok(());
    };
    let (record_tool, planned_tool) = if plan {
        (ActivityTool::Plan, Some(tool))
    } else {
        (tool, None)
    };
    let scope = activity_studies(app, tool, arguments, output);
    record_scope(app, scope, record_tool, planned_tool, result)
}

pub(crate) fn record_scope(
    app: &Application,
    scope: ActivityScope,
    record_tool: ActivityTool,
    planned_tool: Option<ActivityTool>,
    result: &Result<CallToolResult>,
) -> Result<()> {
    let outcome = if result
        .as_ref()
        .is_ok_and(|call| call.is_error != Some(true))
    {
        ActivityOutcome::Ok
    } else {
        ActivityOutcome::Error
    };
    let mut failed = scope.storage_error.is_some();
    for digest in scope.studies {
        failed |= app
            .record_activity(&digest, record_tool, planned_tool, outcome)
            .is_err();
    }
    if failed {
        return Err(Error::Conflict(
            "Study activity could not be recorded. Check the operation state before retrying."
                .into(),
        ));
    }
    Ok(())
}

fn activity_tool(operation: Operation) -> Option<ActivityTool> {
    Some(match operation {
        Operation::Validate => ActivityTool::Validate,
        Operation::Estimate => ActivityTool::Estimate,
        Operation::Variant => ActivityTool::Variant,
        Operation::Launch => ActivityTool::Launch,
        Operation::Resume => ActivityTool::Resume,
        Operation::ExportSeries => ActivityTool::ExportSeries,
        Operation::Cancel => ActivityTool::Cancel,
        Operation::Monitor => ActivityTool::Monitor,
        Operation::Inspect => ActivityTool::Inspect,
        Operation::ReadPlace => ActivityTool::ReadPlace,
        Operation::Compare => ActivityTool::Compare,
        Operation::CampaignLaunch => ActivityTool::CampaignLaunch,
        Operation::CampaignResult => ActivityTool::CampaignResult,
        _ => return None,
    })
}

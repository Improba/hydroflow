use crate::{ApiError, Service, exports, openapi, streams};
use axum::{
    Json,
    body::Bytes,
    extract::{Path, RawQuery, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{MethodFilter, MethodRouter, on},
};
use hydroflow_app::{
    Error, LaunchPolicy, Target, codes_in,
    operations::{Operation, launch_on, list_response},
};
use hydroflow_model::manifest::{RunId, Sha256};
use serde_json::{Value, json};

pub fn method(op: Operation) -> MethodFilter {
    match op.method() {
        "GET" => MethodFilter::GET,
        "POST" => MethodFilter::POST,
        _ => unreachable!("unsupported method in registry"),
    }
}

pub fn route(op: Operation) -> MethodRouter<Service> {
    match op {
        Operation::Launch => on(method(op), launch),
        Operation::Events => on(method(op), events),
        Operation::Field => on(method(op), field),
        Operation::DownloadExport => on(method(op), exports::download),
        Operation::Inspect
        | Operation::Monitor
        | Operation::Cancel
        | Operation::Resume
        | Operation::CampaignResult => {
            let (key, kind) = if op == Operation::CampaignResult {
                ("campaign_id", "campaign")
            } else {
                ("run_id", "run")
            };
            let handler = move |State(service): State<Service>,
                                Path(id): Path<String>,
                                body: Bytes| async move {
                if !body.is_empty() {
                    return Err(ApiError::from(Error::invalid(format!(
                        "use the {kind} ID in the path only"
                    ))));
                }
                invoke(service, op, json!({key:id}).to_string().into_bytes()).await
            };
            on(method(op), handler)
        }
        _ => on(
            method(op),
            move |State(service): State<Service>, body: Bytes| async move {
                invoke(service, op, body.to_vec()).await
            },
        ),
    }
}

async fn launch(
    State(service): State<Service>,
    RawQuery(query): RawQuery,
    body: Bytes,
) -> Result<Response, ApiError> {
    let target = match query.as_deref() {
        None | Some("" | "target=cpu") => Target::Cpu,
        Some("target=cuda") => Target::Cuda,
        _ => {
            return Err(
                Error::invalid("use one query parameter: target=cpu or target=cuda").into(),
            );
        }
    };
    let launched = tokio::task::spawn_blocking(move || {
        launch_on(&service.app, &body, LaunchPolicy::Fresh, target)
    })
    .await??;
    Ok((success_status(Operation::Launch), Json(launched)).into_response())
}

pub async fn invoke(service: Service, op: Operation, bytes: Vec<u8>) -> Result<Response, ApiError> {
    let value = tokio::task::spawn_blocking(move || -> Result<_, ApiError> {
        let mut response = if op == Operation::List {
            list_response(&service.index.refresh(&service.app)?, &bytes)?
        } else {
            op.invoke(&service.app, &bytes, LaunchPolicy::Fresh)?
        };
        add_codes(op, &mut response);
        Ok(response)
    })
    .await??;
    Ok((success_status(op), Json(value)).into_response())
}

/// Gives the codes of the sentences to the responses that can carry them.
pub(crate) fn add_codes(op: Operation, response: &mut Value) {
    let codes = codes_in(response);
    if openapi::CODED.contains(&op) && !codes.is_empty() {
        response["codes"] = json!(codes);
    }
}

pub(crate) fn success_status(op: Operation) -> StatusCode {
    if matches!(
        op,
        Operation::Launch | Operation::Cancel | Operation::Resume | Operation::CampaignLaunch
    ) {
        StatusCode::ACCEPTED
    } else {
        StatusCode::OK
    }
}

async fn events(
    State(service): State<Service>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    streams::events(service.app, RunId::new(&id).map_err(Error::from)?).await
}

async fn field(
    State(service): State<Service>,
    Path((id, digest)): Path<(String, String)>,
) -> Result<Response, ApiError> {
    streams::field(
        service.app,
        RunId::new(&id).map_err(Error::from)?,
        Sha256::new(&digest).map_err(Error::from)?,
    )
    .await
}

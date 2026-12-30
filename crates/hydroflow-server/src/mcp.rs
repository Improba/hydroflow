//! Serve the same registered tools as stdio through the SDK's HTTP transport.
use std::sync::Arc;

use axum::{
    Json, Router,
    body::{Body, HttpBody, to_bytes},
    extract::Request,
    http::{Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use hydroflow_app::{Application, decode_json};
use hydroflow_mcp::{
    HydroTools, MCP_RESPONSE_LIMIT, bound_rpc_error, oversized_rpc_response, request_id_error,
};
use rmcp::{
    ErrorData,
    model::{JsonRpcError, RequestId},
    transport::streamable_http_server::{
        session::local::LocalSessionManager,
        tower::{StreamableHttpServerConfig, StreamableHttpService},
    },
};
use serde::Deserialize;

const LIMIT: usize = 2 * 1024 * 1024;

pub fn router(app: Application) -> Router {
    let tools = HydroTools::new(app);
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_max_request_body_bytes(LIMIT);
    let service = StreamableHttpService::new(
        move || Ok(tools.clone()),
        Arc::new(LocalSessionManager::default()),
        config,
    );
    Router::new()
        .route_service("/mcp", service)
        .route_layer(middleware::from_fn(check_envelope))
}

#[derive(Deserialize)]
struct Envelope {
    id: Option<RequestId>,
}

// Check every object before a JSON-RPC decoder can discard duplicate keys.
// Pass on the original bytes so integer token spelling survives validation.
async fn check_envelope(req: Request, next: Next) -> Response {
    if req.method() != Method::POST {
        return next.run(req).await;
    }
    let (parts, body) = req.into_parts();
    let Ok(bytes) = to_bytes(body, LIMIT).await else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };
    let id = envelope_id(&bytes);
    if let Some(error) = id.as_ref().and_then(request_id_error) {
        return (StatusCode::BAD_REQUEST, Json(error)).into_response();
    }
    if let Err(why) = decode_json::<serde::de::IgnoredAny>(&bytes) {
        let error = JsonRpcError::new(id, ErrorData::invalid_request(why.to_string(), None));
        return (StatusCode::BAD_REQUEST, Json(bound_rpc_error(error))).into_response();
    }
    let response = next
        .run(Request::from_parts(parts, Body::from(bytes)))
        .await;
    bound_sdk_response(response).await
}

fn envelope_id(bytes: &[u8]) -> Option<RequestId> {
    serde_json::from_slice::<Envelope>(bytes)
        .ok()
        .and_then(|envelope| envelope.id)
}

async fn bound_sdk_response(response: Response) -> Response {
    // The SDK emits JSON responses as fixed-size bodies. Leave streams and
    // responses already within budget alone.
    let Some(size) = response.body().size_hint().exact() else {
        return response;
    };
    if size <= MCP_RESPONSE_LIMIT as u64
        || response
            .headers()
            .get(header::CONTENT_TYPE)
            .is_none_or(|value| value != "application/json")
    {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let Ok(bytes) = to_bytes(body, size as usize).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let error = match serde_json::from_slice::<JsonRpcError>(&bytes) {
        Ok(error) => bound_rpc_error(error),
        Err(_) => oversized_rpc_response(envelope_id(&bytes)),
    };
    parts.headers.remove(header::CONTENT_LENGTH);
    let body = Json(error).into_response().into_body();
    Response::from_parts(parts, body)
}

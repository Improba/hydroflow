//! Serve the same registered tools as stdio through the SDK's HTTP transport.
use std::sync::Arc;

use axum::{
    Json, Router,
    body::{Body, to_bytes},
    extract::Request,
    http::{Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use hydroflow_app::{Application, decode_json};
use hydroflow_mcp::HydroTools;
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager,
    tower::{StreamableHttpServerConfig, StreamableHttpService},
};
use serde::Deserialize;
use serde_json::{Value, json};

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
    id: Value,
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
    if let Err(why) = decode_json::<serde::de::IgnoredAny>(&bytes) {
        let id = serde_json::from_slice::<Envelope>(&bytes)
            .ok()
            .map(|envelope| envelope.id)
            .filter(|v| v.is_i64() || v.is_string());
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "jsonrpc":"2.0","id":id,
                "error":{"code":-32600,"message":why.to_string()}
            })),
        )
            .into_response();
    }
    next.run(Request::from_parts(parts, Body::from(bytes)))
        .await
}

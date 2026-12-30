//! Loopback HTTP adapter. Run directories remain the source of truth.
mod errors;
mod exports;
mod files;
mod index;
mod mcp;
pub mod openapi;
mod runs;
mod streams;
mod studies;
mod studio;

use axum::{
    Router,
    extract::{DefaultBodyLimit, Request},
    http::{Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use hydroflow_app::{Application, operations::Operation};
use std::{io, net::Ipv4Addr, path::PathBuf, sync::Arc};
use tokio::net::TcpListener;

pub use errors::ApiError;
use index::Index;

const MAX_REQUEST_BODY_BYTES: usize = 2 * 1024 * 1024;

#[derive(Clone)]
struct Service {
    app: Application,
    index: Arc<Index>,
}

/// The executable deliberately has no public bind-address option.
pub async fn serve(app: Application, port: u16) -> io::Result<()> {
    serve_with_studio(app, port, None).await
}

/// Serve a trusted, built Studio directory alongside the API.
pub async fn serve_with_studio(
    app: Application,
    port: u16,
    directory: Option<PathBuf>,
) -> io::Result<()> {
    serve_with_studio_cache(app, port, directory, None).await
}

/// Serve Studio with an optional operator-selected registered terrain cache.
pub async fn serve_with_studio_cache(
    app: Application,
    port: u16,
    directory: Option<PathBuf>,
    terrain_cache: Option<PathBuf>,
) -> io::Result<()> {
    let studio = if let Some(directory) = directory {
        let app = app.clone();
        Some(
            tokio::task::spawn_blocking(move || studio::router(app, &directory, terrain_cache))
                .await??,
        )
    } else {
        None
    };
    let source = app.clone();
    let index = tokio::task::spawn_blocking(move || Index::open(&source))
        .await?
        .map_err(|_| {
            io::Error::other("cannot open the local run index, check the root and other servers")
        })?;
    let state = Service {
        app,
        index: Arc::new(index),
    };
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
    let address = listener.local_addr()?;
    let mut routes = Router::<Service>::new();
    for &op in Operation::ALL {
        let handler = match op {
            Operation::Validate => studies::validate(op),
            _ => runs::route(op),
        };
        routes = routes.route(op.path(), handler);
    }
    let router = routes
        .route(
            "/api/v1/openapi.json",
            get(|| async { axum::Json(openapi::document()) }),
        )
        .with_state(state.clone())
        .merge(mcp::router(state.app));
    let router = if let Some(studio) = studio {
        router.merge(studio)
    } else {
        router
    };
    let router = router
        .layer(DefaultBodyLimit::max(MAX_REQUEST_BODY_BYTES))
        .layer(middleware::from_fn(local_request));
    println!("http://{address}");
    axum::serve(listener, router).await
}

async fn local_request(req: Request, next: Next) -> Response {
    let headers = req.headers();
    let host = headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or_default();
    let local = host
        .parse::<axum::http::uri::Authority>()
        .is_ok_and(|a| matches!(a.host(), "127.0.0.1" | "localhost") && !host.contains('@'));
    if !local
        || headers.get_all(header::HOST).iter().count() != 1
        || headers.get_all(header::ORIGIN).iter().any(|origin| {
            origin
                .to_str()
                .ok()
                .is_none_or(|value| value != format!("http://{host}"))
        })
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let path_only = matches!(
        req.uri().path().rsplit('/').next(),
        Some("cancel" | "resume")
    );
    if req.method() == Method::POST
        && !path_only
        && !headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| {
                v.split(';')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .eq_ignore_ascii_case("application/json")
            })
    {
        return StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response();
    }
    let mut response = next.run(req).await;
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    response
}

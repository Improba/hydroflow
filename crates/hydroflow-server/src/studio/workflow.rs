use axum::{
    Json,
    body::Bytes,
    extract::State,
    http::HeaderMap,
    response::Response,
    routing::{MethodRouter, post},
};
use hydroflow_app::{
    Error, LaunchPolicy,
    operations::{Operation, launch_checked},
};
use hydroflow_model::manifest::Sha256;
use tokio::task::spawn_blocking;

use super::{Studio, size};
use crate::{
    ApiError,
    runs::{add_codes, success_status},
};

pub fn check(operation: Operation) -> MethodRouter<Studio> {
    post(move |State(state): State<Studio>, body: Bytes| async move {
        spawn_blocking(move || {
            size::check_study(&body)?;
            let mut response = operation.invoke(&state.app, &body, LaunchPolicy::Fresh)?;
            add_codes(operation, &mut response);
            Ok::<_, ApiError>(Json(response))
        })
        .await?
    })
}

pub async fn launch(
    State(state): State<Studio>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, ApiError> {
    use axum::response::IntoResponse;

    const HEADER: &str = "x-hydroflow-study-sha256";
    let mut values = headers.get_all(HEADER).iter();
    let digest = values
        .next()
        .filter(|_| values.next().is_none())
        .and_then(|value| value.to_str().ok())
        .and_then(|value| Sha256::new(value).ok())
        .ok_or_else(|| {
            Error::invalid("send the validated study digest in X-HydroFlow-Study-SHA256")
        })?;
    let launched = spawn_blocking(move || {
        size::check_study(&body)?;
        launch_checked(&state.app, &body, &digest)
    })
    .await??;
    Ok((success_status(Operation::Launch), Json(launched)).into_response())
}

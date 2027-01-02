use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use hydroflow_app::{Error, codes};
use serde_json::json;
use std::io;

pub struct ApiError(StatusCode, String);

impl From<Error> for ApiError {
    fn from(error: Error) -> Self {
        match error {
            Error::Invalid(message) => Self(StatusCode::BAD_REQUEST, message),
            Error::NotFound(message) => Self(StatusCode::NOT_FOUND, message),
            Error::Conflict(message) => Self(StatusCode::CONFLICT, message),
            Error::Timeout => Self(StatusCode::REQUEST_TIMEOUT, error.to_string()),
            Error::Storage(_) => Self::archive(),
            Error::Io(_) | Error::Json(_) => Self::internal(),
        }
    }
}

impl ApiError {
    fn archive() -> Self {
        Self(
            StatusCode::CONFLICT,
            "Run archive verification failed".into(),
        )
    }
    pub(crate) fn internal() -> Self {
        Self(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Local operation failed".into(),
        )
    }
}
impl From<io::Error> for ApiError {
    fn from(_: io::Error) -> Self {
        Self::internal()
    }
}
impl From<tokio::task::JoinError> for ApiError {
    fn from(_: tokio::task::JoinError) -> Self {
        Self::internal()
    }
}
impl From<hydroflow_store::Error> for ApiError {
    fn from(_: hydroflow_store::Error) -> Self {
        Self::archive()
    }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let codes = codes([self.1.as_str()]);
        let mut body = json!({"message":self.1});
        if !codes.is_empty() {
            body["codes"] = json!(codes);
        }
        (self.0, Json(body)).into_response()
    }
}

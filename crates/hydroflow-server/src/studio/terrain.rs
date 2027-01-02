use axum::{Json, body::Bytes, extract::State};
use hydroflow_app::{Error, IgnTerrain, ImportedDomain, decode_json};
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::task::spawn_blocking;

use super::Studio;
use crate::ApiError;

pub async fn imported(
    State(state): State<Studio>,
    body: Bytes,
) -> Result<Json<ImportedDomain>, ApiError> {
    spawn_blocking(move || {
        let request = decode_request(&body)?;
        Ok(Json(state.app.imported_terrain_domain(request)?))
    })
    .await?
}

pub async fn map(State(state): State<Studio>, body: Bytes) -> Result<Json<Value>, ApiError> {
    spawn_blocking(move || Ok(Json(state.app.terrain_map(decode_request(&body)?)?))).await?
}

pub async fn ign(State(state): State<Studio>, body: Bytes) -> Result<Json<IgnTerrain>, ApiError> {
    spawn_blocking(move || {
        let request = decode_request(&body)?;
        Ok(Json(
            state
                .app
                .ign_terrain_domain(&state.terrain_cache, request)?,
        ))
    })
    .await?
}

fn decode_request<T: DeserializeOwned>(body: &[u8]) -> Result<T, Error> {
    if !body.trim_ascii_start().starts_with(b"{") {
        return Err(Error::invalid(
            "send the terrain selection as a JSON object",
        ));
    }
    decode_json(body)
}

use axum::{
    Json,
    body::Bytes,
    extract::{Path, State},
    http::header,
    response::{IntoResponse, Response},
};
use hydroflow_app::{
    Error, RunArchive, decode_json,
    export::{
        peaks::{PeakField, PeakMap, reduce_peak},
        readings::{ProfileInput, SeriesInput, sample_profile, sample_series},
    },
};
use hydroflow_model::manifest::RunId;
use serde::de::DeserializeOwned;
use tokio::task::spawn_blocking;

use super::Studio;
use crate::ApiError;

async fn sample(
    state: Studio,
    id: String,
    operation: impl FnOnce(&RunArchive) -> Result<Response, Error> + Send + 'static,
) -> Result<Response, ApiError> {
    let run_id = RunId::new(&id).map_err(Error::from)?;
    // Keep the permit in the worker, even when the browser cancels its request.
    let permit = (state.sampling.clone())
        .acquire_owned()
        .await
        .map_err(|_| Error::Conflict("result sampling has stopped".into()))?;
    let result = spawn_blocking(move || {
        let _permit = permit;
        let archive = state.archive(&run_id)?;
        operation(&archive).inspect_err(|_| state.archives.forget(&run_id))
    })
    .await??;
    Ok(result)
}

fn input<T: DeserializeOwned>(body: &[u8]) -> Result<T, Error> {
    if !body.trim_ascii_start().starts_with(b"{") {
        return Err(Error::invalid("send a result selection as a JSON object"));
    }
    decode_json(body)
}

pub async fn series(
    State(state): State<Studio>,
    Path(id): Path<String>,
    body: Bytes,
) -> Result<Response, ApiError> {
    let selection: SeriesInput = input(&body)?;
    sample(state, id, move |archive| {
        Ok(Json(sample_series(archive, &selection)?).into_response())
    })
    .await
}

pub async fn profile(
    State(state): State<Studio>,
    Path(id): Path<String>,
    body: Bytes,
) -> Result<Response, ApiError> {
    let selection: ProfileInput = input(&body)?;
    sample(state, id, move |archive| {
        Ok(Json(sample_profile(archive, &selection)?).into_response())
    })
    .await
}

pub async fn peaks(
    State(state): State<Studio>,
    Path((id, field)): Path<(String, String)>,
) -> Result<Response, ApiError> {
    let quantity = match field.as_str() {
        "depth" => PeakField::Depth,
        "speed" => PeakField::Speed,
        _ => return Err(Error::NotFound("unknown peak field".into()).into()),
    };
    sample(state, id, move |archive| {
        encode(reduce_peak(archive, quantity)?)
    })
    .await
}

fn encode(map: PeakMap) -> Result<Response, Error> {
    let metadata = serde_json::to_vec(&map.metadata)?;
    let len =
        u32::try_from(metadata.len()).map_err(|_| Error::invalid("peak metadata too large"))?;
    let mut buffer = Vec::with_capacity(4 + metadata.len() + 9 * map.values.len());
    buffer.extend_from_slice(&len.to_le_bytes());
    buffer.extend_from_slice(&metadata);
    for value in map.values {
        buffer.extend_from_slice(&value.to_le_bytes());
    }
    buffer.extend(map.states.into_iter().map(|state| state as u8));
    Ok(([(header::CONTENT_TYPE, "application/octet-stream")], buffer).into_response())
}

use axum::{
    Json,
    extract::{Path, State},
    http::header,
    response::{IntoResponse, Response},
};
use hydroflow_app::{
    Codes, Error, codes,
    export::{ResultQuality, result_quality},
};
use hydroflow_model::{
    manifest::{RunId, RunManifest},
    study::{FieldName, Study},
};
use serde::{Deserialize, Serialize, de::value::StrDeserializer};
use sha2::{Digest, Sha256};
use tokio::task::spawn_blocking;

use super::Studio;
use crate::ApiError;

#[derive(Serialize)]
struct Metadata<'a> {
    study: &'a Study,
    manifest: &'a RunManifest,
    quality: ResultQuality,
    frame_count: usize,
    period_s: u32,
    /// Of the warnings in the manifest. The archive only holds the sentences.
    #[serde(skip_serializing_if = "Codes::is_empty")]
    codes: Codes,
}

pub async fn metadata(
    State(state): State<Studio>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    let id = RunId::new(&id).map_err(Error::from)?;
    spawn_blocking(move || {
        // Every opening verifies the whole run again.
        state.archives.forget(&id);
        let archive = state.archive(&id)?;
        Ok(Json(Metadata {
            study: archive.study(),
            manifest: archive.manifest(),
            quality: result_quality(archive.manifest()),
            frame_count: archive.fields().map_or(0, |fields| fields.frame_count()),
            period_s: archive.study().period_s(),
            codes: codes((archive.manifest().warnings.iter()).map(|warning| warning.as_str())),
        })
        .into_response())
    })
    .await?
}

pub async fn frame(
    State(state): State<Studio>,
    Path((id, index, field)): Path<(String, String, String)>,
) -> Result<Response, ApiError> {
    let id = RunId::new(&id).map_err(Error::from)?;
    let missing = || Error::NotFound("no field slice at this frame in the run".into());
    let index = index
        .parse::<usize>()
        .ok()
        .filter(|value| value.to_string() == index)
        .ok_or_else(missing)?;
    let field = FieldName::deserialize(StrDeserializer::<serde::de::value::Error>::new(&field))
        .map_err(|_| missing())?;
    spawn_blocking(move || {
        let archive = state.archive(&id)?;
        let fields = archive.fields().ok_or_else(missing)?;
        if index >= fields.frame_count()
            || !archive
                .study()
                .outputs
                .fields
                .iter()
                .any(|entry| entry.name == field)
        {
            return Err(missing().into());
        }
        let values =
            (fields.read_frame(field, index)).inspect_err(|_| state.archives.forget(&id))?;
        let mut bytes = Vec::with_capacity(values.len() * size_of::<f64>());
        for value in values {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        let tag = format!("\"{:x}\"", Sha256::digest(&bytes));
        Ok((
            [
                (header::CONTENT_TYPE, "application/octet-stream"),
                (header::ETAG, &tag),
            ],
            bytes,
        )
            .into_response())
    })
    .await?
}

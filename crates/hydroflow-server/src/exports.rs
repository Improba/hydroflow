use std::io;

use axum::{
    body::{Body, Bytes},
    extract::{Path, State},
    http::{HeaderValue, header},
    response::{IntoResponse, Response},
};
use hydroflow_app::Error;
use hydroflow_model::manifest::{RunId, Sha256};
use tokio::{
    fs::File,
    io::{AsyncReadExt, Take},
    sync::mpsc,
    task::spawn_blocking,
};
use tokio_stream::wrappers::ReceiverStream;

use crate::{ApiError, Service, streams::QUALITY_HEADER};

pub async fn download(
    State(service): State<Service>,
    Path((id, digest)): Path<(String, String)>,
) -> Result<Response, ApiError> {
    let id = RunId::new(&id).map_err(Error::from)?;
    let digest = Sha256::new(&digest).map_err(Error::from)?;
    let (artifact, file) = spawn_blocking(move || service.app.open_export(&id, &digest)).await??;
    let size = artifact.size_bytes.get();
    let (sender, receiver) = mpsc::channel(2);
    tokio::spawn(send_bytes(File::from_std(file).take(size), sender));
    let mut response = Body::from_stream(ReceiverStream::new(receiver)).into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, header_value(&artifact.media_type)?);
    headers.insert(header::CONTENT_LENGTH, header_value(&size.to_string())?);
    headers.insert(
        header::CONTENT_DISPOSITION,
        header_value(&format!("attachment; filename=\"{}\"", artifact.filename))?,
    );
    headers.insert(
        header::ETAG,
        header_value(&format!("\"{}\"", artifact.sha256.as_str()))?,
    );
    headers.insert(
        QUALITY_HEADER,
        HeaderValue::from_static(artifact.quality.as_str()),
    );
    Ok(response)
}

fn header_value(value: &str) -> Result<HeaderValue, ApiError> {
    value.parse().map_err(|_| ApiError::internal())
}

async fn send_bytes(mut file: Take<File>, sender: mpsc::Sender<io::Result<Bytes>>) {
    const CHUNK_SIZE: u64 = 64 * 1024;
    while file.limit() > 0 {
        let Ok(slot) = sender.reserve().await else {
            return;
        };
        let mut bytes = vec![0; file.limit().min(CHUNK_SIZE) as usize];
        let result = file
            .read_exact(&mut bytes)
            .await
            .map(|_| Bytes::from(bytes));
        let failed = result.is_err();
        slot.send(result);
        if failed {
            return;
        }
    }
}

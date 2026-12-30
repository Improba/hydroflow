use std::{
    convert::Infallible,
    fs::File,
    io::{self, BufRead, BufReader, Read, Seek, SeekFrom},
    path::Path,
    time::Duration,
};

use axum::{
    http::header::{CONTENT_TYPE, ETAG, HeaderName, HeaderValue},
    response::{
        IntoResponse, Response, Sse,
        sse::{Event, KeepAlive},
    },
};
use hydroflow_app::{
    Application, Error, RunEvent,
    export::{ResultQuality, result_quality},
};
use hydroflow_model::manifest::{ArtefactKind, RunId, RunState, Sha256};
use serde::Serialize;
use sha2::{Digest, Sha256 as Hasher};
use tokio::{sync::mpsc, task::spawn_blocking};
use tokio_stream::wrappers::ReceiverStream;

use crate::{ApiError, files::open_regular};

pub const QUALITY_HEADER: HeaderName = HeaderName::from_static("hydroflow-result-quality");

pub async fn field(app: Application, id: RunId, digest: Sha256) -> Result<Response, ApiError> {
    let (bytes, tag, quality) = spawn_blocking(move || read_field(&app, &id, &digest)).await??;
    let mut response = (
        [(CONTENT_TYPE, "application/octet-stream"), (ETAG, &tag)],
        bytes,
    )
        .into_response();
    response
        .headers_mut()
        .insert(QUALITY_HEADER, HeaderValue::from_static(quality.as_str()));
    Ok(response)
}

fn read_field(
    app: &Application,
    id: &RunId,
    digest: &Sha256,
) -> Result<(Vec<u8>, String, ResultQuality), ApiError> {
    let archive = app.archive(id)?;
    // The verified Zarr layout allows only metadata and chunks under fields/.
    let chunk = archive
        .manifest()
        .artefacts
        .iter()
        .find(|entry| {
            entry.kind == ArtefactKind::Field
                && entry.sha256 == *digest
                && !Path::new(entry.path.as_str()).ends_with("zarr.json")
        })
        .ok_or_else(|| Error::NotFound("no field chunk with this SHA-256 in the run".into()))?;
    let size = chunk.size_bytes.get();
    let path = Path::new(id.as_str()).join(chunk.path.as_str());
    let mut bytes = Vec::new();
    open_regular(app.root(), &path)
        .map_err(hydroflow_store::Error::from)?
        .take(size + 1)
        .read_to_end(&mut bytes)
        .map_err(hydroflow_store::Error::from)?;
    let actual = format!("{:x}", Hasher::digest(&bytes));
    if bytes.len() as u64 != size || actual != digest.as_str() {
        return Err(hydroflow_store::Error::Invalid(
            "field chunk differs from its manifest entry".into(),
        )
        .into());
    }
    Ok((
        bytes,
        format!("\"{actual}\""),
        result_quality(archive.manifest()),
    ))
}

pub async fn events(app: Application, id: RunId) -> Result<Response, ApiError> {
    let batch = next_batch(app.clone(), id.clone(), Cursor::default()).await?;
    let (sender, receiver) = mpsc::channel(32);
    tokio::spawn(send_events(app, id, batch, sender));
    Ok(Sse::new(ReceiverStream::new(receiver))
        .keep_alive(KeepAlive::default())
        .into_response())
}

const POLL_INTERVAL: Duration = Duration::from_millis(100);
const BATCH_SIZE: usize = 256;

#[derive(Default)]
struct Cursor {
    bytes: u64,
    lines: usize,
    archive: Option<(BufReader<File>, StateEvent)>,
}

struct Batch {
    events: Vec<RunEvent>,
    cursor: Cursor,
    state: Option<StateEvent>,
}

#[derive(Clone, Copy, Serialize)]
struct StateEvent {
    state: RunState,
    quality: ResultQuality,
}

async fn send_events(
    app: Application,
    id: RunId,
    mut batch: Batch,
    sender: mpsc::Sender<Result<Event, Infallible>>,
) {
    loop {
        let had_events = !batch.events.is_empty();
        for event in batch.events {
            let name = if event.warning.is_some() {
                "warning"
            } else {
                "progress"
            };
            if sender.send(Ok(json_event(name, event))).await.is_err() {
                return;
            }
        }
        if let Some(state) = batch.state {
            let _ = sender.send(Ok(json_event("state", state))).await;
            return;
        }

        if !had_events {
            tokio::select! {
                () = sender.closed() => return,
                () = tokio::time::sleep(POLL_INTERVAL) => (),
            }
        }
        if sender.is_closed() {
            return;
        }
        match next_batch(app.clone(), id.clone(), batch.cursor).await {
            Ok(next) => batch = next,
            Err(_) => {
                let error = serde_json::json!({"message": "run event stream could not be read"});
                let _ = sender.send(Ok(json_event("error", error))).await;
                return;
            }
        }
    }
}

fn json_event(name: &str, data: impl Serialize) -> Event {
    Event::default()
        .event(name)
        .json_data(data)
        .expect("run event payloads are JSON serializable")
}

async fn next_batch(app: Application, id: RunId, cursor: Cursor) -> Result<Batch, ApiError> {
    spawn_blocking(move || read_batch(&app, &id, cursor)).await?
}

fn read_batch(app: &Application, id: &RunId, cursor: Cursor) -> Result<Batch, ApiError> {
    if cursor.archive.is_some() {
        return terminal_batch(app, id, cursor);
    }
    let published = app.root().join(id.as_str());
    if published.try_exists()? || app.inspect(id)?.state.is_terminal() {
        return terminal_batch(app, id, cursor);
    }

    let live = Path::new(".active").join(id.as_str());
    if app.root().join(&live).join("error").try_exists()? {
        // Publication can race with the inspection or an old error marker.
        return terminal_batch(app, id, cursor);
    }
    let file = match open_regular(app.root(), &live.join("events.jsonl")) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound && published.try_exists()? => {
            return terminal_batch(app, id, cursor);
        }
        Err(error) => return Err(error.into()),
    };

    let mut reader = BufReader::new(file);
    reader.seek(SeekFrom::Start(cursor.bytes))?;
    let mut cursor = cursor;
    let mut line = Vec::new();
    let mut events = Vec::new();
    while events.len() < BATCH_SIZE {
        line.clear();
        let size = reader.read_until(b'\n', &mut line)?;
        if !line.ends_with(b"\n") {
            break;
        }
        let event = serde_json::from_slice(&line)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        events.push(event);
        cursor.bytes += size as u64;
        cursor.lines += 1;
    }
    Ok(Batch {
        events,
        cursor,
        state: None,
    })
}

fn terminal_batch(app: &Application, id: &RunId, mut cursor: Cursor) -> Result<Batch, ApiError> {
    if cursor.archive.is_none() {
        let archive = app.archive(id)?;
        let log = archive
            .manifest()
            .artefacts
            .iter()
            .find(|a| a.path.as_str() == "events.jsonl")
            .ok_or_else(|| io::Error::other("missing event inventory"))?;
        let mut file = open_regular(archive.path(), Path::new("events.jsonl"))?;
        let mut digest = Hasher::new();
        let size = io::copy(
            &mut std::io::Read::by_ref(&mut file).take(log.size_bytes.get() + 1),
            &mut digest,
        )?;
        if size != log.size_bytes.get() || format!("{:x}", digest.finalize()) != log.sha256.as_str()
        {
            return Err(hydroflow_store::Error::Invalid("event digest changed".into()).into());
        }
        file.rewind()?;
        let mut reader = BufReader::new(file);
        // Delivery order is stable across publication. Skip the already delivered lines.
        for _ in 0..cursor.lines {
            if reader.skip_until(b'\n')? == 0 {
                return Err(io::Error::other("archive is missing published run events").into());
            }
        }
        cursor.archive = Some((
            reader,
            StateEvent {
                state: archive.manifest().state,
                quality: result_quality(archive.manifest()),
            },
        ));
    }
    let (reader, terminal) = cursor.archive.as_mut().expect("verified event log");
    let mut events = Vec::new();
    let mut line = Vec::new();
    let mut state = None;
    while events.len() < BATCH_SIZE {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            state = Some(*terminal);
            break;
        }
        let event = serde_json::from_slice(&line)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        events.push(event);
    }
    Ok(Batch {
        events,
        cursor,
        state,
    })
}

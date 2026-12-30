use std::{
    fs::File,
    io::{self, Read},
    path::{Path, PathBuf},
};

use axum::{
    extract::{Path as RoutePath, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};

use super::Studio;
use crate::files::{open_directory, open_regular_at};

const CSP: &str = concat!(
    "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; ",
    "img-src 'self' blob: data:; font-src 'self'; ",
    "connect-src 'self' https://data.geopf.fr/wms-r; ",
    "base-uri 'none'; form-action 'none'; frame-ancestors 'none'"
);

pub struct StudioFiles(File);

impl StudioFiles {
    pub fn open(path: &Path, run_root: &Path) -> io::Result<Self> {
        let path = path.canonicalize()?;
        if path.starts_with(run_root) || run_root.starts_with(&path) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "use separate directories for the built Studio and run root",
            ));
        }
        let directory = open_directory(&path)?;
        open_regular_at(&directory, Path::new("index.html"))?;
        Ok(Self(directory))
    }

    fn read(&self, relative: &Path) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        open_regular_at(&self.0, relative)?.read_to_end(&mut bytes)?;
        Ok(bytes)
    }
}

pub async fn index(State(state): State<Studio>) -> Response {
    serve(
        state,
        PathBuf::from("index.html"),
        "text/html; charset=utf-8",
    )
    .await
}

pub async fn notices(State(state): State<Studio>) -> Response {
    serve(
        state,
        PathBuf::from("THIRD-PARTY-NOTICES.md"),
        "text/plain; charset=utf-8",
    )
    .await
}

pub async fn asset(State(state): State<Studio>, RoutePath(name): RoutePath<String>) -> Response {
    if name.starts_with('.')
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    {
        return StatusCode::NOT_FOUND.into_response();
    }
    let media = match name.rsplit_once('.').map(|(_, extension)| extension) {
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("woff2") => "font/woff2",
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    serve(state, Path::new("assets").join(name), media).await
}

async fn serve(state: Studio, relative: PathBuf, media: &'static str) -> Response {
    match tokio::task::spawn_blocking(move || state.files.read(&relative)).await {
        Ok(Ok(bytes)) => (
            [
                (header::CONTENT_TYPE, media),
                (header::CONTENT_SECURITY_POLICY, CSP),
                (header::REFERRER_POLICY, "no-referrer"),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            bytes,
        )
            .into_response(),
        Ok(Err(_)) => StatusCode::NOT_FOUND.into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

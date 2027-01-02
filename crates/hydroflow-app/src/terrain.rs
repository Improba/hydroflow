//! File import shared by the CLI and the local upload transports.
mod artefacts;
mod cache;
mod studio;
mod zones;

pub(crate) use artefacts::Temporary;
pub use cache::RegisteredTerrainCache;
pub use studio::{
    IgnDomainRequest, IgnTerrain, ImportedDomain, ImportedDomainRequest, MAX_STUDIO_CELLS,
};
pub(crate) use studio::{MISSING_CELLS, select};

pub use zones::with_ground;

use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, Read},
    path::Path,
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use hydroflow_geo::{MAX_INPUT_BYTES, TerrainImportOptions, TerrainReport};
use hydroflow_model::manifest::{RelativePath, Sha256};
use rustix::fs::{CWD, Mode, OFlags, openat};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Application, Error, LaunchPolicy, Result, decode_json};

const MAX_CHUNK_BYTES: usize = 512 * 1024;
const MAX_CHUNK_BASE64: usize = MAX_CHUNK_BYTES.div_ceil(3) * 4;
const MAX_UPLOADS: usize = 4;
const MAX_OPTIONS_BYTES: usize = 16 * 1024;
const UPLOAD_LIFETIME: Duration = Duration::from_secs(10 * 60);

#[derive(Debug, Default)]
pub(crate) struct TerrainImports {
    pending: Mutex<BTreeMap<Sha256, Upload>>,
    importing: Mutex<()>,
}

#[derive(Debug)]
struct Upload {
    size: usize,
    bytes: Vec<u8>,
    updated: Instant,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct TerrainChunk {
    input_sha256: Sha256,
    #[schemars(range(min = 1, max = MAX_INPUT_BYTES))]
    size_bytes: u32,
    #[schemars(range(max = MAX_INPUT_BYTES))]
    offset_bytes: u32,
    #[schemars(length(min = 4, max = MAX_CHUNK_BASE64), extend("contentEncoding" = "base64"))]
    data_base64: String,
}

#[derive(Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct TerrainUpload {
    input_sha256: Sha256,
    #[schemars(range(min = 1, max = MAX_INPUT_BYTES))]
    received_bytes: u32,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct UploadedTerrain {
    input_sha256: Sha256,
    options: TerrainImportOptions,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TerrainImport {
    pub artefact_path: RelativePath,
    pub artefact_sha256: Sha256,
    pub report: TerrainReport,
}

impl Application {
    /// Read paths explicitly supplied by a local CLI operator.
    pub fn import_terrain_file(&self, source: &Path, options: &Path) -> Result<TerrainImport> {
        let _import = self.terrain.acquire_import()?;
        let options = decode_json(&read_file(options, MAX_OPTIONS_BYTES)?)?;
        self.import_terrain(&read_file(source, MAX_INPUT_BYTES)?, &options)
    }

    fn import_terrain(
        &self,
        bytes: &[u8],
        options: &TerrainImportOptions,
    ) -> Result<TerrainImport> {
        let imported = hydroflow_geo::import_terrain(bytes, options)
            .map_err(|error| Error::invalid(error.to_string()))?;
        let (artefact_path, artefact_sha256) = artefacts::publish(&self.root, &imported)?;
        Ok(TerrainImport {
            artefact_path,
            artefact_sha256,
            report: imported.report,
        })
    }
}

impl TerrainImports {
    fn acquire_import(&self) -> Result<MutexGuard<'_, ()>> {
        self.importing.try_lock().map_err(|_| {
            Error::Conflict("terrain import is busy, retry when the current import finishes".into())
        })
    }

    fn uploads(&self) -> Result<MutexGuard<'_, BTreeMap<Sha256, Upload>>> {
        Ok(self
            .pending
            .lock()
            .map_err(|_| io::Error::other("terrain upload state is unavailable"))?)
    }

    fn pending(&self) -> Result<MutexGuard<'_, BTreeMap<Sha256, Upload>>> {
        let mut pending = self.uploads()?;
        pending.retain(|_, upload| upload.updated.elapsed() < UPLOAD_LIFETIME);
        Ok(pending)
    }
}

fn read_file(path: &Path, limit: usize) -> Result<Vec<u8>> {
    // Nonblocking open allows the subsequent regular-file check to reject FIFOs.
    let file = File::from(
        openat(
            CWD,
            path,
            OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(io::Error::from)?,
    );
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(Error::invalid("use a regular file for terrain imports"));
    }
    let too_large = || {
        Error::invalid(format!(
            "terrain import file exceeds the {limit}-byte limit"
        ))
    };
    if metadata.len() > limit as u64 {
        return Err(too_large());
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(too_large());
    }
    Ok(bytes)
}

pub(crate) fn upload_chunk(
    app: &Application,
    input: TerrainChunk,
    _: LaunchPolicy,
) -> Result<TerrainUpload> {
    let size = input.size_bytes as usize;
    let offset = input.offset_bytes as usize;
    if !(1..=MAX_INPUT_BYTES).contains(&size) {
        return Err(Error::invalid(format!(
            "terrain upload size must be 1 to {MAX_INPUT_BYTES} bytes"
        )));
    }
    if input.data_base64.len() > MAX_CHUNK_BASE64 {
        return Err(Error::invalid(
            "terrain upload chunks may contain at most 512 KiB",
        ));
    }
    let chunk = STANDARD
        .decode(input.data_base64)
        .map_err(|_| Error::invalid("use standard padded base64 for terrain upload chunks"))?;
    if !(1..=MAX_CHUNK_BYTES).contains(&chunk.len()) {
        return Err(Error::invalid(
            "terrain upload chunks must contain 1 byte to 512 KiB",
        ));
    }
    let end = offset
        .checked_add(chunk.len())
        .filter(|&end| end <= size)
        .ok_or_else(|| Error::invalid("terrain upload chunk exceeds the declared file size"))?;
    let mut pending = app.terrain.pending()?;
    let upload = match pending.get_mut(&input.input_sha256) {
        Some(upload) => upload,
        None => {
            if offset != 0 {
                return Err(Error::invalid("start the terrain upload at offset zero"));
            }
            let reserved: usize = pending.values().map(|upload| upload.size).sum();
            if pending.len() >= MAX_UPLOADS || reserved + size > MAX_INPUT_BYTES {
                return Err(Error::Conflict("terrain upload capacity is in use, finish a pending upload or retry after it expires".into()));
            }
            pending
                .entry(input.input_sha256.clone())
                .or_insert_with(|| Upload {
                    size,
                    bytes: Vec::with_capacity(size),
                    updated: Instant::now(),
                })
        }
    };
    if upload.size != size {
        return Err(Error::invalid(
            "terrain upload size must match its first chunk",
        ));
    }
    if offset == upload.bytes.len() {
        upload.bytes.extend_from_slice(&chunk);
    } else if upload.bytes.get(offset..end) != Some(chunk.as_slice()) {
        return Err(Error::invalid(format!(
            "send the next terrain chunk at byte {}",
            upload.bytes.len()
        )));
    }
    upload.updated = Instant::now();
    Ok(TerrainUpload {
        input_sha256: input.input_sha256,
        received_bytes: upload.bytes.len() as u32,
    })
}

pub(crate) fn import_uploaded(
    app: &Application,
    input: UploadedTerrain,
    _: LaunchPolicy,
) -> Result<TerrainImport> {
    let _import = app.terrain.acquire_import()?;
    let (digest, options) = checked_options(input)?;
    // The reader verifies the complete assembled bytes before decoding any terrain.
    let bytes = {
        let mut pending = app.terrain.pending()?;
        complete_upload(&pending, &digest)?;
        pending
            .remove(&digest)
            .expect("checked upload under lock")
            .bytes
    };
    app.import_terrain(&bytes, &options)
}

fn checked_options(input: UploadedTerrain) -> Result<(Sha256, TerrainImportOptions)> {
    let mut options = input.options;
    if options
        .expected_sha256
        .as_ref()
        .is_some_and(|expected| *expected != input.input_sha256)
    {
        return Err(Error::invalid(
            "expected_sha256 must match the terrain upload digest",
        ));
    }
    options.expected_sha256 = Some(input.input_sha256.clone());
    Ok((input.input_sha256, options))
}

fn complete_upload<'a>(uploads: &'a BTreeMap<Sha256, Upload>, digest: &Sha256) -> Result<&'a [u8]> {
    let upload = uploads
        .get(digest)
        .filter(|upload| upload.updated.elapsed() < UPLOAD_LIFETIME)
        .ok_or_else(|| Error::invalid("upload terrain bytes before importing"))?;
    if upload.bytes.len() != upload.size {
        return Err(Error::invalid(
            "finish uploading the declared terrain file before importing",
        ));
    }
    Ok(&upload.bytes)
}

/// Verify the same upload and raster as import, without expiring or consuming any entry.
pub(crate) fn preview_import(
    app: &Application,
    input: UploadedTerrain,
) -> Result<(usize, TerrainReport)> {
    let _import = app.terrain.acquire_import()?;
    let (digest, options) = checked_options(input)?;
    let uploads = app.terrain.uploads()?;
    let bytes = complete_upload(&uploads, &digest)?;
    let imported = hydroflow_geo::import_terrain(bytes, &options)
        .map_err(|error| Error::invalid(error.to_string()))?;
    Ok((bytes.len(), imported.report))
}

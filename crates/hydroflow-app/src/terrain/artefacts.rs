use std::{
    fs::File,
    io::{self, BufReader, BufWriter, Read, Seek, Write},
    os::unix::fs::MetadataExt,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

use hydroflow_geo::{ImportedTerrain, MAX_RASTER_CELLS};
use hydroflow_model::manifest::{RelativePath, Sha256};
use rustix::{
    fs::{AtFlags, CWD, Mode, OFlags, linkat, mkdirat, openat, unlinkat},
    io::Errno,
};
use sha2::{Digest, Sha256 as Hasher};

use crate::{Error, Result};

const DIRECTORY: &str = "terrain-imports";
const DIRECTORY_FLAGS: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);
const FILE_FLAGS: OFlags = OFlags::RDONLY
    .union(OFlags::NOFOLLOW)
    .union(OFlags::NONBLOCK)
    .union(OFlags::CLOEXEC);
// Space for a serialized binary64 value and separator per cell, plus the report.
const MAX_ARTEFACT_BYTES: u64 = MAX_RASTER_CELLS as u64 * 32 + 64 * 1024;
static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

pub(super) fn publish(root: &Path, imported: &ImportedTerrain) -> Result<(RelativePath, Sha256)> {
    let root = openat(CWD, root, DIRECTORY_FLAGS, Mode::empty()).map_err(io::Error::from)?;
    match mkdirat(&root, DIRECTORY, Mode::from_raw_mode(0o700)) {
        Ok(()) => File::from(root.try_clone()?).sync_all()?,
        Err(Errno::EXIST) => (),
        Err(error) => return Err(io::Error::from(error).into()),
    }
    let directory = File::from(
        openat(&root, DIRECTORY, DIRECTORY_FLAGS, Mode::empty()).map_err(|error| match error {
            Errno::LOOP | Errno::NOTDIR => Error::Conflict(format!(
                "{DIRECTORY} must be a regular directory in the selected root"
            )),
            error => io::Error::from(error).into(),
        })?,
    );
    let (temporary, mut file) = Temporary::create(&directory)?;
    let mut writer = BufWriter::new(&mut file);
    serde_json::to_writer(&mut writer, imported)?;
    writer.flush()?;
    drop(writer);
    file.sync_all()?;
    let size = file.metadata()?.len();
    let sha256 = fingerprint(&mut file, size)?;
    let name = format!("{}.json", sha256.as_str());

    match linkat(
        &directory,
        temporary.name.as_str(),
        &directory,
        name.as_str(),
        AtFlags::empty(),
    ) {
        Ok(()) => (),
        Err(Errno::EXIST) => {
            let existing =
                openat(&directory, name.as_str(), FILE_FLAGS, Mode::empty()).map_err(|_| {
                    Error::Conflict("cannot verify the existing terrain artefact".into())
                })?;
            if fingerprint(&mut File::from(existing), size)? != sha256 {
                return Err(Error::Conflict(
                    "existing terrain artefact does not match its digest".into(),
                ));
            }
        }
        Err(error) => return Err(io::Error::from(error).into()),
    }
    drop(temporary);
    directory.sync_all()?;
    Ok((RelativePath::new(&format!("{DIRECTORY}/{name}"))?, sha256))
}

pub(super) fn read(root: &Path, digest: &Sha256) -> Result<ImportedTerrain> {
    let mismatch = || Error::Conflict("terrain artefact verification failed".into());
    let open_error = |error| match error {
        Errno::NOENT => Error::NotFound("no imported terrain with this digest".into()),
        _ => mismatch(),
    };
    let root = openat(CWD, root, DIRECTORY_FLAGS, Mode::empty()).map_err(open_error)?;
    let directory = openat(&root, DIRECTORY, DIRECTORY_FLAGS, Mode::empty()).map_err(open_error)?;
    let name = format!("{}.json", digest.as_str());
    let file = File::from(
        openat(&directory, name.as_str(), FILE_FLAGS, Mode::empty()).map_err(open_error)?,
    );
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.nlink() != 1 || metadata.len() > MAX_ARTEFACT_BYTES {
        return Err(mismatch());
    }
    // Parse and hash the same bounded input stream, without a second copy of the raster JSON.
    let mut verified = Fingerprinted {
        reader: file.take(MAX_ARTEFACT_BYTES + 1),
        hash: Hasher::new(),
        bytes_read: 0,
    };
    let terrain = serde_json::from_reader(BufReader::new(&mut verified)).map_err(|_| mismatch())?;
    if verified.bytes_read != metadata.len()
        || format!("{:x}", verified.hash.finalize()) != digest.as_str()
    {
        return Err(mismatch());
    }
    Ok(terrain)
}

struct Fingerprinted<R> {
    reader: R,
    hash: Hasher,
    bytes_read: u64,
}

impl<R: Read> Read for Fingerprinted<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let read = self.reader.read(buffer)?;
        self.hash.update(&buffer[..read]);
        self.bytes_read += read as u64;
        Ok(read)
    }
}

fn fingerprint(file: &mut File, size: u64) -> Result<Sha256> {
    let metadata = file.metadata()?;
    let mismatch = || {
        Error::Conflict(
            "existing terrain artefact is not a regular file of the expected size".into(),
        )
    };
    if !metadata.is_file() || metadata.len() != size {
        return Err(mismatch());
    }
    file.rewind()?;
    let mut hash = Hasher::new();
    if io::copy(&mut file.take(size + 1), &mut hash)? != size {
        return Err(mismatch());
    }
    Ok(Sha256::new(&format!("{:x}", hash.finalize()))?)
}

pub(crate) struct Temporary<'a> {
    directory: &'a File,
    pub(crate) name: String,
}

impl<'a> Temporary<'a> {
    pub(crate) fn create(directory: &'a File) -> Result<(Self, File)> {
        let flags = OFlags::RDWR | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC;
        loop {
            let sequence = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
            let name = format!(".import-{}-{sequence}", std::process::id());
            match openat(directory, name.as_str(), flags, Mode::from_raw_mode(0o600)) {
                Ok(file) => return Ok((Self { directory, name }, File::from(file))),
                Err(Errno::EXIST) => continue,
                Err(error) => return Err(io::Error::from(error).into()),
            }
        }
    }
}

impl Drop for Temporary<'_> {
    fn drop(&mut self) {
        let _ = unlinkat(self.directory, self.name.as_str(), AtFlags::empty());
    }
}

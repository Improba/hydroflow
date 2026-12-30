use std::{
    fs::File,
    io::{self, BufWriter, Seek, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

use hydroflow_geo::ImportedTerrain;
use hydroflow_model::manifest::{RelativePath, Sha256};
use rustix::{
    fs::{AtFlags, CWD, Mode, OFlags, linkat, mkdirat, openat, unlinkat},
    io::Errno,
};
use sha2::{Digest, Sha256 as Hasher};

use crate::{Error, Result};

const DIRECTORY: &str = "terrain-imports";
static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

pub(super) fn publish(root: &Path, imported: &ImportedTerrain) -> Result<(RelativePath, Sha256)> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let root = openat(CWD, root, flags, Mode::empty()).map_err(io::Error::from)?;
    match mkdirat(&root, DIRECTORY, Mode::from_raw_mode(0o700)) {
        Ok(()) => File::from(root.try_clone()?).sync_all()?,
        Err(Errno::EXIST) => (),
        Err(error) => return Err(io::Error::from(error).into()),
    }
    let directory = File::from(openat(&root, DIRECTORY, flags, Mode::empty()).map_err(
        |error| match error {
            Errno::LOOP | Errno::NOTDIR => Error::Conflict(format!(
                "{DIRECTORY} must be a regular directory in the selected root"
            )),
            error => io::Error::from(error).into(),
        },
    )?);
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
            let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
            let existing =
                openat(&directory, name.as_str(), flags, Mode::empty()).map_err(|_| {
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

fn fingerprint(file: &mut File, size: u64) -> Result<Sha256> {
    use std::io::Read;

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

struct Temporary<'a> {
    directory: &'a File,
    name: String,
}

impl<'a> Temporary<'a> {
    fn create(directory: &'a File) -> Result<(Self, File)> {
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

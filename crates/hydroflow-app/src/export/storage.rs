use std::{
    fs::File,
    io::{self, Read, Seek},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

use hydroflow_model::{
    contract::SafeUint,
    manifest::{RunId, Sha256},
};
use rustix::{
    fs::{
        AtFlags, CWD, Mode, OFlags, RenameFlags, linkat, mkdirat, openat, renameat_with, unlinkat,
    },
    io::Errno,
};
use sha2::{Digest, Sha256 as Hasher};

use super::{ExportArtifact, bundle, series};
use crate::{Error, Result};

const DIRECTORY: &str = ".exports";
pub(super) const PAYLOAD: &str = "payload";
const DIRECTORY_FLAGS: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);
static NEXT_STAGE: AtomicU64 = AtomicU64::new(0);

pub(super) fn directory(root: &Path, id: &RunId, create: bool) -> Result<File> {
    let root =
        File::from(openat(CWD, root, DIRECTORY_FLAGS, Mode::empty()).map_err(io::Error::from)?);
    let open = |parent: &File, name| {
        if create {
            match mkdirat(parent, name, Mode::from_raw_mode(0o700)) {
                Ok(()) => parent.sync_all()?,
                Err(Errno::EXIST) => (),
                Err(error) => return Err(io::Error::from(error)),
            }
        }
        openat(parent, name, DIRECTORY_FLAGS, Mode::empty())
            .map(File::from)
            .map_err(io::Error::from)
    };
    Ok(open(&open(&root, DIRECTORY)?, id.as_str())?)
}

pub(super) fn open(root: &Path, id: &RunId, digest: &Sha256) -> Result<(ExportArtifact, File)> {
    let missing = || Error::NotFound(format!("no export with SHA-256 {}", digest.as_str()));
    let directory = directory(root, id, false).map_err(|error| {
        if matches!(&error, Error::Io(error) if error.kind() == io::ErrorKind::NotFound) {
            missing()
        } else {
            error
        }
    })?;
    let package = openat(&directory, digest.as_str(), DIRECTORY_FLAGS, Mode::empty())
        .map(File::from)
        .map_err(|error| match error {
            Errno::NOENT => missing(),
            error => io::Error::from(error).into(),
        })?;
    let mut payload = regular(&package, PAYLOAD).map_err(integrity)?;
    let size = SafeUint::new(payload.metadata()?.len())?;
    if &fingerprint(&mut payload, size).map_err(integrity)? != digest {
        return Err(Error::Conflict(
            "export payload does not match its SHA-256".into(),
        ));
    }
    let mut signature = [0; 4];
    payload
        .read_exact(&mut signature)
        .map_err(|error| integrity(error.into()))?;
    payload.rewind()?;
    let label = if signature == *b"PK\x03\x04" {
        bundle::read_label(&mut payload)
    } else {
        series::read_label(&mut payload)
    }
    .map_err(integrity)?;
    label.validate(id).map_err(integrity)?;
    payload.rewind()?;
    Ok((ExportArtifact::new(label, digest.clone(), size), payload))
}

fn integrity(error: Error) -> Error {
    Error::Conflict(format!("export integrity check failed: {error}"))
}

fn regular(directory: &File, name: &str) -> Result<File> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = File::from(openat(directory, name, flags, Mode::empty()).map_err(io::Error::from)?);
    if !file.metadata()?.is_file() {
        return Err(Error::invalid("export entry must be a regular file"));
    }
    Ok(file)
}

pub(super) fn fingerprint(file: &mut File, size: SafeUint) -> Result<Sha256> {
    let bytes = size.get();
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.len() != bytes {
        return Err(Error::invalid(
            "export payload differs from its recorded size",
        ));
    }
    file.rewind()?;
    let mut hash = Hasher::new();
    if io::copy(&mut file.take(bytes + 1), &mut hash)? != bytes {
        return Err(Error::invalid(
            "export payload differs from its recorded size",
        ));
    }
    file.rewind()?;
    Ok(Sha256::new(&format!("{:x}", hash.finalize()))?)
}

fn check(file: &mut File, reference: &ExportArtifact) -> Result<()> {
    if fingerprint(file, reference.size_bytes)? != reference.sha256 {
        return Err(Error::invalid("export payload does not match its SHA-256"));
    }
    Ok(())
}

pub(super) fn copy_local(file: File, reference: &ExportArtifact, destination: &Path) -> Result<()> {
    let destination = std::path::absolute(destination)?;
    let name = destination
        .file_name()
        .ok_or_else(|| Error::invalid("select a destination file for the export"))?;
    let path = destination
        .parent()
        .expect("an absolute file path has a parent");
    let parent = File::from(
        openat(CWD, path.canonicalize()?, DIRECTORY_FLAGS, Mode::empty())
            .map_err(io::Error::from)?,
    );
    let stage = Stage::new(&parent)?;
    let mut output = stage.create(PAYLOAD)?;
    io::copy(&mut file.take(reference.size_bytes.get() + 1), &mut output)?;
    check(&mut output, reference)?;
    output.sync_all()?;
    linkat(&stage.dir, PAYLOAD, &parent, name, AtFlags::empty()).map_err(|error| match error {
        Errno::EXIST => Error::Conflict(format!(
            "export destination already exists: {}",
            destination.display()
        )),
        error => io::Error::from(error).into(),
    })?;
    parent.sync_all()?;
    Ok(())
}

pub(super) struct Stage<'a> {
    parent: &'a File,
    dir: File,
    name: String,
    published: bool,
}

impl<'a> Stage<'a> {
    pub(super) fn new(parent: &'a File) -> Result<Self> {
        loop {
            let sequence = NEXT_STAGE.fetch_add(1, Ordering::Relaxed);
            let name = format!(".hydroflow-export-{}-{sequence}", std::process::id());
            match mkdirat(parent, name.as_str(), Mode::from_raw_mode(0o700)) {
                Ok(()) => (),
                Err(Errno::EXIST) => continue,
                Err(error) => return Err(io::Error::from(error).into()),
            }
            let dir = openat(parent, name.as_str(), DIRECTORY_FLAGS, Mode::empty())
                .map(File::from)
                .inspect_err(|_| {
                    let _ = unlinkat(parent, name.as_str(), AtFlags::REMOVEDIR);
                })
                .map_err(io::Error::from)?;
            return Ok(Self {
                parent,
                dir,
                name,
                published: false,
            });
        }
    }

    pub(super) fn create(&self, name: &str) -> Result<File> {
        let flags = OFlags::RDWR | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC;
        Ok(File::from(
            openat(&self.dir, name, flags, Mode::from_raw_mode(0o600)).map_err(io::Error::from)?,
        ))
    }

    /// Returns false if another writer already published this digest.
    pub(super) fn publish(mut self, digest: &Sha256) -> Result<bool> {
        self.dir.sync_all()?;
        match renameat_with(
            self.parent,
            self.name.as_str(),
            self.parent,
            digest.as_str(),
            RenameFlags::NOREPLACE,
        ) {
            Ok(()) => {
                self.published = true;
                self.parent.sync_all()?;
            }
            Err(Errno::EXIST) => return Ok(false),
            Err(error) => return Err(io::Error::from(error).into()),
        }
        Ok(true)
    }
}

impl Drop for Stage<'_> {
    fn drop(&mut self) {
        if !self.published {
            let _ = unlinkat(&self.dir, PAYLOAD, AtFlags::empty());
            let _ = unlinkat(self.parent, self.name.as_str(), AtFlags::REMOVEDIR);
        }
    }
}

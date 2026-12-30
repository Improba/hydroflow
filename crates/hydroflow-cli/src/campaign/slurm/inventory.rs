use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

use hydroflow_app::{
    Error, Result,
    model::{
        contract::{SafeUint, Version1},
        manifest::{RelativePath, Sha256},
    },
};
use rustix::fs::{Mode, OFlags, open, openat};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256 as Hasher};

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Inventory {
    schema_version: Version1,
    files: Vec<Entry>,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    path: RelativePath,
    size_bytes: SafeUint,
    sha256: Sha256,
}

pub(super) struct Directory {
    root: PathBuf,
    file: File,
}

impl Directory {
    pub fn open(path: &Path) -> Result<Self> {
        let root = path.canonicalize()?;
        let file = File::from(open(&root, dir_flags(), Mode::empty()).map_err(io::Error::from)?);
        Ok(Self { root, file })
    }

    pub fn path(&self) -> &Path {
        &self.root
    }

    pub fn file(&self, path: &RelativePath) -> Result<File> {
        let mut parent = self.file.try_clone()?;
        let mut segments = path.as_str().split('/').peekable();
        while let Some(segment) = segments.next() {
            if segments.peek().is_none() {
                let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
                let file = File::from(
                    openat(&parent, segment, flags, Mode::empty()).map_err(io::Error::from)?,
                );
                if file.metadata()?.is_file() {
                    return Ok(file);
                }
                return Err(Error::invalid(format!(
                    "expected a regular batch file: {}",
                    path.as_str()
                )));
            }
            parent = File::from(
                openat(&parent, segment, dir_flags(), Mode::empty()).map_err(io::Error::from)?,
            );
        }
        unreachable!("RelativePath has at least one segment")
    }

    pub fn read(&self, path: &RelativePath) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        io::copy(&mut self.file(path)?, &mut bytes)?;
        Ok(bytes)
    }

    pub fn read_named(&self, path: &str) -> Result<Vec<u8>> {
        self.read(&RelativePath::new(path)?)
    }

    pub fn require_executable(&self, path: &str) -> Result<()> {
        let mode = self
            .file(&RelativePath::new(path)?)?
            .metadata()?
            .permissions()
            .mode();
        if mode & 0o111 == 0 {
            return Err(Error::invalid(format!(
                "expected an executable batch file: {path}"
            )));
        }
        Ok(())
    }
}

fn dir_flags() -> OFlags {
    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC
}

impl Inventory {
    pub fn collect(directory: &Directory, paths: BTreeSet<RelativePath>) -> Result<Self> {
        let files = paths
            .into_iter()
            .map(|path| {
                let mut file = directory.file(&path)?;
                let mut hasher = Hasher::new();
                let size_bytes = SafeUint::new(io::copy(&mut file, &mut hasher)?)?;
                let sha256 = Sha256::new(&format!("{:x}", hasher.finalize()))?;
                Ok(Entry {
                    path,
                    size_bytes,
                    sha256,
                })
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            schema_version: Version1,
            files,
        })
    }

    pub fn verify(&self, directory: &Directory, paths: BTreeSet<RelativePath>) -> Result<()> {
        if self.files.iter().map(|file| &file.path).ne(paths.iter()) {
            return Err(Error::invalid(
                "batch inventory paths differ from the expected payload",
            ));
        }
        if *self != Self::collect(directory, paths)? {
            return Err(Error::invalid(
                "batch inventory differs from the payload bytes",
            ));
        }
        Ok(())
    }
}

pub(super) fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = File::create_new(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

pub(super) fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    write(path, &bytes)
}

pub(super) fn executable(path: &Path) -> Result<()> {
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    File::open(path)?.sync_all()?;
    Ok(())
}

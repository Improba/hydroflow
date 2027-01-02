use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::Read,
    path::{Component, Path},
};

use hydroflow_model::{
    contract::SafeUint,
    manifest::{ArtefactKind, RelativePath, RunArtefact, RunInput, Sha256},
};
use sha2::{Digest, Sha256 as Hasher};

use crate::{
    EVENTS, Error, FIELDS, INPUTS, MANIFEST, Result, SERIES, STUDY,
    payloads::{CHECKPOINT, HAZARD, MAXIMA, Payload},
    staging,
};

pub(crate) fn digest(bytes: &[u8]) -> Sha256 {
    digest_hex(Hasher::digest(bytes))
}

pub(crate) fn digest_hex(digest: impl std::fmt::LowerHex) -> Sha256 {
    Sha256::new(&format!("{digest:x}")).expect("SHA-256 emits 64 lowercase hex digits")
}

pub(crate) fn check_file(path: &Path) -> Result<()> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(Error::invalid(format!(
            "expected a regular file at {}",
            path.display()
        )));
    }
    Ok(())
}

pub(crate) fn read_bounded_file(path: &Path, limit: u64) -> Result<Vec<u8>> {
    check_file(path)?;
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let file = {
        use rustix::fs::{Mode, OFlags, open, openat};

        let directory = path.parent().expect("archive file has a parent directory");
        let name = path.file_name().expect("archive file has a filename");
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let directory = File::from(
            open(directory, flags | OFlags::DIRECTORY, Mode::empty())
                .map_err(std::io::Error::from)?,
        );
        File::from(
            openat(&directory, name, flags | OFlags::NONBLOCK, Mode::empty())
                .map_err(std::io::Error::from)?,
        )
    };
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let file = File::open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(Error::invalid(format!(
            "expected a regular file at {}",
            path.display()
        )));
    }
    let oversize = || {
        Error::invalid(format!(
            "{} exceeds the {limit}-byte read limit",
            path.display()
        ))
    };
    if metadata.len() > limit {
        return Err(oversize());
    }
    let mut bytes = Vec::new();
    file.take(limit.saturating_add(1)).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(oversize());
    }
    Ok(bytes)
}

pub(crate) fn check_directory(path: &Path) -> Result<()> {
    if !fs::symlink_metadata(path)?.is_dir() {
        return Err(Error::invalid(format!(
            "expected a directory at {}",
            path.display()
        )));
    }
    Ok(())
}

pub(crate) fn check_file_under(root: &Path, path: &Path) -> Result<()> {
    let relative = path
        .strip_prefix(root)
        .map_err(|_| Error::invalid("file is outside the archive directory"))?;
    let mut directory = root.to_path_buf();
    check_directory(&directory)?;
    for component in relative.parent().into_iter().flat_map(Path::components) {
        let Component::Normal(name) = component else {
            return Err(Error::invalid("archive file must have a relative path"));
        };
        directory.push(name);
        check_directory(&directory)?;
    }
    check_file(path)
}

pub(crate) fn collect(root: &Path, sync: bool) -> Result<Vec<RunArtefact>> {
    let mut artefacts = Vec::new();
    visit(root, "", sync, &mut artefacts)?;
    artefacts.sort_unstable_by(|left, right| left.path.cmp(&right.path));

    for path in [STUDY, EVENTS, SERIES] {
        if !artefacts.iter().any(|entry| entry.path.as_str() == path) {
            return Err(Error::invalid(format!("missing archive file {path}")));
        }
    }
    Ok(artefacts)
}

fn visit(root: &Path, prefix: &str, sync: bool, artefacts: &mut Vec<RunArtefact>) -> Result<()> {
    let directory = root.join(prefix);
    check_directory(&directory)?;
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(&directory)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name
            .to_str()
            .ok_or_else(|| Error::invalid("archive path is not UTF-8"))?;
        let path = if prefix.is_empty() {
            RelativePath::new(name)?
        } else {
            RelativePath::new(&format!("{prefix}/{name}"))?
        };
        if !names.insert(name.to_ascii_lowercase()) {
            return Err(Error::invalid(format!(
                "ambiguous case in archive path {}",
                path.as_str()
            )));
        }
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            if prefix.is_empty() {
                match name {
                    name if name == CHECKPOINT.directory => {
                        artefacts.push(payload_artefact(root, &CHECKPOINT, sync)?);
                        continue;
                    }
                    name if name == MAXIMA.directory => {
                        artefacts.push(payload_artefact(root, &MAXIMA, sync)?);
                        continue;
                    }
                    name if name == HAZARD.directory => {
                        artefacts.push(payload_artefact(root, &HAZARD, sync)?);
                        continue;
                    }
                    FIELDS | INPUTS => (),
                    _ => {
                        return Err(Error::invalid(format!(
                            "unexpected archive directory {name}"
                        )));
                    }
                }
            }
            visit(root, path.as_str(), sync, artefacts)?;
        } else if file_type.is_file() {
            if prefix.is_empty() {
                match name {
                    MANIFEST => continue,
                    STUDY | EVENTS | SERIES => (),
                    _ => return Err(Error::invalid(format!("unexpected archive file {name}"))),
                }
            }
            artefacts.push(file_artefact(root, path, sync, None)?);
        } else {
            return Err(Error::invalid(format!(
                "archive path must be a regular file or directory: {}",
                path.as_str()
            )));
        }
    }
    if sync {
        staging::sync_directory(&directory)?;
    }
    Ok(())
}

fn payload_artefact(root: &Path, payload: &Payload, sync: bool) -> Result<RunArtefact> {
    let directory = root.join(payload.directory);
    check_directory(&directory)?;
    for entry in fs::read_dir(&directory)? {
        let entry = entry?;
        if entry.file_name() != payload.name {
            return Err(Error::invalid(format!(
                "unexpected archive entry {}",
                entry.path().display()
            )));
        }
    }
    let artefact = file_artefact(
        root,
        RelativePath::new(&payload.path())?,
        sync,
        Some(payload),
    )?;
    if sync {
        staging::sync_directory(&directory)?;
    }
    Ok(artefact)
}

fn file_artefact(
    root: &Path,
    path: RelativePath,
    sync: bool,
    payload: Option<&Payload>,
) -> Result<RunArtefact> {
    let full_path = root.join(path.as_str());
    check_file(&full_path)?;
    let mut file = File::options().read(true).write(sync).open(full_path)?;
    if let Some(payload) = payload {
        payload.check_size(file.metadata()?.len())?;
    }
    if sync {
        file.sync_all()?;
    }
    let mut hasher = Hasher::new();
    let mut size = 0;
    let mut buffer = [0; 32 * 1024];
    loop {
        let length = file.read(&mut buffer)?;
        if length == 0 {
            break;
        }
        size += length as u64;
        if let Some(payload) = payload {
            payload.check_size(size)?;
        }
        hasher.update(&buffer[..length]);
    }
    let kind = if under(&path, FIELDS) {
        ArtefactKind::Field
    } else {
        ArtefactKind::Other
    };
    Ok(RunArtefact {
        path,
        kind,
        size_bytes: SafeUint::new(size)?,
        sha256: digest_hex(hasher.finalize()),
    })
}

pub(crate) fn under(path: &RelativePath, directory: &str) -> bool {
    path.as_str()
        .split_once('/')
        .is_some_and(|(first, _)| first == directory)
}

pub(crate) fn inputs(artefacts: &[RunArtefact]) -> Vec<RunInput> {
    artefacts
        .iter()
        .filter(|artefact| under(&artefact.path, INPUTS))
        .map(|artefact| RunInput {
            path: artefact.path.clone(),
            sha256: artefact.sha256.clone(),
        })
        .collect()
}

pub(crate) fn verify(expected: &[RunArtefact], actual: &[RunArtefact]) -> Result<()> {
    let mut actual = actual.iter();
    for expected in expected {
        match actual.next() {
            Some(found) if expected == found => (),
            Some(found) if found.path < expected.path => {
                return Err(Error::invalid(format!(
                    "unlisted archive artefact {}",
                    found.path.as_str()
                )));
            }
            Some(found) if expected.path == found.path => {
                return Err(Error::invalid(format!(
                    "artefact integrity check failed for {}",
                    expected.path.as_str()
                )));
            }
            _ => {
                return Err(Error::invalid(format!(
                    "missing archive artefact {}",
                    expected.path.as_str()
                )));
            }
        }
    }
    if let Some(extra) = actual.next() {
        return Err(Error::invalid(format!(
            "unlisted archive artefact {}",
            extra.path.as_str()
        )));
    }
    Ok(())
}

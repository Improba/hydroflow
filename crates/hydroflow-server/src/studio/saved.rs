use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

use axum::{
    Json,
    body::Bytes,
    extract::{Path as RoutePath, State},
};
use hydroflow_app::{Error, LaunchPolicy, SAVED_STUDIES, operations::Operation, validate_study};
use hydroflow_model::{
    contract::Label,
    manifest::Sha256,
    study::{Model, Study},
};
use hydroflow_store::resolved_study_sha256;
use rustix::{
    fs::{AtFlags, Dir, Mode, OFlags, RenameFlags, mkdirat, openat, renameat_with, unlinkat},
    io::Errno,
};
use serde::Serialize;
use tokio::task::spawn_blocking;

use super::{MAX_STUDIO_STUDY_BYTES, Studio, size};
use crate::{
    ApiError,
    files::{open_directory, open_directory_at, open_regular_at},
};

pub struct SavedStudies(File);

#[derive(Serialize)]
pub struct SavedStudy {
    id: Sha256,
    resolved_study_sha256: Sha256,
    study: Study,
}

#[derive(Serialize)]
struct Summary {
    id: Sha256,
    name: Label,
    model: Model,
}

#[derive(Serialize)]
pub struct StudyList {
    studies: Vec<Summary>,
}

impl SavedStudies {
    pub fn open(root: &Path) -> io::Result<Self> {
        let run_root = open_directory(root)?;
        let name = SAVED_STUDIES;
        match mkdirat(&run_root, name, Mode::RWXU) {
            Ok(()) => run_root.sync_all()?,
            Err(Errno::EXIST) => (),
            Err(error) => return Err(error.into()),
        }
        open_directory_at(&run_root, Path::new(name)).map(Self)
    }

    fn read(&self, id: &Sha256) -> Result<SavedStudy, ApiError> {
        let damaged = || Error::Conflict("Saved study verification failed".into());
        let name = format!("{}.json", id.as_str());
        let file = match open_regular_at(&self.0, Path::new(&name)) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(Error::NotFound("no saved study with this ID".into()).into());
            }
            Err(_) => return Err(damaged().into()),
        };
        let mut bytes = Vec::new();
        file.take(MAX_STUDIO_STUDY_BYTES as u64 + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() > MAX_STUDIO_STUDY_BYTES {
            return Err(damaged().into());
        }
        let study = validate_study(&bytes).map_err(|_| damaged())?;
        if resolved_study_sha256(&study).map_err(|_| damaged())? != *id {
            return Err(damaged().into());
        }
        Ok(SavedStudy {
            id: id.clone(),
            resolved_study_sha256: id.clone(),
            study,
        })
    }

    fn list(&self) -> Result<StudyList, ApiError> {
        let mut studies = Vec::new();
        let directory = Dir::read_from(&self.0).map_err(io::Error::from)?;
        for entry in directory {
            let entry = entry.map_err(io::Error::from)?;
            let Some(id) = entry
                .file_name()
                .to_str()
                .ok()
                .and_then(|name| name.strip_suffix(".json"))
                .and_then(|stem| Sha256::new(stem).ok())
            else {
                continue;
            };
            let study = self.read(&id)?.study;
            studies.push(Summary {
                id,
                name: study.name,
                model: study.model,
            });
        }
        studies.sort_by(|left, right| {
            left.name
                .as_str()
                .cmp(right.name.as_str())
                .then(left.id.cmp(&right.id))
        });
        Ok(StudyList { studies })
    }

    fn save(&self, body: &[u8]) -> Result<SavedStudy, ApiError> {
        if body.len() > MAX_STUDIO_STUDY_BYTES {
            return Err(Error::invalid("the saved study exceeds 32 MiB").into());
        }
        size::check_study(body)?;
        let study = validate_study(body)?;
        let id = resolved_study_sha256(&study)?;
        let name = format!("{}.json", id.as_str());
        if self.publish(&name, body)? {
            Ok(SavedStudy {
                id: id.clone(),
                resolved_study_sha256: id,
                study,
            })
        } else {
            // A retry or concurrent request can reference the same study.
            self.read(&id)
        }
    }

    fn publish(&self, name: &str, body: &[u8]) -> io::Result<bool> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let (temporary, mut file) = loop {
            let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
            let temporary = format!(".pending-{}-{sequence}", std::process::id());
            let flags =
                OFlags::WRONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::CREATE | OFlags::EXCL;
            match openat(&self.0, temporary.as_str(), flags, Mode::RUSR | Mode::WUSR) {
                Ok(file) => break (temporary, File::from(file)),
                Err(Errno::EXIST) => continue,
                Err(error) => return Err(error.into()),
            }
        };
        let committed = (|| {
            file.write_all(body)?;
            file.sync_all()?;
            match renameat_with(
                &self.0,
                temporary.as_str(),
                &self.0,
                name,
                RenameFlags::NOREPLACE,
            ) {
                Ok(()) => {
                    self.0.sync_all()?;
                    Ok(true)
                }
                Err(Errno::EXIST) => Ok(false),
                Err(error) => Err(error.into()),
            }
        })();
        if !matches!(committed, Ok(true)) {
            let _ = unlinkat(&self.0, temporary.as_str(), AtFlags::empty());
        }
        committed
    }
}

pub async fn list(State(state): State<Studio>) -> Result<Json<StudyList>, ApiError> {
    spawn_blocking(move || state.studies.list().map(Json)).await?
}

pub async fn open(
    State(state): State<Studio>,
    RoutePath(id): RoutePath<String>,
) -> Result<Json<SavedStudy>, ApiError> {
    let id = Sha256::new(&id).map_err(Error::from)?;
    spawn_blocking(move || state.studies.read(&id).map(Json)).await?
}

pub async fn save(State(state): State<Studio>, body: Bytes) -> Result<Json<SavedStudy>, ApiError> {
    spawn_blocking(move || state.studies.save(&body).map(Json)).await?
}

pub async fn variant(
    State(state): State<Studio>,
    body: Bytes,
) -> Result<Json<SavedStudy>, ApiError> {
    spawn_blocking(move || {
        let variant = Operation::Variant.invoke(&state.app, &body, LaunchPolicy::Fresh)?;
        let bytes = serde_json::to_vec(&variant).map_err(Error::from)?;
        state.studies.save(&bytes).map(Json)
    })
    .await?
}

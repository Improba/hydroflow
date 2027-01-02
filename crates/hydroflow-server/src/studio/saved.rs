use axum::{
    Json,
    body::Bytes,
    extract::{Path as RoutePath, State},
};
use hydroflow_app::{Error, LaunchPolicy, operations::Operation};
use hydroflow_model::{
    contract::Label,
    manifest::Sha256,
    study::{Model, Study},
};
use serde::Serialize;
use tokio::task::spawn_blocking;

use super::Studio;
use crate::ApiError;

#[derive(Serialize)]
pub struct SavedStudy {
    id: Sha256,
    resolved_study_sha256: Sha256,
    study: Study,
}

#[derive(Clone, Serialize)]
pub struct Summary {
    id: Sha256,
    name: Label,
    model: Model,
}

#[derive(Serialize)]
pub struct StudyList {
    studies: Vec<Summary>,
}

impl Studio {
    fn read(&self, id: &Sha256) -> Result<SavedStudy, ApiError> {
        let study = self.app.saved_study(id);
        let study = study.inspect_err(|_| self.summaries.forget(id))?;
        Ok(SavedStudy {
            id: id.clone(),
            resolved_study_sha256: id.clone(),
            study,
        })
    }

    fn list(&self) -> Result<StudyList, ApiError> {
        let mut studies = Vec::new();
        let ids = self.app.saved_studies()?;
        self.summaries.retain(|id| ids.contains(id));
        for id in ids {
            let path = self.app.saved_study_path(&id);
            studies.push(self.summaries.show(&id, &path, || {
                let Study { name, model, .. } = self.read(&id)?.study;
                let id = id.clone();
                Ok::<_, ApiError>(Summary { id, name, model })
            })?);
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
        self.read(&self.app.save_study(body)?)
    }
}

pub async fn list(State(state): State<Studio>) -> Result<Json<StudyList>, ApiError> {
    spawn_blocking(move || state.list().map(Json)).await?
}

pub async fn open(
    State(state): State<Studio>,
    RoutePath(id): RoutePath<String>,
) -> Result<Json<SavedStudy>, ApiError> {
    let id = Sha256::new(&id).map_err(Error::from)?;
    spawn_blocking(move || state.read(&id).map(Json)).await?
}

pub async fn save(State(state): State<Studio>, body: Bytes) -> Result<Json<SavedStudy>, ApiError> {
    spawn_blocking(move || state.save(&body).map(Json)).await?
}

pub async fn variant(
    State(state): State<Studio>,
    body: Bytes,
) -> Result<Json<SavedStudy>, ApiError> {
    spawn_blocking(move || {
        let variant = Operation::Variant.invoke(&state.app, &body, LaunchPolicy::Fresh)?;
        let bytes = serde_json::to_vec(&variant).map_err(Error::from)?;
        state.save(&bytes).map(Json)
    })
    .await?
}

mod examples;
mod saved;
mod slices;
mod static_files;

use std::{io, path::Path, sync::Arc};

use axum::{Router, routing::get};
use hydroflow_app::Application;

#[derive(Clone)]
struct Studio {
    app: Application,
    files: Arc<static_files::StudioFiles>,
    studies: Arc<saved::SavedStudies>,
}

pub fn router(app: Application, directory: &Path) -> io::Result<Router> {
    let files = static_files::StudioFiles::open(directory, app.root())?;
    let studies = saved::SavedStudies::open(app.root())?;
    let state = Studio {
        app,
        files: Arc::new(files),
        studies: Arc::new(studies),
    };
    Ok(Router::new()
        .route("/", get(static_files::index))
        .route("/THIRD-PARTY-NOTICES.md", get(static_files::notices))
        .route("/assets/{name}", get(static_files::asset))
        .route("/api/v1/studio/examples", get(examples::list))
        .route("/api/v1/studio/examples/{id}", get(examples::open))
        .route("/api/v1/studio/studies", get(saved::list).post(saved::save))
        .route("/api/v1/studio/studies/{id}", get(saved::open))
        .route("/api/v1/studio/runs/{id}", get(slices::metadata))
        .route(
            "/api/v1/studio/runs/{id}/frames/{index}/{field}",
            get(slices::frame),
        )
        .with_state(state))
}

mod examples;
mod saved;
mod slices;
mod static_files;
mod terrain;
mod workflow;

use std::{
    io,
    path::{Path, PathBuf},
    sync::Arc,
};

use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, post},
};
use hydroflow_app::{Application, operations::Operation};

const MAX_STUDIO_STUDY_BYTES: usize = 32 * 1024 * 1024;

#[derive(Clone)]
struct Studio {
    app: Application,
    files: Arc<static_files::StudioFiles>,
    studies: Arc<saved::SavedStudies>,
    terrain_cache: Arc<PathBuf>,
}

pub fn router(
    app: Application,
    directory: &Path,
    terrain_cache: Option<PathBuf>,
) -> io::Result<Router> {
    let files = static_files::StudioFiles::open(directory, app.root())?;
    let studies = saved::SavedStudies::open(app.root())?;
    let cache = terrain_cache.unwrap_or_else(|| app.root().join("terrain-cache"));
    let state = Studio {
        app,
        files: Arc::new(files),
        studies: Arc::new(studies),
        terrain_cache: Arc::new(cache),
    };
    let study_limit = DefaultBodyLimit::max(MAX_STUDIO_STUDY_BYTES);
    Ok(Router::new()
        .route("/", get(static_files::index))
        .route("/THIRD-PARTY-NOTICES.md", get(static_files::notices))
        .route("/assets/{name}", get(static_files::asset))
        .route("/api/v1/studio/examples", get(examples::list))
        .route("/api/v1/studio/examples/{id}", get(examples::open))
        .route(
            "/api/v1/studio/studies",
            get(saved::list).post(saved::save).layer(study_limit),
        )
        .route(
            "/api/v1/studio/validate",
            workflow::check(Operation::Validate).layer(study_limit),
        )
        .route(
            "/api/v1/studio/estimate",
            workflow::check(Operation::Estimate).layer(study_limit),
        )
        .route(
            "/api/v1/studio/launch",
            post(workflow::launch).layer(study_limit),
        )
        .route("/api/v1/studio/terrain/domain", post(terrain::imported))
        .route("/api/v1/studio/terrain/ign", post(terrain::ign))
        .route("/api/v1/studio/studies/{id}", get(saved::open))
        .route("/api/v1/studio/runs/{id}", get(slices::metadata))
        .route(
            "/api/v1/studio/runs/{id}/frames/{index}/{field}",
            get(slices::frame),
        )
        .with_state(state))
}

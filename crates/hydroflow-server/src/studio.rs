mod examples;
mod readings;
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
use hydroflow_app::{Application, Error, Kept, RunArchive, operations::Operation};
use hydroflow_model::manifest::{RunId, Sha256};

const MAX_STUDIO_STUDY_BYTES: usize = hydroflow_app::MAX_SAVED_STUDY_BYTES;
// The variant request wraps the study with a label of up to 160 characters.
const MAX_STUDIO_VARIANT_BYTES: usize = MAX_STUDIO_STUDY_BYTES + 2 * 1024;

#[derive(Clone)]
struct Studio {
    app: Application,
    files: Arc<static_files::StudioFiles>,
    terrain_cache: Arc<PathBuf>,
    archives: Arc<Kept<RunId, Arc<RunArchive>>>,
    summaries: Arc<Kept<Sha256, saved::Summary>>,
    sampling: Arc<tokio::sync::Semaphore>,
}

impl Studio {
    /// The archive that a screen opened. Each field read from it still checks its own digest.
    fn archive(&self, id: &RunId) -> Result<Arc<RunArchive>, Error> {
        let open = || self.app.archive(id).map(Arc::new);
        (self.archives).show(id, &self.app.manifest_path(id), open)
    }
}

pub fn router(
    app: Application,
    directory: &Path,
    terrain_cache: Option<PathBuf>,
) -> io::Result<Router> {
    let files = static_files::StudioFiles::open(directory, app.root())?;
    let cache = terrain_cache.unwrap_or_else(|| app.root().join("terrain-cache"));
    let state = Studio {
        app,
        files: Arc::new(files),
        terrain_cache: Arc::new(cache),
        // A comparison reads two runs.
        archives: Arc::new(Kept::new(2)),
        summaries: Arc::new(Kept::new(256)),
        sampling: Arc::new(tokio::sync::Semaphore::new(2)),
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
            "/api/v1/studio/studies/variant",
            post(saved::variant).layer(DefaultBodyLimit::max(MAX_STUDIO_VARIANT_BYTES)),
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
        .route("/api/v1/studio/terrain/map", post(terrain::map))
        .route("/api/v1/studio/terrain/ign", post(terrain::ign))
        .route("/api/v1/studio/studies/{id}", get(saved::open))
        .route("/api/v1/studio/runs/{id}", get(slices::metadata))
        .route(
            "/api/v1/studio/runs/{id}/frames/{index}/{field}",
            get(slices::frame),
        )
        .route(
            "/api/v1/studio/runs/{id}/series",
            post(readings::series).layer(DefaultBodyLimit::max(16 * 1024)),
        )
        .route(
            "/api/v1/studio/runs/{id}/profile",
            post(readings::profile).layer(DefaultBodyLimit::max(16 * 1024)),
        )
        .route(
            "/api/v1/studio/runs/{id}/peaks/{field}",
            get(readings::peaks),
        )
        .with_state(state))
}

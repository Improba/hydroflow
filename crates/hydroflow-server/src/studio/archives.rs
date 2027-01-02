//! The archives that a screen is reading. Opening one checks all its files, which takes seconds for
//! a large run, and a terminal run never changes. Each field read still checks its own digest.

use std::{
    fs,
    sync::{Arc, Mutex, PoisonError},
    time::SystemTime,
};

use hydroflow_app::{Application, Error, RunArchive};
use hydroflow_model::manifest::RunId;

/// A comparison reads two runs.
const KEPT: usize = 2;

/// Latest last, each with the time its manifest was written.
#[derive(Default)]
pub struct Opened(Mutex<Vec<(SystemTime, Arc<RunArchive>)>>);

fn written(app: &Application, id: &RunId) -> Option<SystemTime> {
    let manifest = app.root().join(id.as_str()).join("manifest.json");
    fs::metadata(manifest).ok()?.modified().ok()
}

impl Opened {
    /// Check the whole run again, and keep it for the readings that follow.
    pub fn open(&self, app: &Application, id: &RunId) -> Result<Arc<RunArchive>, Error> {
        let time = written(app, id);
        let archive = Arc::new(app.archive(id)?);
        if let Some(time) = time {
            let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            kept.retain(|(_, other)| other.manifest().run_id != *id);
            if kept.len() == KEPT {
                kept.remove(0);
            }
            kept.push((time, archive.clone()));
        }
        Ok(archive)
    }

    pub fn get(&self, app: &Application, id: &RunId) -> Result<Arc<RunArchive>, Error> {
        let time = written(app, id);
        let kept = {
            let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            (kept.iter())
                .find(|(at, archive)| Some(*at) == time && archive.manifest().run_id == *id)
                .map(|(_, archive)| archive.clone())
        };
        kept.map_or_else(|| self.open(app, id), Ok)
    }
}

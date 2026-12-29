use std::{
    collections::BTreeSet,
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use hydroflow_model::manifest::{RunId, RunManifest};
use hydroflow_model::study::Model;
use hydroflow_store::RunArchive;

use crate::{Comparison, Error, Result, RunEvent, compare};

/// A local run root and the dedicated executable selected by the host.
#[derive(Clone, Debug)]
pub struct Application {
    pub(crate) synthetic_only: bool,
    pub(crate) root: PathBuf,
    pub(crate) worker: PathBuf,
}

impl Application {
    pub fn new(root: &Path, worker: &Path) -> Result<Self> {
        fs::create_dir_all(root)?;
        let root = root.canonicalize()?;
        let active = root.join(".active");
        fs::create_dir_all(&active)?;
        if !fs::symlink_metadata(&active)?.is_dir() {
            return Err(Error::invalid("use a local directory for active runs"));
        }
        Ok(Self {
            synthetic_only: false,
            root,
            worker: std::path::absolute(worker)?,
        })
    }

    /// The installed CLI and server resolve their runner using this same path.
    pub fn local(root: &Path) -> Result<Self> {
        Self::new(
            root,
            &std::env::current_exe()?.with_file_name("hydroflow-runner"),
        )
    }

    /// Restrict adapters that still advertise synthetic data to that model,
    /// including when two applications share the same archive directory.
    pub fn synthetic_only(&self) -> Self {
        Self {
            synthetic_only: true,
            ..self.clone()
        }
    }

    fn visible(&self, manifest: &RunManifest) -> bool {
        !self.synthetic_only || manifest.model == Model::Dummy
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn live(&self, id: &RunId) -> PathBuf {
        self.root.join(".active").join(id.as_str())
    }

    pub fn archive(&self, id: &RunId) -> Result<RunArchive> {
        let archive = self.open_archive(id)?;
        if !self.visible(archive.manifest()) {
            return Err(missing(id));
        }
        Ok(archive)
    }

    pub(crate) fn open_archive(&self, id: &RunId) -> Result<RunArchive> {
        let path = self.root.join(id.as_str());
        if !path.try_exists()? {
            return if self.live(id).try_exists()? {
                Err(Error::Conflict(
                    "run is still active, wait for publication".into(),
                ))
            } else {
                Err(missing(id))
            };
        }
        let archive = RunArchive::open(&path)?;
        if &archive.manifest().run_id != id {
            return Err(Error::invalid("archive ID differs from directory name"));
        }
        Ok(archive)
    }

    pub fn inspect(&self, id: &RunId) -> Result<RunManifest> {
        let record = self.inspect_any(id)?;
        if !self.visible(&record) {
            return Err(missing(id));
        }
        Ok(record)
    }

    fn inspect_any(&self, id: &RunId) -> Result<RunManifest> {
        self.recover(id)?;
        if self.root.join(id.as_str()).try_exists()? {
            return Ok(self.open_archive(id)?.manifest().clone());
        }
        match fs::read(self.live(id).join("manifest.json")) {
            Ok(bytes) => {
                let active: RunManifest = serde_json::from_slice(&bytes)?;
                active.validate()?;
                if active.state.is_terminal() || &active.run_id != id {
                    return Err(Error::invalid("invalid active run record"));
                }
                Ok(active)
            }
            // The supervisor can retire the live files during lookup.
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                Ok(self.open_archive(id)?.manifest().clone())
            }
            Err(err) => Err(err.into()),
        }
    }

    /// Discover live IDs before final directories to cover concurrent publication.
    pub fn list(&self) -> Result<Vec<RunManifest>> {
        let mut ids = BTreeSet::new();
        for directory in [self.root.join(".active"), self.root.clone()] {
            for entry in fs::read_dir(directory)? {
                let entry = entry?;
                let Some(id) = entry.file_name().to_str().and_then(|s| RunId::new(s).ok()) else {
                    continue;
                };
                if entry.file_type()?.is_dir() && entry.path().join("manifest.json").try_exists()? {
                    ids.insert(id);
                }
            }
        }
        let mut runs = ids
            .iter()
            .map(|id| self.inspect_any(id))
            .collect::<Result<Vec<_>>>()?;
        runs.retain(|record| self.visible(record));
        runs.sort_by(|a, b| {
            b.timestamps
                .queued_at
                .cmp(&a.timestamps.queued_at)
                .then_with(|| b.run_id.cmp(&a.run_id))
        });
        Ok(runs)
    }

    /// Complete JSON lines only. A partial trailing write will appear on the next read.
    pub fn events(&self, id: &RunId) -> Result<Vec<RunEvent>> {
        if self.synthetic_only {
            self.inspect(id)?;
        }
        self.read_events(id)
    }

    pub(crate) fn read_events(&self, id: &RunId) -> Result<Vec<RunEvent>> {
        if !self.root.join(id.as_str()).try_exists()? {
            match fs::read(self.live(id).join("events.jsonl")) {
                Ok(data) => {
                    return data
                        .split_inclusive(|&byte| byte == b'\n')
                        .filter(|line| line.ends_with(b"\n"))
                        .map(|line| serde_json::from_slice(line).map_err(Error::from))
                        .collect();
                }
                Err(err) if err.kind() == io::ErrorKind::NotFound => (),
                Err(err) => return Err(err.into()),
            }
        }
        Ok(self.open_archive(id)?.read_events()?)
    }

    pub fn compare(&self, left: &RunId, right: &RunId) -> Result<Comparison> {
        compare(&self.archive(left)?, &self.archive(right)?)
    }

    pub fn cancel(&self, id: &RunId) -> Result<()> {
        self.request(id, "cancel")
    }
    pub fn interrupt(&self, id: &RunId) -> Result<()> {
        self.request(id, "interrupt")
    }

    fn request(&self, id: &RunId, action: &str) -> Result<()> {
        let stopped = || Error::Conflict("run already finished, inspect its final state".into());
        if self.inspect(id)?.state.is_terminal() {
            return Err(stopped());
        }
        match File::create_new(self.live(id).join(action)) {
            Ok(_) => Ok(()),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Err(stopped()),
            Err(err) => Err(err.into()),
        }
    }

    /// Wait for both publication and child reaping, without cancelling on timeout.
    pub fn wait(&self, id: &RunId, timeout: Duration) -> Result<RunManifest> {
        let start = Instant::now();
        loop {
            let live = self.live(id);
            self.recover(id)?;
            if !live.try_exists()? {
                return self.inspect(id);
            }
            if let Ok(reason) = fs::read_to_string(live.join("error")) {
                return Err(Error::Conflict(reason));
            }
            if start.elapsed() >= timeout {
                return Err(Error::Timeout);
            }
            thread::sleep(Duration::from_millis(3));
        }
    }
}

fn missing(id: &RunId) -> Error {
    Error::NotFound(format!("no run with ID {}", id.as_str()))
}

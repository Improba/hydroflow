use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
    thread,
    time::{Duration, Instant, SystemTime},
};

use hydroflow_model::{
    manifest::{RunId, RunManifest, RunState},
    study::Model,
};
use hydroflow_store::RunArchive;

use crate::{
    Comparison, Error, Result, RunEvent, campaign::HostedCampaigns, compare,
    terrain::TerrainImports,
};

/// A local run root and the dedicated executable selected by the host.
#[derive(Clone, Debug)]
pub struct Application {
    pub(crate) root: PathBuf,
    pub(crate) worker: PathBuf,
    pub(crate) terrain: Arc<TerrainImports>,
    pub(crate) hosted: Arc<HostedCampaigns>,
    /// Finished runs already verified for a list, with the time their manifest was written.
    listed: Arc<Mutex<BTreeMap<RunId, (SystemTime, RunManifest)>>>,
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
            root,
            worker: std::path::absolute(worker)?,
            terrain: Arc::default(),
            hosted: Arc::default(),
            listed: Arc::default(),
        })
    }

    /// The installed CLI and server resolve their runner using this same path.
    pub fn local(root: &Path) -> Result<Self> {
        Self::new(
            root,
            &std::env::current_exe()?.with_file_name("hydroflow-runner"),
        )
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn live(&self, id: &RunId) -> PathBuf {
        self.root.join(".active").join(id.as_str())
    }

    pub fn archive(&self, id: &RunId) -> Result<RunArchive> {
        let archive = RunArchive::open(&self.archive_path(id)?)?;
        if &archive.manifest().run_id != id {
            return Err(Error::invalid("archive ID differs from directory name"));
        }
        Ok(archive)
    }

    pub(crate) fn archive_path(&self, id: &RunId) -> Result<PathBuf> {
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
        Ok(path)
    }

    pub(crate) fn resume_archive(&self, id: &RunId) -> Result<RunArchive> {
        let parent = self.archive(id)?;
        if parent.manifest().state != RunState::Interrupted || parent.study().model != Model::Swe2d
        {
            return Err(Error::Conflict(
                "Resume requires an interrupted hydraulic run with a checkpoint.".into(),
            ));
        }
        Ok(parent)
    }

    pub fn inspect(&self, id: &RunId) -> Result<RunManifest> {
        self.recover(id)?;
        self.read_manifest(id)
    }

    /// Read the current record without reconciling a lost supervisor.
    pub(crate) fn cancellation_target(&self, id: &RunId) -> Result<RunManifest> {
        let live = self.live(id);
        if live.try_exists()? && !fs::symlink_metadata(&live)?.is_dir() {
            return Err(Error::invalid("unexpected live run path"));
        }
        let manifest = self.read_manifest(id)?;
        if manifest.state.is_terminal() {
            return Err(Error::Conflict(
                "run already finished, inspect its final state".into(),
            ));
        }
        // An abandoned live record would be recovered by cancel() before it
        // could receive a stop request. Leave recovery to the normal host.
        let lease = File::open(live.join("lease"))?;
        match lease.try_lock() {
            Err(fs::TryLockError::WouldBlock) => Ok(manifest),
            Err(fs::TryLockError::Error(why)) => Err(why.into()),
            Ok(()) => Err(Error::Conflict(
                "Run lost its supervisor. Inspect the run before retrying.".into(),
            )),
        }
    }

    fn read_manifest(&self, id: &RunId) -> Result<RunManifest> {
        if self.root.join(id.as_str()).try_exists()? {
            return Ok(self.archive(id)?.manifest().clone());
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
                Ok(self.archive(id)?.manifest().clone())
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
            .map(|id| self.listed(id))
            .collect::<Result<Vec<_>>>()?;
        runs.sort_by(|a, b| {
            b.timestamps
                .queued_at
                .cmp(&a.timestamps.queued_at)
                .then_with(|| b.run_id.cmp(&a.run_id))
        });
        Ok(runs)
    }

    /// A finished run never changes and checking a large one takes seconds, so a list does it once.
    fn listed(&self, id: &RunId) -> Result<RunManifest> {
        let manifest = self.root.join(id.as_str()).join("manifest.json");
        let Ok(written) = fs::metadata(manifest).and_then(|file| file.modified()) else {
            return self.inspect(id);
        };
        let known = || self.listed.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, run)) = known().get(id)
            && *at == written
        {
            return Ok(run.clone());
        }
        let run = self.inspect(id)?;
        known().insert(id.clone(), (written, run.clone()));
        Ok(run)
    }

    /// Complete JSON lines only. A partial trailing write will appear on the next read.
    pub fn events(&self, id: &RunId) -> Result<Vec<RunEvent>> {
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
        Ok(self.archive(id)?.read_events()?)
    }

    pub fn compare(&self, left: &RunId, right: &RunId) -> Result<Comparison> {
        self.compare_with_model(left, right)
            .map(|(comparison, _)| comparison)
    }

    pub(crate) fn compare_with_model(
        &self,
        left: &RunId,
        right: &RunId,
    ) -> Result<(Comparison, Model)> {
        let left = self.archive(left)?;
        let right = self.archive(right)?;
        let model = left.manifest().model;
        if model != right.manifest().model {
            return Err(Error::invalid("compare two runs of the same model"));
        }
        Ok((compare(&left, &right)?, model))
    }

    pub fn cancel(&self, id: &RunId) -> Result<()> {
        self.cancel_with_model(id).map(|_| ())
    }

    pub(crate) fn cancel_with_model(&self, id: &RunId) -> Result<Model> {
        self.request(id, "cancel")
    }

    pub fn interrupt(&self, id: &RunId) -> Result<()> {
        self.request(id, "interrupt").map(|_| ())
    }

    fn request(&self, id: &RunId, action: &str) -> Result<Model> {
        let stopped = || Error::Conflict("run already finished, inspect its final state".into());
        let manifest = self.inspect(id)?;
        if manifest.state.is_terminal() {
            return Err(stopped());
        }
        match File::create_new(self.live(id).join(action)) {
            Ok(_) => Ok(manifest.model),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => Ok(manifest.model),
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

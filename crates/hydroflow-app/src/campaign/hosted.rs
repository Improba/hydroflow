use std::{
    fs::{self, File, TryLockError},
    io::{self, PipeWriter, Read, Write},
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread::{self, JoinHandle},
};

use hydroflow_model::manifest::RunId;
use rustix::fs::{Mode, OFlags, open, openat};
use signal_hook::{
    SigId,
    consts::{SIGINT, SIGTERM},
    flag,
    low_level::{emulate_default_handler, pipe, unregister},
};

use super::{CampaignBundle, CampaignReport, inputs::open_regular, snapshot};
use crate::{Application, Error, Result};

#[derive(Debug, Default)]
pub(crate) struct HostedCampaigns {
    stopping: AtomicBool,
    coordinator: Mutex<Option<JoinHandle<()>>>,
}

/// Stops and reaps hosted campaign workers on normal exit, SIGINT or SIGTERM.
pub struct CampaignShutdown {
    app: Application,
    registrations: Vec<SigId>,
    wakeup: PipeWriter,
    watcher: Option<JoinHandle<()>>,
}

impl Drop for CampaignShutdown {
    fn drop(&mut self) {
        self.app.stop_campaigns();
        for id in self.registrations.drain(..) {
            unregister(id);
        }
        let _ = self.wakeup.write_all(&[0]);
        if let Some(watcher) = self.watcher.take() {
            let _ = watcher.join();
        }
    }
}

impl Application {
    /// Install campaign shutdown handling for a local host executable.
    pub fn campaign_shutdown(&self) -> io::Result<CampaignShutdown> {
        // A pipe keeps signal delivery available when socket operations are restricted.
        let (mut reader, writer) = io::pipe()?;
        let mut shutdown = CampaignShutdown {
            app: self.clone(),
            registrations: Vec::new(),
            wakeup: writer,
            watcher: None,
        };
        let signal = Arc::new(AtomicUsize::new(0));
        for sig in [SIGINT, SIGTERM] {
            shutdown.registrations.push(flag::register_usize(
                sig,
                Arc::clone(&signal),
                sig as usize,
            )?);
            shutdown
                .registrations
                .push(pipe::register(sig, shutdown.wakeup.try_clone()?)?);
        }
        let app = self.clone();
        shutdown.watcher = Some(
            thread::Builder::new()
                .name("campaign-shutdown".into())
                .spawn(move || {
                    let _ = reader.read_exact(&mut [0]);
                    let signal = signal.load(Ordering::Acquire) as i32;
                    if signal != 0 {
                        app.stop_campaigns();
                        if emulate_default_handler(signal).is_err() {
                            std::process::exit(128 + signal);
                        }
                    }
                })?,
        );
        Ok(shutdown)
    }

    fn stop_campaigns(&self) {
        self.hosted.stopping.store(true, Ordering::Release);
        // Keep the lock until workers have exited, including concurrent shutdown calls.
        let mut slot = self.hosted.coordinator.lock().unwrap();
        if let Some(coordinator) = slot.take() {
            let _ = coordinator.join();
        }
    }

    pub(crate) fn launch_campaign(&self, bundle: CampaignBundle) -> Result<RunId> {
        let campaign = bundle.prepare()?;
        let mut slot = self.hosted.coordinator.lock().unwrap();
        if self.hosted.stopping.load(Ordering::Acquire) {
            return Err(Error::Conflict("The local host is shutting down.".into()));
        }
        if slot.as_ref().is_some_and(|job| !job.is_finished()) {
            return Err(busy());
        }
        let admission = reserve(self.root())?;
        let (report, snapshot, lease) = self.initialize_campaign(&campaign)?;
        let id = report.campaign_id.clone();
        let result_dir = snapshot.clone();
        let app = self.clone();
        let coordinator = thread::Builder::new()
            .name(id.as_str().into())
            .spawn(move || {
                let (_admission, _lease) = (admission, lease);
                let result = app.execute_campaign(&campaign, report, &snapshot, || {
                    app.hosted.stopping.load(Ordering::Acquire)
                });
                if let Err(why) = result {
                    eprintln!("Could not finish campaign report: {why}");
                }
            })
            .inspect_err(|_| {
                let _ = fs::remove_dir_all(result_dir);
            })?;
        *slot = Some(coordinator);
        Ok(id)
    }

    pub(crate) fn campaign_result(&self, id: &RunId) -> Result<CampaignReport> {
        let directory = open_report_dir(&self.root().join(".campaigns"), id).map_err(|why| {
            if why.kind() == io::ErrorKind::NotFound {
                Error::NotFound(format!("No campaign with ID {}.", id.as_str()))
            } else {
                why.into()
            }
        })?;
        let read = || -> Result<CampaignReport> {
            let file = open_regular(&directory, Path::new("result.json"))?;
            let report: CampaignReport = serde_json::from_reader(file)?;
            if &report.campaign_id != id {
                return Err(Error::Conflict(
                    "Campaign report ID differs from its directory.".into(),
                ));
            }
            Ok(report)
        };
        let report = read()?;
        if terminal(&report) {
            return Ok(report);
        }
        let lease = match open_regular(&directory, Path::new("lease")) {
            Ok(file) => file,
            Err(why) if why.kind() == io::ErrorKind::NotFound => return Err(stopped()),
            Err(why) => return Err(why.into()),
        };
        match lease.try_lock_shared() {
            Err(TryLockError::WouldBlock) => Ok(report),
            Err(TryLockError::Error(why)) => Err(why.into()),
            Ok(()) => {
                // The coordinator may have published the final result since our first read.
                let report = read()?;
                if terminal(&report) {
                    Ok(report)
                } else {
                    Err(stopped())
                }
            }
        }
    }
}

fn terminal(report: &CampaignReport) -> bool {
    report.runs.iter().all(|row| row.state.is_terminal())
}

fn busy() -> Error {
    Error::Conflict("A hosted campaign is already active in this run root.".into())
}

fn stopped() -> Error {
    Error::Conflict("The campaign coordinator stopped before saving a terminal report. Inspect any published runs.".into())
}

fn open_report_dir(parent: &Path, id: &RunId) -> io::Result<File> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let parent = open(parent, flags, Mode::empty())?;
    Ok(File::from(openat(
        parent,
        id.as_str(),
        flags,
        Mode::empty(),
    )?))
}

fn reserve(root: &Path) -> Result<File> {
    let parent = snapshot::directory(root)?;
    let flags =
        OFlags::WRONLY | OFlags::CREATE | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
    let lock = File::from(
        open(parent.join("hosted.lock"), flags, Mode::RUSR | Mode::WUSR)
            .map_err(io::Error::from)?,
    );
    if !lock.metadata()?.is_file() {
        return Err(Error::invalid(
            "Use a regular file for the campaign admission lock.",
        ));
    }
    match lock.try_lock() {
        Ok(()) => Ok(lock),
        Err(TryLockError::WouldBlock) => Err(busy()),
        Err(TryLockError::Error(why)) => Err(why.into()),
    }
}

#[cfg(test)]
#[path = "hosted_tests.rs"]
mod tests;

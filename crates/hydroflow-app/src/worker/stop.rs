use std::{
    io,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use hydroflow_model::manifest::RunState;
use signal_hook::{
    SigId,
    consts::{SIGINT, SIGTERM, SIGUSR1},
    flag, low_level,
};

pub(super) struct StopRequests {
    cancel_flag: Arc<AtomicBool>,
    interrupt_flag: Arc<AtomicBool>,
    registrations: Vec<SigId>,
    cancel_marker: PathBuf,
    interrupt_marker: PathBuf,
}

impl StopRequests {
    pub(super) fn install(live: &Path) -> io::Result<Self> {
        let mut requests = Self {
            cancel_flag: Arc::new(AtomicBool::new(false)),
            interrupt_flag: Arc::new(AtomicBool::new(false)),
            registrations: Vec::new(),
            cancel_marker: live.join("cancel"),
            interrupt_marker: live.join("interrupt"),
        };
        for (signal, target) in [
            (SIGUSR1, &requests.cancel_flag),
            (SIGTERM, &requests.interrupt_flag),
            (SIGINT, &requests.interrupt_flag),
        ] {
            requests
                .registrations
                .push(flag::register(signal, Arc::clone(target))?);
        }
        Ok(requests)
    }

    pub(super) fn queued_cancelled(&self) -> io::Result<bool> {
        self.cancel_marker.try_exists()
    }

    pub(super) fn state(&self) -> io::Result<Option<RunState>> {
        if self.interrupt_flag.load(Ordering::SeqCst) || self.interrupt_marker.try_exists()? {
            return Ok(Some(RunState::Interrupted));
        }
        if self.cancel_flag.load(Ordering::SeqCst) || self.queued_cancelled()? {
            return Ok(Some(RunState::Cancelled));
        }
        Ok(None)
    }
}

impl Drop for StopRequests {
    fn drop(&mut self) {
        for registration in self.registrations.drain(..) {
            low_level::unregister(registration);
        }
    }
}

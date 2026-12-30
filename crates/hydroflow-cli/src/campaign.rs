use std::{
    ffi::OsString,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use hydroflow_app::{Application, campaign::PreparedCampaign, model::manifest::RunState};
use signal_hook::{
    consts::{SIGINT, SIGTERM},
    flag,
};

use crate::{FAILURE, Failure, INTERRUPTED, INVALID_STUDY, Result, json};

pub(super) fn dispatch(root: &Path, args: &[OsString]) -> Result<u8> {
    let [command, file] = args else {
        return Err(Failure::usage());
    };
    if command != "run" {
        return Err(Failure::usage());
    }

    let campaign = PreparedCampaign::load(Path::new(file))
        .map_err(|error| Failure::new(INVALID_STUDY, error))?;
    let interrupted = Arc::new(AtomicBool::new(false));
    for signal in [SIGINT, SIGTERM] {
        flag::register(signal, Arc::clone(&interrupted))?;
    }
    let report = Application::local(root)?
        .run_campaign(&campaign, || interrupted.load(Ordering::Relaxed))?;
    json(&report)?;
    Ok(
        if report
            .runs
            .iter()
            .all(|row| row.state == RunState::Completed)
        {
            0
        } else if interrupted.load(Ordering::Relaxed) {
            INTERRUPTED
        } else {
            FAILURE
        },
    )
}

pub(super) mod slurm;

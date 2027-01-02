use std::{ffi::OsString, fs, path::Path};

use hydroflow_app::{Application, Error, campaign::PreparedCampaign};

use crate::{FAILURE, Failure, INVALID_STUDY, Result, json, run_with};

mod batch;
mod collection;
mod inventory;
mod mapping;
mod scheduler;
mod submission;

pub(crate) fn dispatch(args: &[OsString]) -> Result<u8> {
    match args {
        [operation, campaign, destination] if operation == "prepare" => {
            let campaign = PreparedCampaign::load(Path::new(campaign))
                .map_err(|why| Failure::new(INVALID_STUDY, why))?;
            let map = batch::prepare(&campaign, Path::new(destination))?;
            json(&map)
        }
        [operation, directory] if operation == "verify" => {
            json(&batch::open(Path::new(directory))?.map)
        }
        [operation, directory, options @ ..] if operation == "submit" => {
            let hold = match options {
                [] => false,
                [flag] if flag == "--hold" => true,
                _ => return Err(Failure::usage()),
            };
            let batch = batch::open(Path::new(directory))?;
            json(&submission::Submission::submit(batch, hold)?)
        }
        [operation, directory] if operation == "status" || operation == "cancel" => {
            let batch = batch::open(Path::new(directory))?;
            let submission = submission::Submission::open(&batch)?;
            let status = if operation == "status" {
                scheduler::status(&submission, &batch.map.tasks)?
            } else {
                scheduler::cancel(&submission, &batch.map.tasks)?
            };
            json(&status)
        }
        [operation, directory, destination] if operation == "collect" => {
            let batch = batch::open(Path::new(directory))?;
            let submission = submission::Submission::open(&batch)?;
            let status = scheduler::status(&submission, &batch.map.tasks)?;
            let report = collection::collect(&batch, &submission, status, Path::new(destination))?;
            json(&report)?;
            Ok(if report.all_verified() { 0 } else { FAILURE })
        }
        [operation, directory, index] if operation == "task" => {
            let index = index
                .to_str()
                .filter(|s| s.bytes().all(|c| c.is_ascii_digit()))
                .and_then(|s| s.parse::<usize>().ok())
                .ok_or_else(Failure::usage)?;
            let batch = batch::open(Path::new(directory))?;
            let task = batch
                .map
                .tasks
                .get(index)
                .ok_or_else(|| Error::invalid("array task index is outside the batch"))?;
            let study = &batch.studies[index];
            let root = submission::task_runs_directory(&batch, task)?;
            fs::create_dir_all(&root)?;
            if !fs::symlink_metadata(&root)?.is_dir() {
                return Err(Error::invalid("use a local directory for batch run archives").into());
            }
            let app = Application::new(&root, &batch.root.join("bin/hydroflow-runner"))?;
            run_with(app, study.model, &[], |app| {
                app.launch_fresh_with_id(study, &task.run_id)
            })
        }
        _ => Err(Failure::usage()),
    }
}

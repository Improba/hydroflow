use std::{ffi::OsString, fs, path::Path};

use hydroflow_app::{Application, Error, campaign::PreparedCampaign};

use crate::{Failure, INVALID_STUDY, Result, json, run_with};

mod batch;
mod inventory;
mod mapping;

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
            let root = batch.root.join("runs");
            fs::create_dir_all(&root)?;
            if !fs::symlink_metadata(&root)?.is_dir() {
                return Err(Error::invalid("use a local directory for batch run archives").into());
            }
            let app = Application::new(&root, &batch.root.join("bin/hydroflow-runner"))?;
            run_with(app, study.model, |app| {
                app.launch_fresh_with_id(study, &task.run_id)
            })
        }
        _ => Err(Failure::usage()),
    }
}

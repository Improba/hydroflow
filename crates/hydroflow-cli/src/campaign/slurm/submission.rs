use std::{
    env,
    fs::{self, DirBuilder, File},
    io::{self, Read},
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
};

use hydroflow_app::{
    Error, Result, decode_json,
    model::{contract::Version1, manifest::Sha256},
};
use serde::{Deserialize, Serialize};

use super::{
    batch::{Batch, Stage, publish},
    inventory::{Directory, write_json},
    mapping::Task,
    scheduler,
};

const DIRECTORY: &str = "submission";
const RECORD: &str = "job.json";

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Submission {
    schema_version: Version1,
    pub job_id: u32,
    pub job_name: String,
    batch_directory: PathBuf,
    payload_sha256: Sha256,
    tasks: Vec<Task>,
}

impl Submission {
    pub fn last_task_index(&self) -> u32 {
        self.tasks.last().expect("a verified batch has tasks").index
    }

    pub fn submit(batch: Batch, hold: bool) -> Result<Self> {
        let root = batch.root.join(DIRECTORY);
        let batch_path = batch
            .root
            .to_str()
            .ok_or_else(|| Error::invalid("Slurm requires a UTF-8 batch directory"))?;
        let job_name = new_job_name()?;
        match DirBuilder::new().mode(0o700).create(&root) {
            Ok(()) => (),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                return Err(Error::invalid(
                    "this batch already has a Slurm submission or an unfinished submission attempt",
                ));
            }
            Err(error) => return Err(error.into()),
        }
        let stage = Stage::create(&root)?;
        write_json(&root.join("attempt.json"), &job_name)?;
        fs::create_dir(root.join("runs"))?;
        File::open(&root)?.sync_all()?;
        File::open(&batch.root)?.sync_all()?;

        // Slurm must not start a task before the job ID is durably bound to this batch.
        let job_id = scheduler::submit(batch_path, &job_name).map_err(|why| {
            Error::invalid(format!(
                "Slurm submission {job_name} could not be recorded: {why}"
            ))
        })?;
        let submission = Self {
            schema_version: Version1,
            job_id,
            job_name,
            batch_directory: batch.root,
            payload_sha256: batch.payload_sha256,
            tasks: batch.map.tasks,
        };
        let persisted = (|| {
            let staged = stage.0.join(RECORD);
            write_json(&staged, &submission)?;
            publish(&staged, &root.join(RECORD))?;
            Ok::<(), Error>(())
        })();
        if let Err(why) = persisted {
            return Err(Error::invalid(format!(
                "Slurm job {} ({}) was held but recording it failed: {why}",
                submission.job_id, submission.job_name,
            )));
        }
        if !hold {
            scheduler::release(job_id).map_err(|why| {
                Error::invalid(format!(
                    "Slurm job {job_id} was recorded but release failed: {why}"
                ))
            })?;
        }
        Ok(submission)
    }

    pub fn open(batch: &Batch) -> Result<Self> {
        let root = batch.root.join(DIRECTORY);
        require_directory(&root)?;
        let directory = Directory::open(&root)?;
        let record: Self = decode_json(&directory.read_named(RECORD)?)?;
        let attempt: String = decode_json(&directory.read_named("attempt.json")?)?;
        if record.job_id == 0
            || record.batch_directory != batch.root
            || record.payload_sha256 != batch.payload_sha256
            || record.tasks != batch.map.tasks
            || record.job_name != attempt
            || !record
                .job_name
                .strip_prefix("hydroflow-")
                .is_some_and(|name| {
                    name.len() == 32
                        && name
                            .bytes()
                            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
                })
        {
            return Err(Error::invalid(
                "Slurm submission does not belong to this verified batch",
            ));
        }
        Ok(record)
    }

    pub fn runs_directory(&self) -> PathBuf {
        self.batch_directory.join(DIRECTORY).join("runs")
    }
}

pub(super) fn task_runs_directory(batch: &Batch, task: &Task) -> Result<PathBuf> {
    let Some(job_id) = env::var_os("SLURM_ARRAY_JOB_ID") else {
        return Ok(batch.root.join("runs"));
    };
    let record = Submission::open(batch)?;
    if job_id != record.job_id.to_string().as_str()
        || env::var_os("SLURM_ARRAY_TASK_ID").as_deref() != Some(task.index.to_string().as_ref())
        || env::var_os("SLURM_JOB_NAME").is_some_and(|name| name != record.job_name.as_str())
    {
        return Err(Error::invalid(
            "Slurm task does not match the recorded submission",
        ));
    }
    let root = record.runs_directory();
    require_directory(&root)?;
    Ok(root)
}

pub(super) fn require_directory(path: &Path) -> Result<()> {
    if !fs::symlink_metadata(path)?.is_dir() {
        return Err(Error::invalid(format!(
            "expected a local directory at {}",
            path.display()
        )));
    }
    Ok(())
}

fn new_job_name() -> io::Result<String> {
    let mut random = [0; 16];
    File::open("/dev/urandom")?.read_exact(&mut random)?;
    Ok(format!("hydroflow-{:032x}", u128::from_be_bytes(random)))
}

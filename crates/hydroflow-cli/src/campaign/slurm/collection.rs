use std::{
    collections::BTreeSet,
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

use hydroflow_app::{
    Error, Result, RunArchive,
    model::manifest::{RelativePath, RunState},
};
use serde::Serialize;

use super::{
    batch::{Batch, Stage, publish},
    inventory::Directory,
    mapping::Task,
    scheduler::{Status, TaskStatus},
    submission::{Submission, require_directory},
};

#[derive(Serialize)]
pub(super) struct Collection<'a> {
    job_id: u32,
    tasks: Vec<Row<'a>>,
}

impl Collection<'_> {
    pub fn all_verified(&self) -> bool {
        self.tasks.iter().all(|row| row.collection == "verified")
    }
}

#[derive(Serialize)]
struct Row<'a> {
    #[serde(flatten)]
    task: TaskStatus<'a>,
    collection: &'static str,
    archive: Option<PathBuf>,
    error: Option<String>,
}

pub(super) fn collect<'a>(
    batch: &'a Batch,
    submission: &Submission,
    status: Status<'a>,
    destination: &Path,
) -> Result<Collection<'a>> {
    let name = destination
        .file_name()
        .ok_or_else(|| Error::invalid("expected a collection directory name"))?;
    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .canonicalize()?;
    let destination = parent.join(name);
    if destination.starts_with(&batch.root) {
        return Err(Error::invalid(
            "the collection directory must be outside the batch",
        ));
    }
    match fs::create_dir(&destination) {
        Ok(()) => File::open(parent)?.sync_all()?,
        Err(why) if why.kind() == io::ErrorKind::AlreadyExists => require_directory(&destination)?,
        Err(why) => return Err(why.into()),
    }
    let runs = submission.runs_directory();
    Ok(Collection {
        job_id: status.job_id,
        tasks: status
            .tasks
            .into_iter()
            .zip(&batch.map.tasks)
            .map(|(state, task)| collect_row(state, task, &runs, &destination))
            .collect(),
    })
}

fn collect_row<'a>(state: TaskStatus<'a>, task: &Task, runs: &Path, destination: &Path) -> Row<'a> {
    let collection = match state.state.as_str() {
        "COMPLETED" => "invalid",
        "CANCELLED" => "cancelled",
        _ if state.terminal() => "failed",
        _ => "pending",
    };
    let mut row = Row {
        task: state,
        collection,
        archive: None,
        error: None,
    };
    if row.task.state == "COMPLETED" {
        let source = runs.join(task.run_id.as_str());
        match require_directory(runs).and_then(|()| require_directory(&source)) {
            Ok(()) => {
                let target = destination.join(task.run_id.as_str());
                match verify_and_publish(task, &source, &target, destination) {
                    Ok(()) => {
                        row.collection = "verified";
                        row.archive = Some(target);
                    }
                    Err(why) => row.error = Some(why.to_string()),
                }
            }
            Err(why) => {
                if matches!(&why, Error::Io(error) if error.kind() == io::ErrorKind::NotFound) {
                    row.collection = "missing";
                }
                row.error = Some(why.to_string());
            }
        }
    }
    row
}

fn verify_and_publish(task: &Task, source: &Path, target: &Path, destination: &Path) -> Result<()> {
    let archive = RunArchive::open(source)?;
    let manifest = archive.manifest();
    if manifest.state != RunState::Completed
        || manifest.run_id != task.run_id
        || manifest.resolved_study_sha256 != task.resolved_study_sha256
        || manifest.engine.threads.get() != task.threads
        || manifest.resources.cpu_threads.get() != task.threads
        || archive.study().runtime_ms() != task.max_runtime_ms
        || manifest.resumed_from.is_some()
    {
        return Err(Error::invalid(
            "archive identity, completion or resources differ from the batch task",
        ));
    }

    let source = Directory::open(source)?;
    let manifest_path = RelativePath::new("manifest.json")?;
    let manifest_bytes = source.read(&manifest_path)?;
    let identical = |path: &Path| -> Result<()> {
        let copied = RunArchive::open(path)?;
        if copied.manifest() != manifest
            || Directory::open(path)?.read(&manifest_path)? != manifest_bytes
        {
            return Err(Error::invalid(
                "collection archive differs from the verified Slurm output",
            ));
        }
        Ok(())
    };
    match fs::symlink_metadata(target) {
        Ok(_) => return identical(target),
        Err(why) if why.kind() == io::ErrorKind::NotFound => (),
        Err(why) => return Err(why.into()),
    }

    let stage = Stage::create(destination)?;
    let mut directories = BTreeSet::new();
    for path in
        std::iter::once(&manifest_path).chain(manifest.artefacts.iter().map(|file| &file.path))
    {
        let target = stage.0.join(path.as_str());
        let parent = target.parent().expect("archive files have a parent");
        fs::create_dir_all(parent)?;
        directories.extend(
            parent
                .ancestors()
                .take_while(|path| path.starts_with(&stage.0))
                .map(Path::to_path_buf),
        );
        let mut file = File::create_new(&target)?;
        io::copy(&mut source.file(path)?, &mut file)?;
        file.sync_all()?;
    }
    for path in directories.into_iter().rev() {
        File::open(path)?.sync_all()?;
    }
    identical(&stage.0)?;
    match publish(&stage.0, target) {
        Ok(()) => Ok(()),
        Err(why) if why.kind() == io::ErrorKind::AlreadyExists => identical(target),
        Err(why) => Err(why.into()),
    }
}

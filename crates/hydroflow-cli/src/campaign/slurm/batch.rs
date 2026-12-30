use std::{
    collections::BTreeMap,
    env,
    fs::{self, DirBuilder, File},
    io,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use hydroflow_app::{
    Error, Result,
    campaign::{Campaign, PreparedCampaign},
    decode_json,
    model::{manifest::Sha256, study::Study},
    resolved_study_sha256, validate_study,
};
use rustix::fs::{CWD, RenameFlags, renameat_with};
use sha2::{Digest, Sha256 as Hasher};

use super::{
    inventory::{Directory, Inventory, executable, write, write_json},
    mapping::{TaskMap, source_path},
};

pub(super) struct Batch {
    pub root: PathBuf,
    pub map: TaskMap,
    pub studies: Vec<Study>,
    pub payload_sha256: Sha256,
}

pub(super) fn prepare(campaign: &PreparedCampaign, destination: &Path) -> Result<TaskMap> {
    let name = destination
        .file_name()
        .ok_or_else(|| Error::invalid("expected a batch directory name"))?;
    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .canonicalize()?;
    let destination = parent.join(name);
    let stage = Stage::create(&parent)?;
    let map = TaskMap::from_studies(
        campaign.original_bytes(),
        campaign.max_parallel(),
        campaign
            .runs()
            .iter()
            .map(|run| (&run.entry().id, run.study(), run.resolved_sha256())),
    )?;
    write_batch(&stage.0, campaign, &map)?;
    publish(&stage.0, &destination)?;
    Ok(map)
}

fn write_batch(root: &Path, campaign: &PreparedCampaign, map: &TaskMap) -> Result<()> {
    write(&root.join("campaign.json"), campaign.original_bytes())?;
    write_json(&root.join("tasks.json"), map)?;
    let script = root.join("array.sh");
    write(&script, map.script().as_bytes())?;
    executable(&script)?;

    let bin = root.join("bin");
    fs::create_dir(&bin)?;
    let cli = env::current_exe()?;
    fs::copy(&cli, bin.join("hydroflow"))?;
    fs::copy(
        cli.with_file_name("hydroflow-runner"),
        bin.join("hydroflow-runner"),
    )?;
    executable(&bin.join("hydroflow"))?;
    executable(&bin.join("hydroflow-runner"))?;
    File::open(bin)?.sync_all()?;

    let studies = root.join("studies");
    fs::create_dir(&studies)?;
    for (run, task) in campaign.runs().iter().zip(&map.tasks) {
        let directory = studies.join(task.id.as_str());
        fs::create_dir(&directory)?;
        write(&directory.join("source.json"), run.original_bytes())?;
        write(&root.join(task.study.as_str()), run.resolved_bytes())?;
        File::open(directory)?.sync_all()?;
    }
    File::open(studies)?.sync_all()?;
    let directory = Directory::open(root)?;
    let inventory = Inventory::collect(&directory, map.payload_paths()?)?;
    write_json(&root.join("inventory.json"), &inventory)?;
    File::open(root)?.sync_all()?;
    Ok(())
}

pub(super) fn open(root: &Path) -> Result<Batch> {
    let directory = Directory::open(root)?;
    let map: TaskMap = decode_json(&directory.read_named("tasks.json")?)?;
    let inventory_bytes = directory.read_named("inventory.json")?;
    let inventory: Inventory = decode_json(&inventory_bytes)?;
    inventory.verify(&directory, map.payload_paths()?)?;
    for path in ["array.sh", "bin/hydroflow", "bin/hydroflow-runner"] {
        directory.require_executable(path)?;
    }
    let original = directory.read_named("campaign.json")?;
    let campaign = Campaign::decode(&original)?;
    let mut sources = BTreeMap::new();
    let mut resolved = Vec::with_capacity(campaign.runs.len());
    for entry in &campaign.runs {
        let source = directory.read(&source_path(&entry.id)?)?;
        let source_digest = Hasher::digest(&source);
        if sources
            .insert(&entry.study, source_digest)
            .is_some_and(|digest| digest != source_digest)
        {
            return Err(Error::invalid(
                "batch staged different bytes for the same study path",
            ));
        }
        let study = validate_study(&source)?;
        let digest = resolved_study_sha256(&study)?;
        resolved.push((study, digest));
    }
    let expected = TaskMap::from_studies(
        &original,
        campaign.max_parallel,
        campaign
            .runs
            .iter()
            .zip(&resolved)
            .map(|(entry, (study, digest))| (&entry.id, study, digest)),
    )?;
    if expected != map {
        return Err(Error::invalid(
            "array task map differs from the staged campaign",
        ));
    }
    if directory.read_named("array.sh")? != map.script().as_bytes() {
        return Err(Error::invalid(
            "array script differs from the verified task map",
        ));
    }
    for task in &map.tasks {
        let bytes = directory.read(&task.study)?;
        let digest = format!("{:x}", Hasher::digest(&bytes));
        if digest != task.resolved_study_sha256.as_str() {
            return Err(Error::invalid(
                "resolved study differs from the verified task map",
            ));
        }
    }

    Ok(Batch {
        root: directory.path().to_owned(),
        map,
        studies: resolved.into_iter().map(|(study, _)| study).collect(),
        payload_sha256: Sha256::new(&format!("{:x}", Hasher::digest(&inventory_bytes)))?,
    })
}

pub(super) fn publish(source: &Path, destination: &Path) -> io::Result<()> {
    renameat_with(CWD, source, CWD, destination, RenameFlags::NOREPLACE)
        .map_err(io::Error::from)?;
    File::open(destination.parent().expect("publication has a parent"))?.sync_all()
}

pub(super) struct Stage(pub PathBuf);

impl Stage {
    pub fn create(parent: &Path) -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let next = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!(".hydroflow-batch-{}-{next}", std::process::id()));
            match DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(why) if why.kind() == io::ErrorKind::AlreadyExists => (),
                Err(why) => return Err(why),
            }
        }
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

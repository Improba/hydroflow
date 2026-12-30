use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

use hydroflow_model::{
    contract::Version1,
    manifest::{RelativePath, RunId, Sha256},
};
use serde::{Deserialize, Serialize};

use super::{CampaignReport, PreparedCampaign, inputs::digest};
use crate::{Error, Result, write_json};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Inventory {
    schema_version: Version1,
    pub(crate) campaign_sha256: Sha256,
    pub(crate) runs: Vec<Entry>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Entry {
    pub(crate) id: RunId,
    pub(crate) study: RelativePath,
    pub(crate) original_sha256: Sha256,
    pub(crate) resolved_study_sha256: Sha256,
}

/// Publish the whole input snapshot before any worker receives a run.
pub(super) fn publish(
    root: &Path,
    campaign: &PreparedCampaign,
    report: &CampaignReport,
) -> Result<(PathBuf, File)> {
    let parent = directory(root)?;
    let id = report.campaign_id.as_str();
    let destination = parent.join(id);
    let staging = parent.join(format!(".staging-{id}"));
    fs::create_dir(&staging)?;

    let result = (|| {
        let lease = File::create_new(staging.join("lease"))?;
        lease.lock()?;
        write_snapshot(&staging, campaign, report)?;
        publish_directory(&staging, &destination)?;
        File::open(parent)?.sync_all()?;
        Ok((destination, lease))
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(staging);
    }
    result
}

pub(super) fn directory(root: &Path) -> Result<PathBuf> {
    let parent = root.join(".campaigns");
    fs::create_dir_all(&parent)?;
    if !fs::symlink_metadata(&parent)?.is_dir() {
        return Err(Error::invalid("use a local directory for campaign records"));
    }
    Ok(parent)
}

fn write_snapshot(
    staging: &Path,
    campaign: &PreparedCampaign,
    report: &CampaignReport,
) -> Result<()> {
    write_bytes(&staging.join("campaign.json"), campaign.original_bytes())?;
    let studies = staging.join("studies");
    fs::create_dir(&studies)?;
    let mut runs = Vec::with_capacity(campaign.runs().len());
    for run in campaign.runs() {
        let entry = run.entry();
        let directory = studies.join(entry.id.as_str());
        fs::create_dir(&directory)?;
        write_bytes(&directory.join("source.json"), run.original_bytes())?;
        write_bytes(&directory.join("study.resolved.json"), run.resolved_bytes())?;
        File::open(directory)?.sync_all()?;
        runs.push(Entry {
            id: entry.id.clone(),
            study: entry.study.clone(),
            original_sha256: run.original_sha256().clone(),
            resolved_study_sha256: run.resolved_sha256().clone(),
        });
    }
    File::open(studies)?.sync_all()?;
    let inventory = Inventory {
        schema_version: Version1,
        campaign_sha256: digest(campaign.original_bytes()),
        runs,
    };
    write_bytes(
        &staging.join("inputs.json"),
        &serde_json::to_vec_pretty(&inventory)?,
    )?;
    write_json(&staging.join("result.json"), report)?;
    File::open(staging.join("result.json"))?.sync_all()?;
    File::open(staging)?.sync_all()?;
    Ok(())
}

fn write_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = File::create_new(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn publish_directory(source: &Path, destination: &Path) -> Result<()> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};

    renameat_with(CWD, source, CWD, destination, RenameFlags::NOREPLACE)
        .map_err(std::io::Error::from)?;
    Ok(())
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn publish_directory(_source: &Path, _destination: &Path) -> Result<()> {
    Err(Error::invalid(
        "atomic campaign publication is unavailable on this platform",
    ))
}

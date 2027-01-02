//! Attribute an MCP call using typed study identities and local records.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, Read},
};

use hydroflow_model::manifest::{RunId, RunManifest, Sha256};
use rustix::fs::{Mode, OFlags, fstat, open, openat};
use serde_json::Value;
use sha2::{Digest, Sha256 as Hasher};

use super::{ActivityTool, DIRECTORY_FLAGS, directory_at};
use crate::{
    Application,
    campaign::{Campaign, CampaignBundle, CampaignInventory, MAX_BUNDLE_BYTES},
    decode_json, resolved_study_sha256, validate_study,
};

// Only the selected root's manifests and small campaign inventories identify
// a study for calls that supply run or campaign IDs instead of study bytes.
const RUN_MANIFEST_LIMIT: u64 = 16 * 1024 * 1024;
const CAMPAIGN_INVENTORY_LIMIT: u64 = 32 * 1024;

#[derive(Default)]
pub struct ActivityScope {
    pub studies: BTreeSet<Sha256>,
    pub storage_error: Option<io::Error>,
}

impl ActivityScope {
    fn add_lookup(&mut self, result: io::Result<impl IntoIterator<Item = Sha256>>) {
        match result {
            Ok(studies) => self.studies.extend(studies),
            Err(why) if expected_record_error(&why) => (),
            Err(why) => {
                self.storage_error.get_or_insert(why);
            }
        }
    }
}

pub fn activity_studies(
    app: &Application,
    tool: ActivityTool,
    arguments: &Value,
    output: Option<&Value>,
) -> ActivityScope {
    use ActivityTool::*;

    let mut scope = ActivityScope::default();
    match tool {
        Validate | Estimate | Launch => {
            scope.studies.extend(
                digest_field(output, "resolved_study_sha256").or_else(|| study(app, arguments)),
            );
        }
        Variant => {
            scope.studies.extend(study(app, &arguments["study"]));
            scope.studies.extend(digest_field(output, "study_sha256"));
        }
        Resume | Inspect | Monitor | Cancel | ExportSeries => {
            let identified = (tool == Resume)
                .then(|| digest_field(output, "resolved_study_sha256"))
                .flatten();
            if let Some(digest) = identified {
                scope.studies.insert(digest);
            } else {
                scope.add_lookup(run_study(app, &arguments["run_id"]));
            }
        }
        StudySummary => {
            // Only a valid selection whose summary failed needs a fallback lookup.
            // Divide the ordinary per-file budget across all selected runs.
            if let Some(ids) = arguments["run_ids"].as_array()
                && (1..=crate::summary::MAX_SUMMARY_RUNS).contains(&ids.len())
            {
                let share = RUN_MANIFEST_LIMIT / ids.len() as u64;
                for id in ids {
                    scope.add_lookup(lookup_run(app, id, share));
                }
            }
        }
        Compare => {
            scope.add_lookup(run_study(app, &arguments["left_run_id"]));
            scope.add_lookup(run_study(app, &arguments["right_run_id"]));
        }
        CampaignLaunch => scope
            .studies
            .extend(campaign_bundle(arguments).into_iter().flatten()),
        CampaignResult => scope.add_lookup(campaign_studies(app, &arguments["campaign_id"])),
        Plan => (),
    }
    scope
}

fn digest_field(value: Option<&Value>, field: &str) -> Option<Sha256> {
    Sha256::new(value?.get(field)?.as_str()?).ok()
}

fn study(app: &Application, value: &Value) -> Option<Sha256> {
    let input = serde_json::to_vec(value).ok()?;
    resolved_study_sha256(&validate_study(&app.submitted(&input).ok()?).ok()?).ok()
}

fn campaign_bundle(arguments: &Value) -> Option<Vec<Sha256>> {
    let input = serde_json::to_vec(arguments).ok()?;
    let bundle = CampaignBundle::decode(&input).ok()?.prepare().ok()?;
    Some(
        bundle
            .runs()
            .iter()
            .map(|run| run.resolved_sha256().clone())
            .collect(),
    )
}

fn run_study(app: &Application, value: &Value) -> io::Result<Option<Sha256>> {
    lookup_run(app, value, RUN_MANIFEST_LIMIT)
}

fn lookup_run(app: &Application, value: &Value, limit: u64) -> io::Result<Option<Sha256>> {
    let Some(id) = value.as_str().and_then(|value| RunId::new(value).ok()) else {
        return Ok(None);
    };
    let root = File::from(open(app.root(), DIRECTORY_FLAGS, Mode::empty())?);
    let read = |parent: &File, terminal: bool| -> io::Result<Sha256> {
        let directory = directory_at(parent, id.as_str())?;
        let manifest: RunManifest = read_record(&directory, "manifest.json", limit)?;
        manifest.validate().map_err(|_| invalid_record())?;
        if manifest.run_id != id || manifest.state.is_terminal() != terminal {
            return Err(invalid_record());
        }
        let digest = manifest.resolved_study_sha256;
        if terminal {
            const STUDY: &str = "study.resolved.json";
            let listed = manifest
                .artefacts
                .iter()
                .any(|entry| entry.path.as_str() == STUDY && entry.sha256 == digest);
            if !listed {
                return Err(invalid_record());
            }
            check_digest(&directory, STUDY, limit, &digest)?;
        } else {
            let bytes = read_bytes(&directory, "study.json", limit)?;
            let study = validate_study(&bytes).map_err(|_| invalid_record())?;
            if resolved_study_sha256(&study).map_err(|_| invalid_record())? != digest {
                return Err(invalid_record());
            }
        }
        Ok(digest)
    };
    read(&root, true)
        .or_else(|why| {
            if why.kind() != io::ErrorKind::NotFound {
                return Err(why);
            }
            let active = directory_at(&root, ".active")?;
            match read(&active, false) {
                // The worker can publish the final archive during lookup.
                Err(why) if why.kind() == io::ErrorKind::NotFound => read(&root, true),
                result => result,
            }
        })
        .map(Some)
}

fn campaign_studies(app: &Application, value: &Value) -> io::Result<Vec<Sha256>> {
    let Some(id) = value.as_str().and_then(|value| RunId::new(value).ok()) else {
        return Ok(Vec::new());
    };
    let root = File::from(open(app.root(), DIRECTORY_FLAGS, Mode::empty())?);
    let campaigns = directory_at(&root, ".campaigns")?;
    let directory = directory_at(&campaigns, id.as_str())?;
    let inventory: CampaignInventory =
        read_record(&directory, "inputs.json", CAMPAIGN_INVENTORY_LIMIT)?;
    let bytes = read_bytes(&directory, "campaign.json", MAX_BUNDLE_BYTES as u64)?;
    let campaign = Campaign::decode(&bytes).map_err(|_| invalid_record())?;
    if format!("{:x}", Hasher::digest(&bytes)) != inventory.campaign_sha256.as_str()
        || inventory.runs.len() != campaign.runs.len()
    {
        return Err(invalid_record());
    }
    let mut study_paths = BTreeMap::new();
    for (record, entry) in inventory.runs.iter().zip(&campaign.runs) {
        if record.id != entry.id || record.study != entry.study {
            return Err(invalid_record());
        }
        // Preparation resolves a shared path once. Its saved digests agree for
        // every entry, so polling needs only the validated input inventory.
        let digests = (&record.original_sha256, &record.resolved_study_sha256);
        if study_paths
            .insert(&record.study, digests)
            .is_some_and(|previous| previous != digests)
        {
            return Err(invalid_record());
        }
    }
    Ok(inventory
        .runs
        .into_iter()
        .map(|record| record.resolved_study_sha256)
        .collect())
}

fn read_record<T: serde::de::DeserializeOwned>(
    parent: &File,
    name: &str,
    limit: u64,
) -> io::Result<T> {
    decode_json(&read_bytes(parent, name, limit)?).map_err(|_| invalid_record())
}

pub(crate) fn read_bytes(parent: &File, name: &str, limit: u64) -> io::Result<Vec<u8>> {
    let mut file = bounded_file(parent, name, limit)?;
    let mut bytes = Vec::new();
    if file.read_to_end(&mut bytes)? > limit as usize {
        return Err(invalid_record());
    }
    Ok(bytes)
}

fn check_digest(parent: &File, name: &str, limit: u64, expected: &Sha256) -> io::Result<()> {
    let mut file = bounded_file(parent, name, limit)?;
    let mut hasher = Hasher::new();
    if io::copy(&mut file, &mut hasher)? > limit
        || format!("{:x}", hasher.finalize()) != expected.as_str()
    {
        return Err(invalid_record());
    }
    Ok(())
}

fn bounded_file(parent: &File, name: &str, limit: u64) -> io::Result<io::Take<File>> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
    let file = File::from(openat(parent, name, flags, Mode::empty())?);
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.len() > limit || fstat(&file)?.st_nlink != 1 {
        return Err(invalid_record());
    }
    Ok(file.take(limit + 1))
}

fn invalid_record() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

fn expected_record_error(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::InvalidData | io::ErrorKind::NotADirectory
    ) || error.raw_os_error() == Some(rustix::io::Errno::LOOP.raw_os_error())
}

#[cfg(test)]
#[test]
fn distinguishes_unavailable_storage_from_unattributable_records() {
    let mut scope = ActivityScope::default();
    for kind in [io::ErrorKind::NotFound, io::ErrorKind::InvalidData] {
        scope.add_lookup(Err::<Option<Sha256>, _>(kind.into()));
    }
    assert!(scope.storage_error.is_none());
    scope.add_lookup(Err::<Option<Sha256>, _>(
        io::ErrorKind::PermissionDenied.into(),
    ));
    let digest = Sha256::new(&"a".repeat(64)).unwrap();
    scope.add_lookup(Ok([digest.clone()]));
    assert!(scope.studies.contains(&digest));
    assert_eq!(
        scope.storage_error.unwrap().kind(),
        io::ErrorKind::PermissionDenied
    );
}

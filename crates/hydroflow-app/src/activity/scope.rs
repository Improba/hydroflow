//! Attribute an MCP call using typed study identities and local records.
use std::{
    collections::BTreeSet,
    fs::File,
    io::{self, BufReader, Read},
};

use hydroflow_model::{
    contract::Version1,
    manifest::{RunId, Sha256},
};
use rustix::fs::{Mode, OFlags, fstat, open, openat};
use serde::Deserialize;
use serde_json::Value;

use super::{ActivityTool, DIRECTORY_FLAGS, directory_at};
use crate::{Application, campaign::CampaignBundle, resolved_study_sha256, validate_study};

// Only the selected root's manifests and small campaign inventories identify
// a study for calls that supply run or campaign IDs instead of study bytes.
const RUN_MANIFEST_LIMIT: u64 = 16 * 1024 * 1024;
const CAMPAIGN_INVENTORY_LIMIT: u64 = 32 * 1024;

pub fn activity_studies(
    app: &Application,
    tool: ActivityTool,
    arguments: &Value,
    output: Option<&Value>,
) -> BTreeSet<Sha256> {
    use ActivityTool::*;

    let mut studies = BTreeSet::new();
    match tool {
        Validate | Estimate | Launch => {
            studies
                .extend(digest_field(output, "resolved_study_sha256").or_else(|| study(arguments)));
        }
        Variant => {
            studies.extend(study(&arguments["study"]));
            studies.extend(digest_field(output, "study_sha256"));
        }
        Resume | Inspect | Monitor | Cancel | ExportSeries => {
            let identified = match tool {
                Resume => digest_field(output, "resolved_study_sha256"),
                Inspect => digest_field(
                    output.and_then(|out| out.get("manifest")),
                    "resolved_study_sha256",
                ),
                _ => None,
            };
            studies.extend(identified.or_else(|| run_study(app, &arguments["run_id"])));
        }
        Compare => {
            studies.extend(run_study(app, &arguments["left_run_id"]));
            studies.extend(run_study(app, &arguments["right_run_id"]));
        }
        CampaignLaunch => {
            if let Some(record) = output.and_then(|out| campaign_studies(app, &out["campaign_id"]))
            {
                studies.extend(record);
            } else if let Some(bundle) = campaign_bundle(arguments) {
                studies.extend(bundle);
            }
        }
        CampaignResult => {
            studies.extend(
                campaign_studies(app, &arguments["campaign_id"])
                    .into_iter()
                    .flatten(),
            );
        }
        Plan => (),
    }
    studies
}

fn digest_field(value: Option<&Value>, field: &str) -> Option<Sha256> {
    Sha256::new(value?.get(field)?.as_str()?).ok()
}

fn study(value: &Value) -> Option<Sha256> {
    let input = serde_json::to_vec(value).ok()?;
    resolved_study_sha256(&validate_study(&input).ok()?).ok()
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

#[derive(Deserialize)]
struct RunStudy {
    #[serde(rename = "schema_version")]
    _schema_version: Version1,
    run_id: RunId,
    resolved_study_sha256: Sha256,
}

fn run_study(app: &Application, value: &Value) -> Option<Sha256> {
    let id = RunId::new(value.as_str()?).ok()?;
    let root = File::from(open(app.root(), DIRECTORY_FLAGS, Mode::empty()).ok()?);
    let read = |parent: &File| -> io::Result<RunStudy> {
        read_record(
            &directory_at(parent, id.as_str())?,
            "manifest.json",
            RUN_MANIFEST_LIMIT,
        )
    };
    let record = read(&root)
        .or_else(|why| {
            if why.kind() != io::ErrorKind::NotFound {
                return Err(why);
            }
            let active = directory_at(&root, ".active")?;
            // The worker can publish the final archive during lookup.
            read(&active).or_else(|_| read(&root))
        })
        .ok()?;
    (record.run_id == id).then_some(record.resolved_study_sha256)
}

#[derive(Deserialize)]
struct CampaignStudies {
    #[serde(rename = "schema_version")]
    _schema_version: Version1,
    runs: Vec<CampaignStudy>,
}

#[derive(Deserialize)]
struct CampaignStudy {
    resolved_study_sha256: Sha256,
}

fn campaign_studies(app: &Application, value: &Value) -> Option<Vec<Sha256>> {
    let id = RunId::new(value.as_str()?).ok()?;
    let root = File::from(open(app.root(), DIRECTORY_FLAGS, Mode::empty()).ok()?);
    let campaigns = directory_at(&root, ".campaigns").ok()?;
    let directory = directory_at(&campaigns, id.as_str()).ok()?;
    let record: CampaignStudies =
        read_record(&directory, "inputs.json", CAMPAIGN_INVENTORY_LIMIT).ok()?;
    Some(
        record
            .runs
            .into_iter()
            .map(|run| run.resolved_study_sha256)
            .collect(),
    )
}

fn read_record<T: serde::de::DeserializeOwned>(
    parent: &File,
    name: &str,
    limit: u64,
) -> io::Result<T> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
    let file = File::from(openat(parent, name, flags, Mode::empty())?);
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.len() > limit || fstat(&file)?.st_nlink != 1 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(serde_json::from_reader(BufReader::new(file.take(limit)))?)
}

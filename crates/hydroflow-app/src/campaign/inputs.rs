use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, Read},
    path::Path,
    sync::Arc,
};

use hydroflow_model::{
    contract::{Count, Version1},
    manifest::{RelativePath, RunId, Sha256},
    study::Study,
};
use hydroflow_store::resolved_study_bytes;
use rustix::fs::{Mode, OFlags, open, openat};
use schemars::JsonSchema;
use serde::Deserialize;
use sha2::{Digest, Sha256 as Hasher};

use crate::{Error, Result, decode_json, validate_study};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Campaign {
    pub schema_version: Version1,
    pub max_parallel: Count,
    #[schemars(length(min = 1))]
    pub runs: Vec<CampaignEntry>,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignEntry {
    #[schemars(with = "PortableId")]
    pub id: RunId,
    pub study: RelativePath,
}

// A run-ID-shaped identifier that is also usable as a portable directory name.
struct PortableId;

impl JsonSchema for PortableId {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "CampaignEntryId".into()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "allOf": [
                generator.subschema_for::<RunId>(),
                generator.subschema_for::<RelativePath>()
            ]
        })
    }
}

/// A complete preflight of the bytes that will be staged and executed.
#[derive(Debug)]
pub struct PreparedCampaign {
    pub(super) original: Vec<u8>,
    pub(super) max_parallel: Count,
    pub(super) runs: Vec<PreparedRun>,
}

#[derive(Debug)]
pub struct PreparedRun {
    pub(super) entry: CampaignEntry,
    source: Arc<StudySource>,
}

#[derive(Debug)]
struct StudySource {
    study: Study,
    original: Vec<u8>,
    resolved: Vec<u8>,
    original_sha256: Sha256,
    resolved_sha256: Sha256,
}

impl Campaign {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if !bytes.trim_ascii_start().starts_with(b"{") {
            return Err(Error::invalid("expected a campaign JSON object"));
        }
        let campaign: Self = decode_json(bytes)?;
        if campaign.runs.is_empty() {
            return Err(Error::invalid("provide at least one campaign run"));
        }
        let mut ids = BTreeSet::new();
        for entry in &campaign.runs {
            RelativePath::new(entry.id.as_str())
                .map_err(|why| Error::invalid(format!("entry {}: {why}", entry.id.as_str())))?;
            if !ids.insert(&entry.id) {
                return Err(Error::invalid(format!(
                    "duplicate campaign entry ID {}",
                    entry.id.as_str()
                )));
            }
        }
        Ok(campaign)
    }
}

impl PreparedCampaign {
    /// Resolve study paths against the campaign file's parent directory.
    /// Each relative component is opened without following symbolic links.
    pub fn load(path: &Path) -> Result<Self> {
        let bundle = || -> io::Result<(File, Vec<u8>)> {
            let name = path
                .file_name()
                .ok_or_else(|| io::Error::other("expected a campaign filename"))?;
            let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
            let root = File::from(open(
                parent.unwrap_or_else(|| Path::new(".")),
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
                Mode::empty(),
            )?);
            let original = read_regular(&root, Path::new(name))?;
            Ok((root, original))
        };
        let (root, original) =
            bundle().map_err(|why| Error::invalid(format!("read {}: {why}", path.display())))?;
        Self::prepare(original, |_| Ok(()), |path| read_study(&root, path))
            .map_err(|why| Error::invalid(format!("{}: {why}", path.display())))
    }

    pub(super) fn prepare(
        original: Vec<u8>,
        check_campaign: impl FnOnce(&Campaign) -> Result<()>,
        mut read: impl FnMut(&RelativePath) -> io::Result<Vec<u8>>,
    ) -> Result<Self> {
        let campaign = Campaign::decode(&original)?;
        check_campaign(&campaign)?;
        let mut studies = BTreeMap::new();
        let runs = campaign
            .runs
            .into_iter()
            .map(|entry| {
                let source = match studies.entry(entry.study.clone()) {
                    std::collections::btree_map::Entry::Occupied(source) => {
                        Arc::clone(source.get())
                    }
                    std::collections::btree_map::Entry::Vacant(slot) => {
                        let context = |why: &dyn std::fmt::Display| {
                            Error::invalid(format!(
                                "entry {} study {}: {why}",
                                entry.id.as_str(),
                                entry.study.as_str(),
                            ))
                        };
                        let original = read(&entry.study).map_err(|why| context(&why))?;
                        let study = validate_study(&original).map_err(|why| context(&why))?;
                        let resolved = resolved_study_bytes(&study).map_err(|why| context(&why))?;
                        Arc::clone(slot.insert(Arc::new(StudySource {
                            original_sha256: digest(&original),
                            resolved_sha256: digest(&resolved),
                            study,
                            original,
                            resolved,
                        })))
                    }
                };
                Ok(PreparedRun { entry, source })
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            original,
            max_parallel: campaign.max_parallel,
            runs,
        })
    }

    pub fn max_parallel(&self) -> Count {
        self.max_parallel
    }

    pub fn original_bytes(&self) -> &[u8] {
        &self.original
    }

    pub fn runs(&self) -> &[PreparedRun] {
        &self.runs
    }
}

impl PreparedRun {
    pub fn entry(&self) -> &CampaignEntry {
        &self.entry
    }

    pub fn study(&self) -> &Study {
        &self.source.study
    }

    pub fn original_bytes(&self) -> &[u8] {
        &self.source.original
    }

    pub fn resolved_bytes(&self) -> &[u8] {
        &self.source.resolved
    }

    pub fn original_sha256(&self) -> &Sha256 {
        &self.source.original_sha256
    }

    pub fn resolved_sha256(&self) -> &Sha256 {
        &self.source.resolved_sha256
    }
}

pub(super) fn digest(bytes: &[u8]) -> Sha256 {
    let digest = format!("{:x}", Hasher::digest(bytes));
    Sha256::new(&digest).expect("SHA-256 encodes as 64 lowercase hex characters")
}

fn read_study(root: &File, path: &RelativePath) -> io::Result<Vec<u8>> {
    let mut parts = path.as_str().rsplitn(2, '/');
    let name = parts.next().expect("a relative path has a basename");
    let Some(parent) = parts.next() else {
        return read_regular(root, Path::new(name));
    };
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let directory = parent
        .split('/')
        .try_fold(None, |dir: Option<File>, segment| {
            openat(dir.as_ref().unwrap_or(root), segment, flags, Mode::empty())
                .map(|fd| Some(File::from(fd)))
        })?;
    read_regular(directory.as_ref().unwrap_or(root), Path::new(name))
}

pub(super) fn open_regular(root: &File, name: &Path) -> io::Result<File> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
    let file = File::from(openat(root, name, flags, Mode::empty())?);
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("expected a regular file"));
    }
    Ok(file)
}

fn read_regular(root: &File, name: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    open_regular(root, name)?.read_to_end(&mut bytes)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    const DUMMY: &[u8] = include_bytes!("../../../hydroflow-model/examples/dummy.json");

    #[test]
    fn rejects_invalid_campaign_documents_before_study_reads() {
        for document in [
            r#"{"schema_version":1,"max_parallel":1,"runs":[]}"#,
            r#"{"schema_version":2,"max_parallel":1,"runs":[{"id":"a","study":"a.json"}]}"#,
            r#"{"schema_version":1,"max_parallel":1.0,"runs":[{"id":"a","study":"a.json"}]}"#,
            r#"{"schema_version":1,"max_parallel":0,"runs":[{"id":"a","study":"a.json"}]}"#,
            r#"{"schema_version":1,"max_parallel":1,"runs":[{"id":"nul","study":"a.json"}]}"#,
            r#"{"schema_version":1,"max_parallel":1,"runs":[{"id":"a","id":"b","study":"a.json"}]}"#,
            r#"{"schema_version":1,"max_parallel":1,"runs":[{"id":"a","study":"../a.json"}]}"#,
            r#"{"schema_version":1,"max_parallel":1,"runs":[{"id":"a","study":"a.json"},{"id":"a","study":"b.json"}]}"#,
        ] {
            assert!(
                PreparedCampaign::prepare(
                    document.as_bytes().to_vec(),
                    |_| Ok(()),
                    |_| { panic!("read before preflight: {document}") }
                )
                .is_err(),
                "{document}"
            );
        }
    }

    #[test]
    fn shared_study_path_uses_one_snapshot() {
        let document = br#"{"schema_version":1,"max_parallel":1,"runs":[{"id":"a","study":"a.json"},{"id":"b","study":"a.json"}]}"#;
        let mut reads = 0;
        let campaign = PreparedCampaign::prepare(
            document.to_vec(),
            |_| Ok(()),
            |_| {
                reads += 1;
                Ok(DUMMY.to_vec())
            },
        )
        .unwrap();
        assert_eq!(reads, 1);
        assert_eq!(campaign.runs()[0].original_sha256(), &digest(DUMMY));
        assert_eq!(
            campaign.runs()[1].resolved_sha256(),
            &hydroflow_store::resolved_study_sha256(campaign.runs()[1].study()).unwrap()
        );
    }

    #[test]
    fn schema_matches_contract() {
        let schema = schemars::schema_for!(Campaign);
        let schema = serde_json::to_string_pretty(&schema).unwrap() + "\n";
        assert_eq!(
            schema,
            include_str!("../../../../docs/contracts/campaign.schema.json")
        );
    }
}

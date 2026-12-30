use std::{
    collections::{BTreeMap, BTreeSet},
    io,
};

use schemars::JsonSchema;
use serde::Deserialize;

use super::PreparedCampaign;
use crate::{Error, Result, decode_json};

pub(crate) const MAX_BUNDLE_BYTES: usize = 2 * 1024 * 1024;
const MAX_RUNS: usize = 32;
const MAX_PARALLEL: u32 = 4;

/// Inline campaign bundle, limited to 2 MiB of JSON arguments.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignBundle {
    /// Exact UTF-8 campaign JSON text, with at most 32 entries and max_parallel at most 4.
    campaign: String,
    /// Exact UTF-8 study JSON texts keyed by the distinct bundle paths in the campaign.
    studies: BTreeMap<String, String>,
}

impl CampaignBundle {
    pub(crate) fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_BUNDLE_BYTES {
            return Err(Error::invalid("Campaign arguments exceed 2 MiB."));
        }
        decode_json(bytes)
    }

    pub(crate) fn prepare(self) -> Result<PreparedCampaign> {
        let Self { campaign, studies } = self;
        PreparedCampaign::prepare(
            campaign.into_bytes(),
            |campaign| {
                if campaign.runs.len() > MAX_RUNS {
                    return Err(Error::invalid(format!(
                        "A hosted campaign allows at most {MAX_RUNS} runs."
                    )));
                }
                if campaign.max_parallel.get() > MAX_PARALLEL {
                    return Err(Error::invalid(format!(
                        "Hosted campaign max_parallel must be at most {MAX_PARALLEL}."
                    )));
                }
                let expected: BTreeSet<_> = campaign
                    .runs
                    .iter()
                    .map(|entry| entry.study.as_str())
                    .collect();
                let supplied = studies.keys().map(String::as_str).collect();
                if let Some(missing) = expected.difference(&supplied).next() {
                    return Err(Error::invalid(format!("Missing study {missing:?}.")));
                }
                if let Some(extra) = supplied.difference(&expected).next() {
                    return Err(Error::invalid(format!("Unreferenced study {extra:?}.")));
                }
                Ok(())
            },
            |path| {
                studies
                    .get(path.as_str())
                    .map(|text| text.as_bytes().to_vec())
                    .ok_or_else(|| io::Error::other("missing study in bundle"))
            },
        )
    }
}

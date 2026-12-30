//! Validated campaign inputs and local execution shared by host adapters.
mod inputs;
mod local;
mod snapshot;

pub use inputs::{Campaign, CampaignEntry, PreparedCampaign, PreparedRun};
pub use local::{CampaignReport, CampaignRow};

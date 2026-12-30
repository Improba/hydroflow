//! Validated campaign inputs and local execution shared by host adapters.
mod bundle;
mod hosted;
mod inputs;
mod local;
mod snapshot;

pub use bundle::CampaignBundle;
pub use hosted::CampaignShutdown;
pub(crate) use hosted::HostedCampaigns;
pub use inputs::{Campaign, CampaignEntry, PreparedCampaign, PreparedRun};
pub use local::{CampaignReport, CampaignRow};
pub(crate) use snapshot::Inventory as CampaignInventory;

//! Optional, explicit D1 acceleration. No native driver is used by the CPU graph.
//! Build this separate workspace with the cuda feature to enable device execution.

#[cfg(feature = "cuda")]
mod device;
#[cfg(feature = "cuda")]
mod session;

#[cfg(feature = "cuda")]
pub use session::{Report, Session, integrate};

//! Shared domain types for studies, execution and presentation.
//!
//! The model uses SI units and projected Cartesian study coordinates. Wall-clock
//! timestamps use UTC. See [units] and [coordinates] for the numeric conventions.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

pub mod coordinates;
pub mod units;

mod error;

pub use error::ModelError;

/// Display name of the product.
pub const PRODUCT_NAME: &str = "HydroFlow";

pub mod contract;
pub mod hydraulic;
pub mod manifest;
pub mod study;
pub mod terrain_import;

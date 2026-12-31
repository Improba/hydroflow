//! Immutable, verified local run directories.

mod archive;
mod fields;
mod inventory;
mod payloads;
mod records;
mod staging;
mod study_file;

use std::{fmt, io};

use hydroflow_model::contract::ContractError;

pub use archive::{ArchiveWriter, RunArchive};
pub use fields::{FieldFrame, FieldReader, planned_field_metadata_bytes};
pub use records::SeriesSample;
pub use study_file::{resolved_study_bytes, resolved_study_sha256};

const MANIFEST: &str = "manifest.json";
const STUDY: &str = "study.resolved.json";
const EVENTS: &str = "events.jsonl";
const SERIES: &str = "series.csv";
const FIELDS: &str = "fields";
const INPUTS: &str = "inputs";

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Json(serde_json::Error),
    Contract(ContractError),
    Invalid(String),
}

impl Error {
    pub(crate) fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid(message.into())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(formatter),
            Self::Json(error) => error.fmt(formatter),
            Self::Contract(error) => error.fmt(formatter),
            Self::Invalid(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::Contract(error) => Some(error),
            Self::Invalid(_) => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl From<ContractError> for Error {
    fn from(error: ContractError) -> Self {
        Self::Contract(error)
    }
}

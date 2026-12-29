use std::fmt;

/// Invalid physical quantities or incompatible spatial references.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModelError {
    NonFinite { quantity: &'static str },
    NegativeElapsedTime,
    ZeroEpsgCode,
    UnknownVerticalDatum,
    MismatchedVerticalDatums,
}

impl fmt::Display for ModelError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFinite { quantity } => write!(formatter, "{quantity} must be finite"),
            Self::NegativeElapsedTime => formatter.write_str("elapsed time must be non-negative"),
            Self::ZeroEpsgCode => formatter.write_str("an EPSG code must be positive"),
            Self::UnknownVerticalDatum => {
                formatter.write_str("elevation comparison requires a known vertical datum")
            }
            Self::MismatchedVerticalDatums => {
                formatter.write_str("elevation comparison requires the same vertical datum")
            }
        }
    }
}

impl std::error::Error for ModelError {}

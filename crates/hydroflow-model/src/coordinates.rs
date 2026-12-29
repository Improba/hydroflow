//! Each study uses a single projected horizontal CRS in metres. Coordinates are
//! ordered easting then northing, with positive axes pointing east and north.
//! Elevations are in metres, positive upwards, with a separate vertical datum.
//! A horizontal CRS code cannot determine the vertical datum.

use std::num::NonZeroU32;

use crate::{ModelError, units::Metres};

/// A positive EPSG reference code. The caller verifies the code and its reference
/// kind against the source metadata before assigning it to the study.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EpsgCode(NonZeroU32);

impl EpsgCode {
    pub fn new(code: u32) -> Result<Self, ModelError> {
        NonZeroU32::new(code)
            .map(Self)
            .ok_or(ModelError::ZeroEpsgCode)
    }

    pub const fn get(self) -> u32 {
        self.0.get()
    }
}

/// A metric projected horizontal coordinate reference system for a study.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProjectedCrs {
    pub epsg: EpsgCode,
}

/// A position expressed in the study's projected horizontal CRS.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectedPoint {
    pub easting: Metres,
    pub northing: Metres,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VerticalDatum {
    Unknown,
    Epsg(EpsgCode),
}

impl VerticalDatum {
    /// Check that elevations can be compared without a vertical transformation.
    pub fn require_compatible(self, other: Self) -> Result<(), ModelError> {
        match (self, other) {
            (Self::Unknown, _) | (_, Self::Unknown) => Err(ModelError::UnknownVerticalDatum),
            (Self::Epsg(left), Self::Epsg(right)) if left == right => Ok(()),
            (Self::Epsg(_), Self::Epsg(_)) => Err(ModelError::MismatchedVerticalDatums),
        }
    }
}

/// How a raster relates its declared origin to its first value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PixelRegistration {
    /// The origin locates the outer corner of the first cell.
    CellCorner,
    /// The origin locates the centre of the first cell.
    CellCentre,
}

/// Rows index northing in the given direction. Columns index increasing easting.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RowOrder {
    NorthToSouth,
    SouthToNorth,
}

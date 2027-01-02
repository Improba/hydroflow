use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Domain, Grid, OriginCorner};
use crate::{
    contract::{ContractError, Finite, Label},
    coordinates::{EpsgCode, PixelRegistration, RowOrder, VerticalDatum},
};

/// Coordinates in the study's metric projected horizontal CRS.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StudyPoint {
    pub easting_m: Finite,
    pub northing_m: Finite,
}

/// A named location on or inside the computational rectangle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Probe {
    pub id: Label,
    pub point: StudyPoint,
}

/// A named, directed straight segment on or inside the computational rectangle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub id: Label,
    pub start: StudyPoint,
    pub end: StudyPoint,
}

/// One registered grid axis following storage order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridAxis {
    start_m: f64,
    increment_m: f64,
    count: u32,
}

impl GridAxis {
    fn new(grid: &Grid, origin: f64, increment_m: f64, count: u32) -> Self {
        let start_m = match grid.pixel_registration {
            PixelRegistration::CellCorner => origin,
            PixelRegistration::CellCentre => origin - increment_m / 2.0,
        };
        Self {
            start_m,
            increment_m,
            count,
        }
    }

    /// Coordinate of an edge, from index zero to `cell_count()` inclusive.
    pub fn edge(self, index: u32) -> f64 {
        self.start_m + self.increment_m * f64::from(index)
    }

    /// Signed spacing in metres, negative for north-to-south rows.
    pub fn increment_m(self) -> f64 {
        self.increment_m
    }

    pub fn cell_count(self) -> u32 {
        self.count
    }

    fn validate(self, axis: &str) -> Result<(), ContractError> {
        let end = self.edge(self.count);
        if !self.start_m.is_finite()
            || !end.is_finite()
            || self.start_m + self.increment_m == self.start_m
            || end - self.increment_m == end
        {
            return Err(ContractError::new(format!(
                "domain.grid {axis} extent must be finite and represent a cell increment at both ends"
            )));
        }
        Ok(())
    }

    fn contains(self, coordinate_m: f64) -> bool {
        let end = self.edge(self.count);
        (self.start_m.min(end)..=self.start_m.max(end)).contains(&coordinate_m)
    }

    /// Locate a coordinate in the closed extent and return its cell index.
    /// Interior edges belong to the cell with the higher storage index.
    pub fn cell_at(self, coordinate_m: f64) -> Option<u32> {
        if !self.contains(coordinate_m) {
            return None;
        }
        Some(self.last_edge(self.count, |index| self.edge(index), coordinate_m))
    }

    /// Which of the `count` equal parts of a cell holds a coordinate of that cell. Parts follow
    /// storage order, and an edge between two parts goes to one of them as between two cells.
    pub(super) fn part_at(self, cell: u32, count: u32, coordinate_m: f64) -> u32 {
        let edge = |part: u32| {
            let at = f64::from(cell) + f64::from(part) / f64::from(count);
            self.start_m + self.increment_m * at
        };
        self.last_edge(count, edge, coordinate_m)
    }

    /// Highest index below `count` whose edge the coordinate has reached. Zero when it has none.
    fn last_edge(self, count: u32, edge: impl Fn(u32) -> f64, coordinate_m: f64) -> u32 {
        let (mut lower, mut upper) = (0, count);
        while upper - lower > 1 {
            let middle = lower + (upper - lower) / 2;
            let reached = if self.increment_m > 0.0 {
                coordinate_m >= edge(middle)
            } else {
                coordinate_m <= edge(middle)
            };
            if reached {
                lower = middle;
            } else {
                upper = middle;
            }
        }
        lower
    }
}

impl Grid {
    /// Registered axes in (easting, northing) order.
    pub fn storage_axes(&self) -> Result<(GridAxis, GridAxis), ContractError> {
        let (expected_corner, northing_direction) = match self.row_order {
            RowOrder::NorthToSouth => (OriginCorner::NorthWest, -1.0),
            RowOrder::SouthToNorth => (OriginCorner::SouthWest, 1.0),
        };
        if self.origin_corner != expected_corner {
            return Err(ContractError::new(format!(
                "domain.grid.origin_corner must be {} for this row_order",
                expected_corner.as_str()
            )));
        }
        let easting = GridAxis::new(
            self,
            self.origin_easting_m.get(),
            self.cell_width_m.get(),
            self.columns.get(),
        );
        let northing = GridAxis::new(
            self,
            self.origin_northing_m.get(),
            northing_direction * self.cell_height_m.get(),
            self.rows.get(),
        );
        easting.validate("easting")?;
        northing.validate("northing")?;
        Ok((easting, northing))
    }

    pub(crate) fn validate_geometry(&self) -> Result<(), ContractError> {
        self.storage_axes().map(|_| ())
    }

    /// Locate a point as (row, column) in study storage order.
    /// The rectangle includes its exterior edges and corners.
    pub fn cell_at(&self, point: StudyPoint) -> Option<(u32, u32)> {
        let (easting, northing) = self.storage_axes().ok()?;
        Some((
            northing.cell_at(point.northing_m.get())?,
            easting.cell_at(point.easting_m.get())?,
        ))
    }
}

impl Domain {
    /// Whether finer elevations in this vertical reference can stand beside those of the study.
    pub fn accepts_elevations(&self, vertical_epsg: u32) -> Result<(), ContractError> {
        EpsgCode::new(vertical_epsg)
            .and_then(|code| {
                let given = VerticalDatum::Epsg(code);
                self.vertical_datum.require_compatible(given)
            })
            .map_err(|error| {
                ContractError::new(format!(
                    "domain.refinement ground in EPSG:{vertical_epsg} does not fit \
                     domain.vertical_datum: {error}"
                ))
            })
    }

    pub(crate) fn validate_geometry(&self) -> Result<(), ContractError> {
        let (easting, northing) = self.grid.storage_axes()?;
        if let Some(mask) = &self.exclusion_mask {
            mask.registered_axes(self)?;
        }
        let contains = |point: StudyPoint| {
            easting.contains(point.easting_m.get()) && northing.contains(point.northing_m.get())
        };
        let mut ids = BTreeSet::new();
        for (index, probe) in self.probes.iter().enumerate() {
            if !ids.insert(&probe.id) {
                return Err(duplicate("probes", index, &probe.id));
            }
            if !contains(probe.point) {
                return Err(ContractError::new(format!(
                    "domain.probes[{index}].point must be inside or on the domain.grid extent"
                )));
            }
        }
        for (index, section) in self.sections.iter().enumerate() {
            if !ids.insert(&section.id) {
                return Err(duplicate("sections", index, &section.id));
            }
            for (endpoint, point) in [("start", section.start), ("end", section.end)] {
                if !contains(point) {
                    return Err(ContractError::new(format!(
                        "domain.sections[{index}].{endpoint} must be inside or on the domain.grid extent"
                    )));
                }
            }
            let dx = section.end.easting_m.get() - section.start.easting_m.get();
            let dy = section.end.northing_m.get() - section.start.northing_m.get();
            let length = libm::hypot(dx, dy);
            if length == 0.0 || !length.is_finite() {
                return Err(ContractError::new(format!(
                    "domain.sections[{index}] must have a finite positive length in metres"
                )));
            }
        }
        Ok(())
    }
}

fn duplicate(kind: &str, index: usize, id: &Label) -> ContractError {
    ContractError::new(format!(
        "domain.{kind}[{index}].id duplicates geometry ID {:?}",
        id.as_str()
    ))
}

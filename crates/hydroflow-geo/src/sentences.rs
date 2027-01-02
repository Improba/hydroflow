//! Refusals that a person can act on. An interface recognises them by these templates, where `{}`
//! stands for a value.
use std::fmt::Display;

pub const NOT_A_TERRAIN_FILE: &str =
    "terrain input must be a GeoTIFF or a ZIP containing one GeoTIFF";
pub const NOT_ONE_MEMBER: &str =
    "terrain ZIP must contain exactly one member and start at byte zero";
pub const NOT_ONE_IMAGE: &str =
    "GeoTIFF must contain one elevation image without masks or overviews";
pub const NOT_ONE_BAND: &str = "GeoTIFF requires one black-is-zero numeric elevation band";
pub const NOT_PROJECTED: &str = "GeoKey 1024 must identify a projected horizontal CRS";
pub const NO_PROJECTION: &str = "GeoKey 3072 must identify the projected CRS";
pub const OTHER_PROJECTION: &str = "GeoKey 3072 has unsupported projected CRS EPSG:{}";
pub const OTHER_VERTICAL: &str = "GeoKey 4096 has unsupported vertical CRS code {}";
pub const OTHER_VERTICAL_UNITS: &str = "GeoKey 4099 does not identify metre elevation units";
pub const NO_VERTICAL: &str = "terrain is missing a vertical CRS or metre elevation units; \
     supply a source-backed vertical reference";
/// Saving the file again is free in QGIS and GDAL, and needs no other source.
pub const COMPRESSION: &str = "unsupported GeoTIFF compression: {} (code {}). \
     Save the file again without compression, or with LZW";
pub const OUTSIDE: &str =
    "extent falls outside the imported terrain: {} to {} is not within {} to {}";
pub const NO_AREA: &str = "expected a finite nonempty Lambert-93 extent";
pub const NO_WHOLE_CELL: &str = "extent contains no complete output cell at this block size";

/// Write a sentence from its template.
pub fn fill(template: &str, values: &[&dyn Display]) -> String {
    let mut parts = template.split("{}");
    let mut text = parts.next().unwrap_or_default().to_owned();
    for (value, part) in values.iter().zip(parts) {
        text += &format!("{value}{part}");
    }
    text
}

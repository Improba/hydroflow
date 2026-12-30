//! Local, bounded import of elevation rasters and their provenance.

mod archive;
mod directory;
mod geokeys;
mod raster;

use std::{borrow::Cow, error::Error, fmt};

pub use hydroflow_model::terrain_import::*;
use hydroflow_model::{
    contract::{ContractError, Finite},
    coordinates::{EpsgCode, ProjectedCrs, VerticalDatum},
    manifest::Sha256,
    study::{Domain, Terrain},
};
use serde::Serialize;
use sha2::{Digest, Sha256 as Hasher};

/// Maximum bytes accepted for the source and for a decompressed archive member.
pub const MAX_INPUT_BYTES: usize = 64 * 1024 * 1024;
/// Maximum decoded cells in a terrain raster.
pub const MAX_RASTER_CELLS: usize = 8_000_000;

#[derive(Debug)]
pub struct TerrainError(String);

impl TerrainError {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for TerrainError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for TerrainError {}

impl From<ContractError> for TerrainError {
    fn from(error: ContractError) -> Self {
        Self::new(error.to_string())
    }
}

impl From<tiff::TiffError> for TerrainError {
    fn from(error: tiff::TiffError) -> Self {
        Self::new(format!("GeoTIFF: {error}"))
    }
}

#[derive(Debug, PartialEq, Serialize)]
pub struct ImportedTerrain {
    pub report: TerrainReport,
    /// Row-major elevations in metres. A no-data cell is represented by `None`.
    pub elevations_m: Vec<Option<f64>>,
}

impl ImportedTerrain {
    /// Convert a complete import to a study domain without reprojecting or filling cells.
    pub fn into_domain(self, study_crs: ProjectedCrs) -> Result<Domain, TerrainError> {
        if self.report.horizontal_epsg.get() != study_crs.epsg.get() {
            return Err(TerrainError::new(format!(
                "terrain uses EPSG:{}, but the study uses EPSG:{}",
                self.report.horizontal_epsg.get(),
                study_crs.epsg.get()
            )));
        }
        let grid = self.report.grid.study_grid()?;
        if self.elevations_m.len() as u64 != grid.cell_count() {
            return Err(TerrainError::new(
                "terrain elevation count differs from its grid",
            ));
        }
        let elevation_m =
            self.elevations_m
                .into_iter()
                .map(|sample| {
                    Finite::new(sample.ok_or_else(|| TerrainError::new(
                "terrain has missing cells; a study domain requires complete elevations",
            ))?).map_err(TerrainError::from)
                })
                .collect::<Result<_, _>>()?;
        let vertical_epsg = EpsgCode::new(self.report.vertical_epsg.get())
            .map_err(|error| TerrainError::new(error.to_string()))?;
        Ok(Domain {
            projected_crs: study_crs,
            vertical_datum: VerticalDatum::Epsg(vertical_epsg),
            grid,
            terrain: Terrain::Grid { elevation_m },
        })
    }
}

/// Import one GeoTIFF, directly or from a ZIP containing one regular file.
pub fn import_terrain(
    input: &[u8],
    options: &TerrainImportOptions,
) -> Result<ImportedTerrain, TerrainError> {
    if input.len() > MAX_INPUT_BYTES {
        return Err(TerrainError::new(format!(
            "terrain input exceeds {MAX_INPUT_BYTES} bytes"
        )));
    }
    let input_sha256 = digest(input)?;
    if let Some(expected) = &options.expected_sha256
        && *expected != input_sha256
    {
        return Err(TerrainError::new(format!(
            "terrain input SHA-256 mismatch: expected {}, received {}",
            expected.as_str(),
            input_sha256.as_str()
        )));
    }
    let (raster_bytes, raster_sha256, archive_member) =
        if input.starts_with(b"PK\x03\x04") || input.starts_with(b"PK\x05\x06") {
            let (bytes, member) = archive::read_zip(input)?;
            let sha256 = digest(&bytes)?;
            (Cow::Owned(bytes), sha256, Some(member))
        } else {
            (Cow::Borrowed(input), input_sha256.clone(), None)
        };
    if !matches!(
        raster_bytes.get(..4),
        Some(b"II\x2a\0" | b"MM\0\x2a" | b"II\x2b\0" | b"MM\0\x2b")
    ) {
        return Err(TerrainError::new(
            "terrain input must be a GeoTIFF or a ZIP containing one GeoTIFF",
        ));
    }

    let raster::DecodedRaster {
        grid,
        references,
        quality,
        elevations_m,
    } = raster::decode(&raster_bytes, options)?;
    let mut transformations = Vec::new();
    if archive_member.is_some() {
        transformations.push(TerrainTransformation::ExtractZipMember);
    }
    if quality.missing_cells.get() != 0 {
        transformations.push(TerrainTransformation::MapNoDataToMissing);
    }
    Ok(ImportedTerrain {
        report: TerrainReport {
            grid,
            horizontal_epsg: references.horizontal_epsg,
            vertical_epsg: references.vertical_epsg,
            provenance: TerrainProvenance {
                source: options.source.clone(),
                licence: options.licence.clone(),
                source_date: options.source_date.clone(),
                input_sha256,
                raster_sha256,
                archive_member,
                vertical_reference: options.vertical_reference.clone(),
                horizontal_reference: references.horizontal_reference,
                transformations,
            },
            quality,
        },
        elevations_m,
    })
}

fn digest(bytes: &[u8]) -> Result<Sha256, TerrainError> {
    Ok(Sha256::new(&format!("{:x}", Hasher::digest(bytes)))?)
}

//! Selection and local processing of the pinned IGN LiDAR HD WMS extracts.

mod catalogue;
#[cfg(test)]
mod tests;

use std::io;

use hydroflow_model::{
    contract::{Count, Finite, Positive, SourceUrl},
    coordinates::{EpsgCode, PixelRegistration, ProjectedCrs, RowOrder},
    manifest::RelativePath,
    study::{AxisOrder, BedDeclaration, Domain, OriginCorner, TerrainMetadata},
};
use serde::{Deserialize, Serialize};

pub use catalogue::RegisteredTile;

use self::catalogue::{NATIVE_STEP_M, TILE_CELLS};
use crate::{
    ImportedTerrain, MAX_RASTER_CELLS, NoDataMarker, TerrainError, TerrainGrid, TerrainProvenance,
    TerrainQuality, TerrainTransformation, import_terrain, raster, selection::to_edge,
    study_domain,
};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Extent {
    pub min_easting_m: f64,
    pub min_northing_m: f64,
    pub max_easting_m: f64,
    pub max_northing_m: f64,
}

impl Extent {
    pub(crate) fn is_area(self) -> bool {
        [
            self.min_easting_m,
            self.min_northing_m,
            self.max_easting_m,
            self.max_northing_m,
        ]
        .into_iter()
        .all(f64::is_finite)
            && self.min_easting_m < self.max_easting_m
            && self.min_northing_m < self.max_northing_m
    }

    fn width(self) -> f64 {
        self.max_easting_m - self.min_easting_m
    }

    fn height(self) -> f64 {
        self.max_northing_m - self.min_northing_m
    }

    fn intersect(self, other: Self) -> Option<Self> {
        let bounds = Self {
            min_easting_m: self.min_easting_m.max(other.min_easting_m),
            min_northing_m: self.min_northing_m.max(other.min_northing_m),
            max_easting_m: self.max_easting_m.min(other.max_easting_m),
            max_northing_m: self.max_northing_m.min(other.max_northing_m),
        };
        bounds.is_area().then_some(bounds)
    }

    /// The same rule as for an imported terrain, at the outer limits of the coverage.
    fn to_edges(self, tiles: &catalogue::Catalogue) -> Self {
        let fit = |limit, side: fn(Extent) -> [f64; 2]| {
            let sides = || tiles.values().flat_map(|tile| side(tile.extent));
            let low = sides().fold(f64::INFINITY, f64::min);
            let high = sides().fold(f64::NEG_INFINITY, f64::max);
            to_edge(limit, low, high, NATIVE_STEP_M)
        };
        let easting = |area: Extent| [area.min_easting_m, area.max_easting_m];
        let northing = |area: Extent| [area.min_northing_m, area.max_northing_m];
        Self {
            min_easting_m: fit(self.min_easting_m, easting),
            min_northing_m: fit(self.min_northing_m, northing),
            max_easting_m: fit(self.max_easting_m, easting),
            max_northing_m: fit(self.max_northing_m, northing),
        }
    }

    fn snap(self, lower: fn(f64) -> f64, upper: fn(f64) -> f64) -> Self {
        let align = |metres: f64, anchor: f64, round: fn(f64) -> f64| {
            anchor + NATIVE_STEP_M * round((metres - anchor) / NATIVE_STEP_M)
        };
        Self {
            min_easting_m: align(self.min_easting_m, -0.25, lower),
            min_northing_m: align(self.min_northing_m, 0.25, lower),
            max_easting_m: align(self.max_easting_m, -0.25, upper),
            max_northing_m: align(self.max_northing_m, 0.25, upper),
        }
    }
}

#[derive(Debug)]
pub struct AreaPlan {
    requested_extent: Extent,
    grid_extent: Extent,
    grid: TerrainGrid,
    tiles: Vec<RegisteredTile>,
    block: usize,
}

#[derive(Debug, Serialize)]
pub struct AcquiredTerrain {
    pub horizontal_epsg: Count,
    pub vertical_epsg: Count,
    pub requested_extent: Extent,
    pub grid_extent: Extent,
    pub provenance: Vec<AreaSource>,
    pub transformations: Vec<TerrainTransformation>,
    pub quality: TerrainQuality,
    #[serde(flatten)]
    pub samples: AreaSamples,
}

#[derive(Debug, Serialize)]
pub struct AreaSource {
    pub cache_path: RelativePath,
    pub size_bytes: usize,
    pub extent: Extent,
    #[serde(flatten)]
    pub provenance: TerrainProvenance,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum AreaSamples {
    Complete {
        domain: Domain,
    },
    Incomplete {
        grid: TerrainGrid,
        elevations_m: Vec<Option<f64>>,
    },
}

impl AreaPlan {
    /// Select registered coverage before opening any tile. Bounds and step are in metres.
    pub fn registered(requested_extent: Extent, cell_size_m: f64) -> Result<Self, TerrainError> {
        Self::new(requested_extent, cell_size_m, catalogue::registered()?)
    }

    fn new(
        requested_extent: Extent,
        cell_size_m: f64,
        catalogue: catalogue::Catalogue,
    ) -> Result<Self, TerrainError> {
        if !requested_extent.is_area() {
            return Err(TerrainError::new(
                "expected a finite nonempty Lambert-93 extent",
            ));
        }
        let block = cell_size_m / NATIVE_STEP_M;
        if !block.is_finite() || block < 1.0 || block.fract() != 0.0 {
            return Err(TerrainError::new(
                "cell size must be a positive multiple of 0.5 m",
            ));
        }

        // Test coverage on the native lattice. Tile edges also lie on this lattice,
        // so rounding out preserves the set of tiles intersecting the request.
        let extent = requested_extent.to_edges(&catalogue);
        let on_lattice = extent.snap(f64::floor, f64::ceil);
        let covered: f64 = catalogue
            .values()
            .filter_map(|tile| on_lattice.intersect(tile.extent))
            .map(|overlap| overlap.width() * overlap.height())
            .sum();
        if covered != on_lattice.width() * on_lattice.height() || covered == 0.0 {
            return Err(TerrainError::new(
                "extent falls outside registered IGN LiDAR HD coverage",
            ));
        }

        let inner = extent.snap(f64::ceil, f64::floor);
        let columns = (inner.width() / cell_size_m).floor();
        let rows = (inner.height() / cell_size_m).floor();
        if columns < 1.0 || rows < 1.0 {
            return Err(TerrainError::new(
                "extent contains no complete output cell at this size",
            ));
        }
        if columns * rows > MAX_RASTER_CELLS as f64 {
            return Err(TerrainError::new(format!(
                "terrain grid exceeds {MAX_RASTER_CELLS} cells; increase cell size or reduce extent"
            )));
        }
        let grid_extent = Extent {
            min_easting_m: inner.min_easting_m,
            max_northing_m: inner.max_northing_m,
            min_northing_m: inner.max_northing_m - rows * cell_size_m,
            max_easting_m: inner.min_easting_m + columns * cell_size_m,
        };
        let grid = TerrainGrid {
            columns: Count::new(columns as u32)?,
            rows: Count::new(rows as u32)?,
            origin_easting_m: Finite::new(grid_extent.min_easting_m)?,
            origin_northing_m: Finite::new(grid_extent.max_northing_m)?,
            origin_corner: OriginCorner::NorthWest,
            pixel_registration: PixelRegistration::CellCorner,
            axis_order: AxisOrder::EastingNorthing,
            row_order: RowOrder::NorthToSouth,
            cell_width_m: Positive::new(cell_size_m)?,
            cell_height_m: Positive::new(cell_size_m)?,
        };
        grid.validate_geometry()?;
        let tiles = catalogue
            .into_values()
            .filter(|tile| tile.extent.intersect(grid_extent).is_some())
            .collect();
        Ok(Self {
            requested_extent,
            grid_extent,
            grid,
            tiles,
            block: block as usize,
        })
    }

    pub fn cell_count(&self) -> u64 {
        u64::from(self.grid.columns.get()) * u64::from(self.grid.rows.get())
    }

    /// Build the requested grid from exact tile bytes supplied by the caller.
    pub fn read(
        self,
        bed: Option<BedDeclaration>,
        mut read_tile: impl FnMut(&RegisteredTile) -> io::Result<Vec<u8>>,
    ) -> Result<AcquiredTerrain, TerrainError> {
        let columns = self.grid.columns.get();
        let cells = self.cell_count();
        let mut sums = vec![0.0; cells as usize];
        let mut provenance = Vec::new();
        let mut transformations = Vec::new();
        if self.tiles.len() > 1 {
            transformations.push(TerrainTransformation::MosaicTiles);
        }
        if self
            .tiles
            .iter()
            .any(|tile| tile.extent.intersect(self.grid_extent) != Some(tile.extent))
        {
            transformations.push(TerrainTransformation::ClipToExtent);
        }
        if self.block > 1 {
            transformations.push(TerrainTransformation::BlockAverage);
        }
        for tile in &self.tiles {
            let tag_error = |error: &dyn std::fmt::Display| {
                TerrainError::new(format!("{}: {error}", tile.path()))
            };
            let bytes = read_tile(tile).map_err(|error| tag_error(&error))?;
            if bytes.len() != tile.size_bytes() {
                return Err(tag_error(&format!("expected {} bytes", tile.size_bytes())));
            }
            let imported =
                import_terrain(&bytes, &tile.options).map_err(|error| tag_error(&error))?;
            verify_registration(tile, &imported).map_err(|error| tag_error(&error))?;
            self.accumulate(tile.extent, &imported.elevations_m, &mut sums);
            let mut source = imported.report.provenance;
            source.source_url = Some(SourceUrl::new(tile.url())?);
            source.licence_url = Some(tile.licence_url.clone());
            source.attribution = Some(tile.attribution.clone());
            provenance.push(AreaSource {
                cache_path: tile.path.clone(),
                size_bytes: tile.size_bytes(),
                extent: tile.extent,
                provenance: source,
            });
        }

        let divisor = (self.block * self.block) as f64;
        let means = sums.into_iter().map(|sum| sum / divisor);
        let (mut quality, elevations_m) =
            raster::quality(means, columns, cells, Some(NoDataMarker::Nan))?;
        // The serialized grid uses null regardless of the marker in the source files.
        quality.no_data = None;
        let samples = if quality.missing_cells.get() == 0 {
            let projected_crs = ProjectedCrs {
                epsg: EpsgCode::new(2154).map_err(|error| TerrainError::new(error.to_string()))?,
            };
            let metadata = bed.map(|bed| TerrainMetadata {
                bed,
                provenance: provenance
                    .iter()
                    .map(|source| {
                        let mut record = source.provenance.clone();
                        record.transformations.extend(&transformations);
                        record
                    })
                    .collect(),
                artefact_sha256: None,
            });
            let domain = study_domain(&self.grid, projected_crs, 5720, elevations_m, metadata)?;
            AreaSamples::Complete { domain }
        } else {
            AreaSamples::Incomplete {
                grid: self.grid,
                elevations_m,
            }
        };
        Ok(AcquiredTerrain {
            horizontal_epsg: Count::new(2154)?,
            vertical_epsg: Count::new(5720)?,
            requested_extent: self.requested_extent,
            grid_extent: self.grid_extent,
            provenance,
            transformations,
            quality,
            samples,
        })
    }

    fn accumulate(&self, source: Extent, values: &[Option<f64>], sums: &mut [f64]) {
        let Some(overlap) = self.grid_extent.intersect(source) else {
            return;
        };
        let source_column = cells(overlap.min_easting_m - source.min_easting_m);
        let source_row = cells(source.max_northing_m - overlap.max_northing_m);
        let grid_column = cells(overlap.min_easting_m - self.grid_extent.min_easting_m);
        let grid_row = cells(self.grid_extent.max_northing_m - overlap.max_northing_m);
        for row in 0..cells(overlap.height()) {
            let start = (source_row + row) * TILE_CELLS + source_column;
            let source_row = &values[start..start + cells(overlap.width())];
            let grid_row = (grid_row + row) / self.block * self.grid.columns.get() as usize;
            for (column, value) in source_row.iter().enumerate() {
                let index = grid_row + (grid_column + column) / self.block;
                sums[index] += value.unwrap_or(f64::NAN);
            }
        }
    }
}

fn cells(length: f64) -> usize {
    (length / NATIVE_STEP_M) as usize
}

fn verify_registration(
    tile: &RegisteredTile,
    imported: &ImportedTerrain,
) -> Result<(), TerrainError> {
    let report = &imported.report;
    let grid = &report.grid;
    if report.horizontal_epsg.get() != 2154
        || report.vertical_epsg.get() != 5720
        || grid.columns.get() as usize != TILE_CELLS
        || grid.rows.get() as usize != TILE_CELLS
        || grid.origin_easting_m.get() != tile.extent.min_easting_m
        || grid.origin_northing_m.get() != tile.extent.max_northing_m
        || grid.cell_width_m.get() != NATIVE_STEP_M
        || grid.cell_height_m.get() != NATIVE_STEP_M
        || grid.pixel_registration != PixelRegistration::CellCorner
        || grid.row_order != RowOrder::NorthToSouth
        || !matches!(report.quality.no_data, Some(NoDataMarker::Value { value }) if value.get() == -9999.0)
    {
        return Err(TerrainError::new(
            "GeoTIFF does not match the pinned IGN WMS grid or no-data marker",
        ));
    }
    Ok(())
}

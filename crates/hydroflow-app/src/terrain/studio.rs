use std::path::Path;

use hydroflow_geo::{
    ImportedTerrain, TerrainReport,
    ign::{AreaPlan, AreaSamples, Extent},
};
use hydroflow_model::{
    coordinates::{EpsgCode, ProjectedCrs},
    manifest::Sha256,
    study::{BedDeclaration, Domain},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{Application, Error, Result, phrases::fill};

use super::{RegisteredTerrainCache, artefacts};

pub use hydroflow_geo::ign::AcquiredTerrain as IgnTerrain;

/// Largest grid that Studio prepares, saves, launches or displays. The browser holds
/// every input array in memory, so larger studies use the command line.
pub const MAX_STUDIO_CELLS: u64 = 240_000;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportedDomainRequest {
    artefact_sha256: Sha256,
    bed: BedDeclaration,
    requested_extent: Option<Extent>,
    block_size: Option<u32>,
}

#[derive(Serialize)]
pub struct ImportedDomain {
    domain: Domain,
    report: TerrainReport,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IgnDomainRequest {
    requested_extent: Extent,
    cell_size_m: f64,
    bed: BedDeclaration,
    #[serde(default)]
    allow_network: bool,
}

impl Application {
    pub fn imported_terrain_domain(
        &self,
        request: ImportedDomainRequest,
    ) -> Result<ImportedDomain> {
        let terrain = select(
            self.read_terrain(&request.artefact_sha256)?,
            request.requested_extent,
            request.block_size.unwrap_or(1),
            MAX_STUDIO_CELLS,
        )?;
        let report = terrain.report.clone();
        let domain = self.study_domain(terrain, &request.artefact_sha256, request.bed)?;
        Ok(ImportedDomain { domain, report })
    }

    /// The chosen cells to draw. A cell without a height is null.
    pub fn terrain_map(&self, request: ImportedDomainRequest) -> Result<Value> {
        let (extent, block) = (request.requested_extent, request.block_size.unwrap_or(1));
        let terrain = (self.read_terrain(&request.artefact_sha256)?)
            .select(extent, block, MAX_STUDIO_CELLS)
            .map_err(|why| Error::invalid(why.to_string()))?;
        Ok(
            json!({"grid": terrain.report.grid, "projected_crs": {"epsg": 2154},
            "terrain": {"kind": "grid", "elevation_m": terrain.elevations_m}}),
        )
    }

    pub(crate) fn read_terrain(&self, artefact: &Sha256) -> Result<ImportedTerrain> {
        // A saved terrain never changes and its digest is checked, so reading it takes no lock.
        let imported = artefacts::read(&self.root, artefact)?;
        if imported.report.horizontal_epsg.get() != 2154
            || imported.report.vertical_epsg.get() != 5720
        {
            return Err(Error::invalid(
                "imported terrain must use Lambert-93 and NGF-IGN69",
            ));
        }
        Ok(imported)
    }

    pub(crate) fn study_domain(
        &self,
        terrain: ImportedTerrain,
        artefact: &Sha256,
        bed: BedDeclaration,
    ) -> Result<Domain> {
        let study_crs = ProjectedCrs {
            epsg: EpsgCode::new(2154).expect("Lambert-93 EPSG code is positive"),
        };
        let mut domain = terrain
            .into_domain(study_crs, bed)
            .map_err(|why| Error::invalid(why.to_string()))?;
        if let Some(metadata) = &mut domain.terrain_metadata {
            metadata.artefact_sha256 = Some(artefact.clone());
        }
        Ok(domain)
    }

    /// The caller sets the cache location at startup. The request can only select registered coverage.
    pub fn ign_terrain_domain(
        &self,
        cache: &Path,
        request: IgnDomainRequest,
    ) -> Result<IgnTerrain> {
        if matches!(request.bed, BedDeclaration::Bathymetry { .. }) {
            return Err(Error::invalid(
                "registered IGN heights require a bed assumption; import a raster to supply bathymetry",
            ));
        }
        let plan = AreaPlan::registered(request.requested_extent, request.cell_size_m)
            .map_err(|why| Error::invalid(why.to_string()))?;
        if plan.cell_count() > MAX_STUDIO_CELLS {
            return Err(Error::invalid(format!(
                "terrain grid exceeds {MAX_STUDIO_CELLS} cells; increase cell size or reduce extent"
            )));
        }
        let _import = self.terrain.acquire_import()?;
        let mut cache = RegisteredTerrainCache::open(cache, request.allow_network)
            .map_err(|why| Error::Conflict(why.to_string()))?;
        let result = plan
            .read(Some(request.bed), |tile| cache.read(tile))
            .map_err(|why| Error::Conflict(why.to_string()))?;
        if matches!(result.samples, AreaSamples::Incomplete { .. }) {
            reject_missing(result.quality.missing_cells.get())?;
        }
        Ok(result)
    }
}

/// The cells to compute. None of them may miss its height.
fn select(
    imported: ImportedTerrain,
    extent: Option<Extent>,
    block_size: u32,
    max_cells: u64,
) -> Result<ImportedTerrain> {
    let terrain = imported
        .select(extent, block_size, max_cells)
        .map_err(|why| Error::invalid(why.to_string()))?;
    reject_missing(terrain.report.quality.missing_cells.get())?;
    Ok(terrain)
}

pub(crate) const MISSING_CELLS: &str =
    "selected terrain has {} missing cells; select an area with complete elevations";

fn reject_missing(missing: u64) -> Result<()> {
    if missing == 0 {
        return Ok(());
    }
    Err(Error::invalid(fill(MISSING_CELLS, &[&missing])))
}

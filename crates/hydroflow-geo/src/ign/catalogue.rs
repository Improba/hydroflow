use std::collections::BTreeMap;

use hydroflow_model::{
    contract::{Count, Label, SourceUrl},
    manifest::{RelativePath, Sha256},
};
use serde::Deserialize;

use crate::{SourceDate, TerrainError, TerrainImportOptions, VerticalReference};

use super::Extent;

const SOURCE: &str = "IGN, MNT LiDAR HD (Géoplateforme, WMS raster)";
const LICENCE: &str = "Licence Ouverte 2.0";
const LICENCE_URL: &str = "https://www.data.gouv.fr/datasets/mnt-lidar-hd";
const VERTICAL_EVIDENCE: &str = "IGN LiDAR HD product metadata, LAMB93 IGN69 elevations in metres";
const FILE_PREFIX: &str = "ign/lidar-hd-mnt/LHD_FXX_";
const FILE_SUFFIX: &str = "_MNT_O_0M50_LAMB93_IGN69.tif";
const WMS: &str = concat!(
    "https://data.geopf.fr/wms-r?SERVICE=WMS&VERSION=1.3.0&EXCEPTIONS=text/xml&REQUEST=GetMap",
    "&LAYERS=IGNF_LIDAR-HD_MNT_ELEVATION.ELEVATIONGRIDCOVERAGE.LAMB93",
    "&FORMAT=image/geotiff&STYLES=&CRS=EPSG:2154"
);
pub(super) const NATIVE_STEP_M: f64 = 0.5;
pub(super) const TILE_CELLS: usize = 2_000;

#[derive(Debug)]
pub struct RegisteredTile {
    pub(super) extent: Extent,
    pub(super) path: RelativePath,
    pub(super) url: String,
    pub(super) bytes: usize,
    pub(super) options: TerrainImportOptions,
    pub(super) licence_url: SourceUrl,
    pub(super) attribution: Label,
}

impl RegisteredTile {
    pub fn path(&self) -> &str {
        self.path.as_str()
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn size_bytes(&self) -> usize {
        self.bytes
    }

    pub fn sha256(&self) -> &Sha256 {
        self.options
            .expected_sha256
            .as_ref()
            .expect("the registered tile is pinned")
    }
}

#[derive(Deserialize)]
struct Manifest {
    schema_version: u32,
    dataset: Vec<Dataset>,
}

#[derive(Deserialize)]
struct Dataset {
    terrain_source_date: Option<SourceDate>,
    #[serde(flatten)]
    fields: toml::Table,
}

#[derive(Deserialize)]
struct TerrainDataset {
    source: Label,
    license: Label,
    license_url: SourceUrl,
    attribution: Label,
    file: Vec<File>,
}

#[derive(Deserialize)]
struct File {
    path: RelativePath,
    url: String,
    bytes: usize,
    sha256: Sha256,
}

pub(super) type Catalogue = BTreeMap<(u16, u16), RegisteredTile>;

pub(super) fn registered() -> Result<Catalogue, TerrainError> {
    parse(include_str!("../../../../data/manifest.toml"))
}

fn parse(document: &str) -> Result<Catalogue, TerrainError> {
    let manifest: Manifest = toml::from_str(document).map_err(|error| {
        TerrainError::new(format!("invalid registered terrain manifest: {error}"))
    })?;
    if manifest.schema_version != 1 {
        return Err(TerrainError::new("unsupported terrain manifest version"));
    }
    let mut tiles = BTreeMap::new();
    for dataset in manifest.dataset {
        let Some(source_date) = dataset.terrain_source_date else {
            continue;
        };
        let dataset: TerrainDataset =
            toml::Value::Table(dataset.fields)
                .try_into()
                .map_err(|error| {
                    TerrainError::new(format!("invalid registered terrain dataset: {error}"))
                })?;
        if dataset.source.as_str() != SOURCE
            || dataset.license.as_str() != LICENCE
            || dataset.license_url.as_str() != LICENCE_URL
        {
            return Err(TerrainError::new(
                "unapproved IGN terrain source or licence",
            ));
        }
        let vertical_reference = VerticalReference {
            epsg: Count::new(5720)?,
            evidence: Label::new(VERTICAL_EVIDENCE)?,
        };
        for file in dataset.file {
            let path = file.path.as_str();
            let tile_id = tile_id(path)?;
            let (x, y) = tile_id;
            let west = f64::from(x) * 1_000.0 - 0.25;
            let north = f64::from(y) * 1_000.0 + 0.25;
            let extent = Extent {
                min_easting_m: west,
                min_northing_m: north - 1_000.0,
                max_easting_m: west + 1_000.0,
                max_northing_m: north,
            };
            let name = path
                .rsplit('/')
                .next()
                .expect("registered tile has a basename");
            let expected_url = format!(
                "{WMS}&BBOX={},{},{},{}&WIDTH={TILE_CELLS}&HEIGHT={TILE_CELLS}&FILENAME={name}",
                extent.min_easting_m,
                extent.min_northing_m,
                extent.max_easting_m,
                extent.max_northing_m,
            );
            if file.url != expected_url {
                return Err(TerrainError::new(format!(
                    "unapproved IGN WMS host, request, or registration for {path}"
                )));
            }
            if file.bytes == 0 || file.bytes > crate::MAX_INPUT_BYTES {
                return Err(TerrainError::new(format!(
                    "invalid pinned byte count for {path}"
                )));
            }
            let tile = RegisteredTile {
                extent,
                path: file.path,
                url: file.url,
                bytes: file.bytes,
                options: TerrainImportOptions {
                    source: dataset.source.clone(),
                    licence: dataset.license.clone(),
                    source_date: source_date.clone(),
                    vertical_reference: Some(vertical_reference.clone()),
                    expected_sha256: Some(file.sha256),
                },
                licence_url: dataset.license_url.clone(),
                attribution: dataset.attribution.clone(),
            };
            if tiles.insert(tile_id, tile).is_some() {
                return Err(TerrainError::new("duplicate registered IGN tile"));
            }
        }
    }
    if tiles.is_empty() {
        return Err(TerrainError::new(
            "manifest has no eligible IGN terrain tiles",
        ));
    }
    Ok(tiles)
}

fn tile_id(path: &str) -> Result<(u16, u16), TerrainError> {
    let rejected = || TerrainError::new(format!("unrecognised IGN tile path {path}"));
    let (x, y) = path
        .strip_prefix(FILE_PREFIX)
        .and_then(|name| name.strip_suffix(FILE_SUFFIX))
        .and_then(|name| name.split_once('_'))
        .ok_or_else(rejected)?;
    let parse = |value: &str| {
        if value.len() == 4 && value.bytes().all(|byte| byte.is_ascii_digit()) {
            return value.parse::<u16>().map_err(|_| rejected());
        }
        Err(rejected())
    };
    Ok((parse(x)?, parse(y)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = include_str!("../../../../data/manifest.toml");

    #[test]
    fn rejects_unapproved_host_and_request_before_accessing_tile_bytes() {
        for changed in [
            MANIFEST.replacen(
                "https://data.geopf.fr/wms-r",
                "https://example.org/wms-r",
                1,
            ),
            MANIFEST.replacen(
                "https://data.geopf.fr/wms-r",
                "https://data.geopf.fr:443/wms-r",
                1,
            ),
            MANIFEST.replacen("1002999.75,6273000.25", "1003000,6273000", 1),
        ] {
            assert!(
                parse(&changed)
                    .unwrap_err()
                    .to_string()
                    .contains("unapproved IGN WMS")
            );
        }
    }

    #[test]
    fn rejects_unapproved_licence() {
        let changed = MANIFEST.replacen("Licence Ouverte 2.0", "Terms unknown", 1);
        assert!(
            parse(&changed)
                .unwrap_err()
                .to_string()
                .contains("source or licence")
        );
    }
}

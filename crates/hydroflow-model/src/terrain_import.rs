//! Provenance and quality metadata for imported elevation grids.

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use crate::{
    contract::{
        ContractError, Count, Finite, Index, Label, Positive, SafeUint, SourceUrl, Timestamp,
        present,
    },
    coordinates::{PixelRegistration, RowOrder},
    manifest::{RelativePath, Sha256},
    study::{
        AxisOrder, Grid, MissingData, OriginCorner,
        spatial::{PixelRegistrationWire, RowOrderWire},
    },
};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TerrainImportOptions {
    pub source: Label,
    pub licence: Label,
    pub source_date: SourceDate,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "VerticalReference")]
    pub vertical_reference: Option<VerticalReference>,
    /// If supplied, check the exact uploaded bytes before opening them.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Sha256")]
    pub expected_sha256: Option<Sha256>,
}

pub const SOURCE_DATE_RULE: &str = "expected a source date YYYY, YYYY-MM or YYYY-MM-DD";

/// A year, a month or a day recorded by the data source.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct SourceDate(String);

impl SourceDate {
    pub fn new(value: &str) -> Result<Self, ContractError> {
        let invalid = || ContractError::new(SOURCE_DATE_RULE);
        let rest = match value.len() {
            4 => "-01-01",
            7 => "-01",
            10 => "",
            _ => return Err(invalid()),
        };
        Timestamp::new(&format!("{value}{rest}T00:00:00Z")).map_err(|_| invalid())?;
        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl JsonSchema for SourceDate {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "SourceDate".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string", "minLength": 4, "maxLength": 10,
            "pattern": r"^(?!0000)[0-9]{4}(-(0[1-9]|1[0-2])(-(0[1-9]|[12][0-9]|3[01]))?)?$"
        })
    }
}

impl TryFrom<String> for SourceDate {
    type Error = ContractError;

    fn try_from(value: String) -> Result<Self, ContractError> {
        Self::new(&value)
    }
}

/// Source-backed declaration of the vertical CRS and metre elevation units.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VerticalReference {
    pub epsg: Count,
    pub evidence: Label,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TerrainReport {
    pub grid: TerrainGrid,
    pub horizontal_epsg: Count,
    pub vertical_epsg: Count,
    pub provenance: TerrainProvenance,
    pub quality: TerrainQuality,
}

/// Geometry in metres. Columns increase eastward, and rows follow `row_order`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TerrainGrid {
    pub columns: Count,
    pub rows: Count,
    pub origin_easting_m: Finite,
    pub origin_northing_m: Finite,
    pub origin_corner: OriginCorner,
    #[serde(with = "PixelRegistrationWire")]
    #[schemars(with = "PixelRegistrationWire")]
    pub pixel_registration: PixelRegistration,
    pub axis_order: AxisOrder,
    #[serde(with = "RowOrderWire")]
    #[schemars(with = "RowOrderWire")]
    pub row_order: RowOrder,
    pub cell_width_m: Positive,
    pub cell_height_m: Positive,
}

impl TerrainGrid {
    /// Validate the geometry using the same conventions as the study grid.
    pub fn validate_geometry(&self) -> Result<(), ContractError> {
        self.study_grid().map(|_| ())
    }

    /// A study requires complete elevations for this geometry.
    pub fn study_grid(&self) -> Result<Grid, ContractError> {
        let grid = Grid {
            columns: self.columns,
            rows: self.rows,
            origin_easting_m: self.origin_easting_m,
            origin_northing_m: self.origin_northing_m,
            origin_corner: self.origin_corner,
            pixel_registration: self.pixel_registration,
            axis_order: self.axis_order,
            row_order: self.row_order,
            cell_width_m: self.cell_width_m,
            cell_height_m: self.cell_height_m,
            missing_data: MissingData::Reject,
        };
        grid.validate_geometry()?;
        Ok(grid)
    }
}

/// NGF-IGN69, the only vertical reference that the import accepts.
pub const NGF_IGN69: u16 = 5720;

impl TerrainProvenance {
    /// Reference of the elevations. A record without one comes from a raster that names its own,
    /// which the import accepts in [`NGF_IGN69`] only.
    pub fn vertical_epsg(&self) -> u32 {
        (self.vertical_reference.as_ref())
            .map_or(u32::from(NGF_IGN69), |reference| reference.epsg.get())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TerrainProvenance {
    pub source: Label,
    pub licence: Label,
    pub source_date: SourceDate,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "SourceUrl")]
    pub source_url: Option<SourceUrl>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "SourceUrl")]
    pub licence_url: Option<SourceUrl>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Label")]
    pub attribution: Option<Label>,
    pub input_sha256: Sha256,
    pub raster_sha256: Sha256,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "RelativePath")]
    pub archive_member: Option<RelativePath>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "VerticalReference")]
    pub vertical_reference: Option<VerticalReference>,
    pub horizontal_reference: HorizontalReference,
    pub transformations: Vec<TerrainTransformation>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HorizontalReference {
    EpsgGeoKey,
    IgnLambert93Citation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TerrainTransformation {
    ExtractZipMember,
    MapNoDataToMissing,
    MosaicTiles,
    ClipToExtent,
    BlockAverage,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TerrainQuality {
    pub valid_cells: SafeUint,
    pub missing_cells: SafeUint,
    pub rows_with_missing_cells: SafeUint,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "MissingExtent")]
    pub missing_extent: Option<MissingExtent>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "NoDataMarker")]
    pub no_data: Option<NoDataMarker>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Finite")]
    pub min_elevation_m: Option<Finite>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Finite")]
    pub max_elevation_m: Option<Finite>,
}

/// Inclusive zero-based bounding rectangle of all missing cells, in raster order.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MissingExtent {
    pub first_column: Index,
    pub last_column: Index,
    pub first_row: Index,
    pub last_row: Index,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum NoDataMarker {
    Value { value: Finite },
    Nan,
}

use std::io::{Seek, Write};

use hydroflow_model::{coordinates::ProjectedCrs, study::Grid};
use tiff::{
    encoder::{TiffEncoder, colortype::Gray64Float},
    tags::Tag,
};

use crate::{
    TerrainError,
    geokeys::{METRE, MODEL, PROJECTED_CRS, PROJECTED_UNITS, RASTER, USER_DEFINED},
};

/// Stands for a cell without a value, as GDAL and QGIS expect.
pub const NO_DATA: f64 = -9999.0;
/// GDAL reads the band name and unit from this tag.
const GDAL_METADATA: Tag = Tag::Unknown(42112);

/// One quantity on a study grid.
pub struct MapRaster<'a> {
    pub grid: &'a Grid,
    pub crs: ProjectedCrs,
    /// Plain ASCII without XML markup.
    pub description: &'a str,
    pub unit: &'a str,
    /// Cells from north to south, then west to east.
    pub values: &'a [Option<f64>],
}

/// Write a north-up, single-band, uncompressed float64 GeoTIFF.
/// Water depths compress badly and every reader accepts plain samples.
/// The origin is the outer corner of the north-west cell.
pub fn write_map(raster: &MapRaster<'_>, output: impl Write + Seek) -> Result<(), TerrainError> {
    let grid = raster.grid;
    let epsg = u16::try_from(raster.crs.epsg.get())
        .ok()
        .filter(|&code| code < USER_DEFINED)
        .ok_or_else(|| {
            TerrainError::new(format!(
                "GeoTIFF cannot store EPSG:{} as a projected CRS code",
                raster.crs.epsg.get()
            ))
        })?;
    if [raster.description, raster.unit]
        .iter()
        .any(|text| !text.is_ascii() || text.contains(['<', '>', '&', '"']))
    {
        return Err(TerrainError::new("raster labels must be plain ASCII"));
    }
    let (easting, northing) = grid.storage_axes()?;
    if northing.increment_m() > 0.0 {
        return Err(TerrainError::new("map rasters need a north-first grid"));
    }
    if raster.values.len() as u64 != grid.cell_count() {
        return Err(TerrainError::new("raster size differs from its grid"));
    }
    let samples = raster
        .values
        .iter()
        .map(|&sample| match sample {
            None => Ok(NO_DATA),
            Some(value) if value.is_finite() && value != NO_DATA => Ok(value),
            Some(value) => Err(TerrainError::new(format!(
                "{} cannot hold the value {value}",
                raster.description
            ))),
        })
        .collect::<Result<Vec<_>, _>>()?;

    let mut file = TiffEncoder::new(output)?;
    let mut image = file.new_image::<Gray64Float>(grid.columns.get(), grid.rows.get())?;
    let tags = image.encoder();
    let keys = [
        [1, 1, 0, 4],
        [MODEL, 0, 1, 1],
        // Pixels cover areas, so the tiepoint is a cell corner.
        [RASTER, 0, 1, 1],
        [PROJECTED_CRS, 0, 1, epsg],
        [PROJECTED_UNITS, 0, 1, METRE],
    ];
    tags.write_tag(Tag::GeoKeyDirectoryTag, keys.as_flattened())?;
    tags.write_tag(
        Tag::ModelPixelScaleTag,
        &[grid.cell_width_m.get(), grid.cell_height_m.get(), 0.0][..],
    )?;
    tags.write_tag(
        Tag::ModelTiepointTag,
        &[0.0, 0.0, 0.0, easting.edge(0), northing.edge(0), 0.0][..],
    )?;
    tags.write_tag(Tag::GdalNodata, NO_DATA.to_string().as_str())?;
    let metadata = format!(
        "<GDALMetadata>\n\
         <Item name=\"DESCRIPTION\" sample=\"0\" role=\"description\">{}</Item>\n\
         <Item name=\"UNITTYPE\" sample=\"0\" role=\"unittype\">{}</Item>\n\
         </GDALMetadata>",
        raster.description, raster.unit
    );
    tags.write_tag(GDAL_METADATA, metadata.as_str())?;
    image.write_data(&samples)?;
    Ok(())
}

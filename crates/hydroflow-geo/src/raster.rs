use std::io::Cursor;

use hydroflow_model::{
    contract::{Count, Finite, Index, Positive, SafeUint},
    coordinates::{PixelRegistration, RowOrder},
    study::{AxisOrder, OriginCorner},
};
use tiff::{
    ColorType,
    decoder::{Decoder, DecodingResult, Limits},
    tags::{CompressionMethod, Tag},
};

use crate::{
    MAX_INPUT_BYTES, MAX_RASTER_CELLS, MissingExtent, NoDataMarker, TerrainError, TerrainGrid,
    TerrainImportOptions, TerrainQuality,
    geokeys::{self, References},
};

pub struct DecodedRaster {
    pub grid: TerrainGrid,
    pub references: References,
    pub quality: TerrainQuality,
    pub elevations_m: Vec<Option<f64>>,
}

pub fn decode(bytes: &[u8], options: &TerrainImportOptions) -> Result<DecodedRaster, TerrainError> {
    crate::directory::validate(bytes)?;
    let mut limits = Limits::default();
    limits.decoding_buffer_size = MAX_RASTER_CELLS * size_of::<f64>();
    limits.intermediate_buffer_size = MAX_INPUT_BYTES;
    let mut decoder = Decoder::new(Cursor::new(bytes))?.with_limits(limits);
    let (columns, rows) = decoder.dimensions()?;
    let cells = u64::from(columns) * u64::from(rows);
    if cells == 0 || cells > MAX_RASTER_CELLS as u64 {
        return Err(TerrainError::new(format!(
            "terrain raster must have between 1 and {MAX_RASTER_CELLS} cells"
        )));
    }
    if decoder.more_images()
        || decoder.find_tag(Tag::SubIfd)?.is_some()
        || decoder
            .find_tag_unsigned::<u16>(Tag::NewSubfileType)?
            .unwrap_or(0)
            != 0
        || decoder
            .find_tag_unsigned::<u16>(Tag::SubfileType)?
            .unwrap_or(1)
            != 1
    {
        return Err(TerrainError::new(
            "GeoTIFF must contain one elevation image without masks or overviews",
        ));
    }
    if decoder
        .find_tag_unsigned::<u16>(Tag::Orientation)?
        .unwrap_or(1)
        != 1
    {
        return Err(TerrainError::new(
            "GeoTIFF Orientation must store top-to-bottom rows and left-to-right columns",
        ));
    }
    if decoder.find_tag(Tag::Unknown(42112))?.is_some() {
        return Err(TerrainError::new(
            "GeoTIFF GDAL metadata may declare unsupported band scales, offsets, or units",
        ));
    }
    let bits = match decoder.colortype()? {
        ColorType::Gray(bits)
            if matches!(bits, 8 | 16 | 32 | 64)
                && decoder.get_tag_unsigned::<u16>(Tag::PhotometricInterpretation)? == 1 =>
        {
            bits
        }
        _ => {
            return Err(TerrainError::new(
                "GeoTIFF requires one black-is-zero numeric elevation band",
            ));
        }
    };
    let compression = decoder
        .find_tag_unsigned::<u16>(Tag::Compression)?
        .unwrap_or(1);
    if !matches!(compression, 1 | 5 | 32773) {
        let method = CompressionMethod::from_u16_exhaustive(compression);
        return Err(TerrainError::new(format!(
            "GeoTIFF {method:?} compression (code {compression}) is unsupported"
        )));
    }
    let format = decoder
        .find_tag_unsigned::<u16>(Tag::SampleFormat)?
        .unwrap_or(1);
    if !matches!((format, bits), (1 | 2, 8 | 16 | 32) | (3, 32 | 64)) {
        return Err(TerrainError::new(format!(
            "GeoTIFF SampleFormat {format} with {bits} bits is unsupported"
        )));
    }

    let references = geokeys::read(&mut decoder, options.vertical_reference.as_ref())?;
    let grid = geometry(&mut decoder, references.registration, columns, rows)?;
    let no_data = no_data_marker(&mut decoder, format, bits)?;
    let image = decoder.read_image()?;
    let (quality, elevations_m) = match image {
        DecodingResult::U8(data) => {
            quality(data.into_iter().map(f64::from), columns, cells, no_data)?
        }
        DecodingResult::U16(data) => {
            quality(data.into_iter().map(f64::from), columns, cells, no_data)?
        }
        DecodingResult::U32(data) => {
            quality(data.into_iter().map(f64::from), columns, cells, no_data)?
        }
        DecodingResult::I8(data) => {
            quality(data.into_iter().map(f64::from), columns, cells, no_data)?
        }
        DecodingResult::I16(data) => {
            quality(data.into_iter().map(f64::from), columns, cells, no_data)?
        }
        DecodingResult::I32(data) => {
            quality(data.into_iter().map(f64::from), columns, cells, no_data)?
        }
        DecodingResult::F32(data) => {
            quality(data.into_iter().map(f64::from), columns, cells, no_data)?
        }
        DecodingResult::F64(data) => quality(data.into_iter(), columns, cells, no_data)?,
        _ => {
            return Err(TerrainError::new(
                "GeoTIFF decoder returned an unsupported sample type",
            ));
        }
    };
    Ok(DecodedRaster {
        grid,
        references,
        quality,
        elevations_m,
    })
}

fn geometry(
    decoder: &mut Decoder<Cursor<&[u8]>>,
    registration: PixelRegistration,
    columns: u32,
    rows: u32,
) -> Result<TerrainGrid, TerrainError> {
    if decoder.find_tag(Tag::ModelTransformationTag)?.is_some() {
        return Err(TerrainError::new(
            "GeoTIFF ModelTransformationTag is unsupported; supply a north-up pixel scale and tiepoint",
        ));
    }
    let scale = decoder.get_tag_f64_vec(Tag::ModelPixelScaleTag)?;
    let &[width, height, 0.0] = scale.as_slice() else {
        return Err(TerrainError::new(
            "GeoTIFF ModelPixelScaleTag requires two cell dimensions and zero vertical scale",
        ));
    };
    let width = Positive::new(width)
        .map_err(|_| TerrainError::new("GeoTIFF pixel width must be positive and finite"))?;
    let height = Positive::new(height).map_err(|_| {
        TerrainError::new("GeoTIFF pixel height must be positive and finite for a north-up grid")
    })?;
    let tiepoint = decoder.get_tag_f64_vec(Tag::ModelTiepointTag)?;
    let &[column, row, 0.0, x, y, 0.0] = tiepoint.as_slice() else {
        return Err(TerrainError::new(
            "GeoTIFF ModelTiepointTag requires one horizontal tiepoint and zero vertical offset",
        ));
    };
    if !column.is_finite() || !row.is_finite() {
        return Err(TerrainError::new(
            "GeoTIFF ModelTiepointTag requires finite raster coordinates",
        ));
    }
    let grid = TerrainGrid {
        columns: Count::new(columns)?,
        rows: Count::new(rows)?,
        origin_easting_m: Finite::new(x - column * width.get())?,
        origin_northing_m: Finite::new(y + row * height.get())?,
        origin_corner: OriginCorner::NorthWest,
        pixel_registration: registration,
        axis_order: AxisOrder::EastingNorthing,
        row_order: RowOrder::NorthToSouth,
        cell_width_m: width,
        cell_height_m: height,
    };
    grid.validate_geometry()?;
    Ok(grid)
}

fn no_data_marker(
    decoder: &mut Decoder<Cursor<&[u8]>>,
    format: u16,
    bits: u8,
) -> Result<Option<NoDataMarker>, TerrainError> {
    let Some(tag) = decoder.find_tag(Tag::GdalNodata)? else {
        return Ok(None);
    };
    let tag = tag.into_string()?;
    let marker = tag.trim();
    let invalid = || {
        TerrainError::new("GeoTIFF GDAL_NODATA marker is invalid or outside the sample type range")
    };
    if format == 3 && marker.eq_ignore_ascii_case("nan") {
        return Ok(Some(NoDataMarker::Nan));
    }
    let original = marker.parse::<f64>().map_err(|_| invalid())?;
    let value = match (format, bits) {
        (3, 32) => {
            let rounded = f64::from(original as f32);
            if rounded == 0.0 && original != 0.0 {
                return Err(invalid());
            }
            rounded
        }
        (3, 64) => original,
        (1, bits)
            if original.fract() == 0.0 && (0.0..((1_u64 << bits) as f64)).contains(&original) =>
        {
            original
        }
        (2, bits) if original.fract() == 0.0 => {
            let extent = (1_u64 << (bits - 1)) as f64;
            if !(-extent..extent).contains(&original) {
                return Err(invalid());
            }
            original
        }
        _ => return Err(invalid()),
    };
    Ok(Some(NoDataMarker::Value {
        value: Finite::new(value).map_err(|_| invalid())?,
    }))
}

pub(crate) fn quality(
    samples: impl ExactSizeIterator<Item = f64>,
    columns: u32,
    cells: u64,
    no_data: Option<NoDataMarker>,
) -> Result<(TerrainQuality, Vec<Option<f64>>), TerrainError> {
    if samples.len() as u64 != cells {
        return Err(TerrainError::new(
            "GeoTIFF elevation count differs from its dimensions",
        ));
    }
    let mut elevations = Vec::with_capacity(samples.len());
    let mut missing = 0;
    let mut missing_rows = 0;
    let mut min_column = u32::MAX;
    let mut max_column = 0;
    let mut first_row = None;
    let mut last_row = None;
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for (index, sample) in samples.enumerate() {
        let is_missing = match no_data {
            Some(NoDataMarker::Nan) => sample.is_nan(),
            Some(NoDataMarker::Value { value }) => sample == value.get(),
            None => false,
        };
        if is_missing {
            let (row, column) = (index as u32 / columns, index as u32 % columns);
            if last_row != Some(row) {
                missing_rows += 1;
                first_row.get_or_insert(row);
                last_row = Some(row);
            }
            min_column = min_column.min(column);
            max_column = max_column.max(column);
            missing += 1;
            elevations.push(None);
        } else if sample.is_finite() {
            min = min.min(sample);
            max = max.max(sample);
            elevations.push(Some(sample));
        } else {
            return Err(TerrainError::new(format!(
                "GeoTIFF cell {index} contains a nonfinite value without a matching no-data marker"
            )));
        }
    }
    let missing_extent = if let Some((first_row, last_row)) = first_row.zip(last_row) {
        Some(MissingExtent {
            first_column: Index::new(min_column)?,
            last_column: Index::new(max_column)?,
            first_row: Index::new(first_row)?,
            last_row: Index::new(last_row)?,
        })
    } else {
        None
    };
    Ok((
        TerrainQuality {
            valid_cells: SafeUint::new(cells - missing)?,
            missing_cells: SafeUint::new(missing)?,
            rows_with_missing_cells: SafeUint::new(missing_rows)?,
            missing_extent,
            no_data,
            min_elevation_m: (missing < cells).then(|| Finite::new(min)).transpose()?,
            max_elevation_m: (missing < cells).then(|| Finite::new(max)).transpose()?,
        },
        elevations,
    ))
}

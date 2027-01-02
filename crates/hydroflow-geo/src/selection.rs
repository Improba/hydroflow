use std::ops::Range;

use hydroflow_model::{
    contract::{Count, Finite, Positive},
    coordinates::PixelRegistration,
    study::GridAxis,
};

use crate::{
    ImportedTerrain, MAX_RASTER_CELLS, NoDataMarker, TerrainError, TerrainTransformation,
    ign::Extent,
    raster,
    sentences::{NO_AREA, NO_WHOLE_CELL, OUTSIDE, fill},
};

impl ImportedTerrain {
    /// Clip to complete source cells and aggregate whole square blocks in storage order.
    pub fn select(
        mut self,
        extent: Option<Extent>,
        block: u32,
        max_cells: u64,
    ) -> Result<Self, TerrainError> {
        let grid = self.report.grid.study_grid()?;
        let source_cells = grid.cell_count();
        if source_cells > MAX_RASTER_CELLS as u64 || self.elevations_m.len() as u64 != source_cells
        {
            return Err(TerrainError::new(
                "terrain elevation count differs from its grid or exceeds the raster limit",
            ));
        }
        if block == 0 {
            return Err(TerrainError::new("block_size must be a positive integer"));
        }

        let (easting, northing) = grid.storage_axes()?;
        let [columns, rows] = within([easting, northing], extent)?;
        let output_columns = (columns.end - columns.start) / block;
        let output_rows = (rows.end - rows.start) / block;
        let output_cells = u64::from(output_columns) * u64::from(output_rows);
        if output_cells == 0 {
            return Err(TerrainError::new(NO_WHOLE_CELL));
        }
        if output_cells > max_cells {
            return Err(TerrainError::new(format!(
                "terrain grid exceeds {max_cells} cells; increase block size or reduce extent"
            )));
        }
        let clipped = columns.start != 0
            || rows.start != 0
            || columns.start + output_columns * block != easting.cell_count()
            || rows.start + output_rows * block != northing.cell_count();
        if block == 1 && !clipped {
            return Ok(self);
        }

        let mut means = Vec::with_capacity(output_cells as usize);
        let source_stride = easting.cell_count() as usize;
        for row in 0..output_rows {
            let start_row = (rows.start + row * block) as usize;
            for column in 0..output_columns {
                let start_column = (columns.start + column * block) as usize;
                means.push(block_mean(
                    &self.elevations_m,
                    source_stride,
                    start_row,
                    start_column,
                    block as usize,
                ));
            }
        }
        let (mut quality, elevations_m) = raster::quality(
            means.into_iter(),
            output_columns,
            output_cells,
            Some(NoDataMarker::Nan),
        )?;
        quality.no_data = self.report.quality.no_data;
        self.elevations_m = elevations_m;
        self.report.quality = quality;
        let grid = &mut self.report.grid;
        grid.columns = Count::new(output_columns)?;
        grid.rows = Count::new(output_rows)?;
        grid.cell_width_m = Positive::new(easting.increment_m().abs() * f64::from(block))?;
        grid.cell_height_m = Positive::new(northing.increment_m().abs() * f64::from(block))?;
        let origin = |axis: GridAxis, start| {
            let offset = match grid.pixel_registration {
                PixelRegistration::CellCorner => 0.0,
                PixelRegistration::CellCentre => axis.increment_m() * f64::from(block) / 2.0,
            };
            Finite::new(axis.edge(start) + offset)
        };
        grid.origin_easting_m = origin(easting, columns.start)?;
        grid.origin_northing_m = origin(northing, rows.start)?;
        let transformations = &mut self.report.provenance.transformations;
        if clipped {
            transformations.push(TerrainTransformation::ClipToExtent);
        }
        if block != 1 {
            transformations.push(TerrainTransformation::BlockAverage);
        }
        Ok(self)
    }

    /// Columns and rows of whole source cells in the extent, before any average.
    pub fn cells_within(&self, extent: Option<Extent>) -> Result<[u32; 2], TerrainError> {
        let (easting, northing) = self.report.grid.study_grid()?.storage_axes()?;
        Ok(within([easting, northing], extent)?.map(|cells| cells.end - cells.start))
    }
}

fn within(axes: [GridAxis; 2], extent: Option<Extent>) -> Result<[Range<u32>; 2], TerrainError> {
    let [easting, northing] = axes;
    match extent {
        Some(extent) if extent.is_area() => Ok([
            inward(easting, extent.min_easting_m, extent.max_easting_m)?,
            inward(northing, extent.min_northing_m, extent.max_northing_m)?,
        ]),
        Some(_) => Err(TerrainError::new(NO_AREA)),
        None => Ok([0..easting.cell_count(), 0..northing.cell_count()]),
    }
}

/// Bring a limit back to the edge that it passes by less than one source cell. Tiles seldom start
/// on a round number. Compare positions: a difference of large coordinates loses the last digits.
pub(crate) fn to_edge(limit: f64, low: f64, high: f64, cell: f64) -> f64 {
    if low - cell < limit && limit < high + cell {
        limit.clamp(low, high)
    } else {
        limit
    }
}

/// Keep only whole cells and use exact edge comparisons even on a decimal lattice.
fn inward(axis: GridAxis, min: f64, max: f64) -> Result<Range<u32>, TerrainError> {
    let last = axis.cell_count();
    let ascending = axis.increment_m() > 0.0;
    let (a, b) = (axis.edge(0), axis.edge(last));
    let (low, high) = (a.min(b), a.max(b));
    let [from, to] = [min, max].map(|limit| {
        let limit = to_edge(limit, low, high, axis.increment_m().abs());
        // Sums of decimal sizes reach an edge within their last digits. They mean that edge.
        let nearest = ((limit - a) / axis.increment_m()).round();
        let edge = axis.edge((nearest as u32).min(last));
        let close = (edge - limit).abs() <= 4.0 * f64::EPSILON * limit.abs();
        if close { edge } else { limit }
    });
    let (near, far) = if ascending { (from, to) } else { (to, from) };
    let outside = || TerrainError::new(fill(OUTSIDE, &[&min, &max, &low, &high]));
    let start = axis.cell_at(near).ok_or_else(outside)?;
    let end = axis.cell_at(far).ok_or_else(outside)?;
    let start = start + u32::from(axis.edge(start) != near);
    let end = if far == axis.edge(last) { last } else { end };
    Ok(start..end.max(start))
}

fn block_mean(
    samples: &[Option<f64>],
    stride: usize,
    row: usize,
    column: usize,
    block: usize,
) -> f64 {
    let mut values = (row..row + block).flat_map(|row| {
        let start = row * stride + column;
        samples[start..start + block].iter().copied()
    });
    let mut mean = values.next().flatten().unwrap_or(f64::NAN);
    for (index, value) in values.enumerate() {
        let Some(value) = value else { return f64::NAN };
        let count = (index + 2) as f64;
        // The difference between opposite-sign elevations can overflow.
        let adjustment = if mean.is_sign_positive() == value.is_sign_positive() {
            (value - mean) / count
        } else {
            value / count - mean / count
        };
        mean += adjustment;
    }
    mean
}

#[test]
fn a_limit_one_whole_cell_outside_does_not_come_back() {
    // 700000 - 699999.9 is less than 0.1 once rounded.
    assert_eq!(to_edge(699_999.9, 700_000.0, 700_010.0, 0.1), 699_999.9);
    assert_eq!(to_edge(699_999.91, 700_000.0, 700_010.0, 0.1), 700_000.0);
    assert_eq!(to_edge(700_010.1, 700_000.0, 700_010.0, 0.1), 700_010.1);
}

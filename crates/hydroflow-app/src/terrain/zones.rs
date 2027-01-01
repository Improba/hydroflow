//! Ground of the fine zones of a study, read from a GeoTIFF.

use std::path::Path;

use hydroflow_geo::{MAX_INPUT_BYTES, import_terrain};
use hydroflow_model::{
    contract::{Count, Finite, Index},
    coordinates::VerticalDatum,
    study::{FineGround, MAX_GROUND_SAMPLES, Study},
};

use super::{MAX_OPTIONS_BYTES, read_file};
use crate::{Error, Result, decode_json};

/// Largest offset between the sides of the raster cells and those of the study, m.
const OFFSET: f64 = 1e-6;

/// The same study, with the elevations of the raster over every cell that its zones divide.
/// Takes the place of an earlier ground. The rest of the study keeps its own elevations.
pub fn with_ground(study: &Study, source: &Path, options: &Path) -> Result<Study> {
    let options = decode_json(&read_file(options, MAX_OPTIONS_BYTES)?)?;
    let terrain = import_terrain(&read_file(source, MAX_INPUT_BYTES)?, &options)
        .map_err(|error| Error::invalid(error.to_string()))?;
    fn refuse<T>(why: String) -> Result<T> {
        Err(Error::invalid(format!("ground of the zones: {why}")))
    }

    let mut study = study.clone();
    let Some(refinement) = &mut study.domain.refinement else {
        return refuse("the study has no domain.refinement.zones".into());
    };
    refinement.ground = None;
    let extent = study.divided_extent()?;
    let [first_row, last_row, first_column, last_column] =
        extent.ok_or_else(|| Error::invalid("the zones divide no cell"))?;

    let report = terrain.report;
    let crs = study.domain.projected_crs.epsg.get();
    if report.horizontal_epsg.get() != crs {
        return refuse(format!(
            "the raster uses EPSG:{}, the study EPSG:{crs}",
            report.horizontal_epsg.get()
        ));
    }
    if let VerticalDatum::Epsg(datum) = study.domain.vertical_datum
        && datum.get() != report.vertical_epsg.get()
    {
        return refuse(format!(
            "the raster elevations use EPSG:{}, those of the study EPSG:{}",
            report.vertical_epsg.get(),
            datum.get()
        ));
    }

    let (x, y) = study.domain.grid.storage_axes()?;
    let raster = report.grid.study_grid()?;
    let (raster_x, raster_y) = raster.storage_axes()?;
    let (width, sample) = (x.increment_m(), raster_x.increment_m());
    let divisions = (width / sample).round();
    let whole = |axis: f64, step: f64| (axis - divisions * step).abs() <= 1e-9 * axis.abs();
    if divisions < 1.0 || !whole(width, sample) || !whole(y.increment_m(), raster_y.increment_m()) {
        return refuse(format!(
            "a study cell of {width} m does not hold a whole number of raster cells of {sample} m, \
             with rows from north to south"
        ));
    }
    // First raster cell of the divided cells, and how many follow.
    let locate = |study: f64, raster: f64, step: f64, cells: u32, held: u32| {
        let first = ((study - raster) / step).round();
        if (raster + first * step - study).abs() > OFFSET {
            return refuse("the raster cells do not line up with the study cells".into());
        }
        let wanted = f64::from(cells) * divisions;
        if first < 0.0 || first + wanted > f64::from(held) {
            return refuse(
                "the raster does not cover the divided cells and those added around them".into(),
            );
        }
        Ok((first as usize, wanted as usize))
    };
    let (rows, columns) = (last_row - first_row + 1, last_column - first_column + 1);
    let (west, across) = locate(
        x.edge(first_column),
        raster_x.edge(0),
        sample,
        columns,
        raster.columns.get(),
    )?;
    let (north, down) = locate(
        y.edge(first_row),
        raster_y.edge(0),
        raster_y.increment_m(),
        rows,
        raster.rows.get(),
    )?;
    if (across * down) as u64 > MAX_GROUND_SAMPLES {
        return refuse(format!("more than {MAX_GROUND_SAMPLES} samples"));
    }
    let mut elevation_m = Vec::with_capacity(across * down);
    for row in north..north + down {
        let start = row * raster.columns.get() as usize + west;
        for value in &terrain.elevations_m[start..start + across] {
            let Some(value) = value else {
                return refuse("the raster has missing cells there".into());
            };
            elevation_m.push(Finite::new(*value)?);
        }
    }
    let ground = FineGround {
        first_row: Index::new(first_row)?,
        first_column: Index::new(first_column)?,
        rows: Count::new(rows)?,
        columns: Count::new(columns)?,
        divisions: Count::new(divisions as u32)?,
        elevation_m,
        provenance: Some(report.provenance),
    };
    if let Some(refinement) = &mut study.domain.refinement {
        refinement.ground = Some(ground);
    }
    study.validate()?;
    Ok(study)
}

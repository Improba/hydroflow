//! Hazard values of a published run at one place.

use hydroflow_model::{
    contract::{Finite, Label},
    manifest::{RunId, RunState},
    study::{Study, StudyPoint, Terrain},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{ResultQuality, hazard::vertical_epsg, result_quality};
use crate::{Application, Error, LaunchPolicy, Result, hazard::Quantity, rivers::maximum_note};

/// A position in the study's projected coordinates, or a probe that the study declares.
#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Position(StudyPoint),
    Probe(Label),
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlaceInput {
    run_id: RunId,
    place: Place,
}

/// The time of the maximum proves no more: the water may have been about to fall.
pub(crate) const AT_END: &str =
    "The greatest water depth is reached at the end of the run. A longer run could give more.";
/// In a divided cell that time is of the mean depth. Some fine cells may already be falling.
pub(crate) const MEAN_AT_END: &str = "In this divided cell, the greatest mean water depth is \
    reached at the end of the run. A longer run could give more.";

/// Values of the study cell that holds the place. Absent ones are omitted.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct PlaceReading {
    pub schema_version: u32,
    pub run_id: RunId,
    pub state: RunState,
    pub quality: ResultQuality,
    /// Simulated time covered by the values.
    pub elapsed_s: f64,
    pub dry_depth_m: f64,
    pub vertical_datum_epsg: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub probe: Option<Label>,
    pub easting_m: Finite,
    pub northing_m: Finite,
    pub cell: PlaceCell,
    /// Whether fine zones divide the cell. Its level is then the mean of the highest levels of its
    /// fine cells, and every other value rests on its means.
    pub divided_cell: bool,
    /// Absent in a cell that never exceeded the dry depth.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_depth_m: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_level_m: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_depth_time_s: Option<f64>,
    /// Given with a maximum of the staggered scheme only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_note: Option<&'static str>,
    /// Given when the greatest depth, a mean in a divided cell, is at the last instant of the run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_end_note: Option<&'static str>,
    /// In the order of the study. Empty in a cell that was never wet.
    pub thresholds: Vec<PlaceThreshold>,
}

/// Middle and size of the cell.
#[derive(Clone, Copy, Debug, Serialize, JsonSchema)]
pub struct PlaceCell {
    pub easting_m: f64,
    pub northing_m: f64,
    pub width_m: f64,
    pub height_m: f64,
}

#[derive(Clone, Copy, Debug, Serialize, JsonSchema)]
pub struct PlaceThreshold {
    pub depth_m: f64,
    /// Absent when the depth never exceeded the threshold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arrival_time_s: Option<f64>,
    pub duration_s: f64,
    /// The depth was still above the threshold at the end, so the duration is a lower bound.
    pub open_at_end: bool,
}

pub(crate) fn read_place(
    app: &Application,
    input: PlaceInput,
    _: LaunchPolicy,
) -> Result<PlaceReading> {
    app.read_place(&input.run_id, &input.place)
}

impl Application {
    /// Read the hazard values of a published run at one place.
    pub fn read_place(&self, id: &RunId, place: &Place) -> Result<PlaceReading> {
        let recorded = self.recorded_hazard(id)?;
        let (hazard, run) = (&recorded.hazard, recorded.archive.manifest());
        let study = recorded.archive.study();
        let (probe, point) = locate(study, place)?;
        let grid = &study.domain.grid;
        let (eastings, northings) = grid.storage_axes()?;
        let Some((row, column)) = grid.cell_at(point) else {
            return Err(Error::invalid(format!(
                "easting {} and northing {} lie outside the grid, which spans eastings {} to {} \
                 and northings {} to {}",
                point.easting_m.get(),
                point.northing_m.get(),
                eastings.edge(0),
                eastings.edge(eastings.cell_count()),
                northings.edge(northings.cell_count()),
                northings.edge(0),
            )));
        };
        let Terrain::Grid { elevation_m } = &study.domain.terrain else {
            unreachable!("validated hydraulic terrain");
        };
        let at = [row as usize, column as usize];
        let index = at[0] * grid.columns.get() as usize + at[1];
        let divided = recorded.levels.iter().find(|(cell, _)| *cell == index);
        let max_depth_m = hazard.value(at, Quantity::MaxDepth);
        let max_depth_time_s = hazard.value(at, Quantity::MaxDepthTime);
        let asked = (study.outputs.hazard.iter()).flat_map(|asked| &asked.depth_thresholds_m);
        let thresholds = asked.enumerate().filter_map(|(k, depth)| {
            Some(PlaceThreshold {
                depth_m: depth.get(),
                arrival_time_s: hazard.value(at, Quantity::Arrival(k)),
                duration_s: hazard.value(at, Quantity::Duration(k))?,
                open_at_end: hazard.above_at_end(at, k),
            })
        });
        Ok(PlaceReading {
            schema_version: 1,
            run_id: run.run_id.clone(),
            state: run.state,
            quality: result_quality(run),
            elapsed_s: hazard.time(),
            dry_depth_m: recorded.dry_depth_m,
            vertical_datum_epsg: vertical_epsg(study),
            probe,
            easting_m: point.easting_m,
            northing_m: point.northing_m,
            cell: PlaceCell {
                easting_m: eastings.edge(column) + eastings.increment_m() / 2.0,
                northing_m: northings.edge(row) + northings.increment_m() / 2.0,
                width_m: grid.cell_width_m.get(),
                height_m: grid.cell_height_m.get(),
            },
            divided_cell: divided.is_some(),
            max_depth_m,
            max_level_m: match divided {
                Some((_, level)) => *level,
                None => max_depth_m.map(|depth| elevation_m[index].get() + depth),
            },
            max_depth_time_s,
            maximum_note: max_depth_m.and_then(|_| maximum_note(study)),
            at_end_note: (max_depth_time_s.filter(|time| *time >= hazard.time()))
                .map(|_| divided.map_or(AT_END, |_| MEAN_AT_END)),
            thresholds: thresholds.collect(),
        })
    }
}

fn locate(study: &Study, place: &Place) -> Result<(Option<Label>, StudyPoint)> {
    let id = match place {
        Place::Position(point) => return Ok((None, *point)),
        Place::Probe(id) => id,
    };
    let probes = &study.domain.probes;
    if let Some(probe) = probes.iter().find(|probe| &probe.id == id) {
        return Ok((Some(id.clone()), probe.point));
    }
    let names: Vec<_> = probes.iter().map(|probe| probe.id.as_str()).collect();
    Err(Error::invalid(format!(
        "no probe {:?} in the study of this run. Declared probes: {}",
        id.as_str(),
        if names.is_empty() {
            "none".into()
        } else {
            names.join(", ")
        }
    )))
}

//! What a user is told about fine zones, and the table of their cells.

use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

use hydroflow_model::{
    hydraulic::{HydraulicStudy, parts},
    manifest::{RunId, RunState},
    study::{RefinementReport, Study},
};
use serde::{Deserialize, Serialize};

use crate::{
    Application, Error, Result,
    export::{ResultQuality, result_quality},
};

const HEADER: &str =
    "easting_m,northing_m,cell_width_m,cell_height_m,ground_m,max_depth_m,last_depth_m";

/// Depths of every computed cell, in the order of the study's division.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FineDepths {
    /// Highest over every accepted step.
    pub max_depth_m: Vec<f64>,
    pub last_depth_m: Vec<f64>,
}

/// Three decimals at most, or powers of ten for a value that they would hide.
pub(crate) fn short(value: f64) -> String {
    let text = format!("{value:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    match text {
        "0" | "-0" if value != 0.0 => format!("{value:.1e}"),
        "-0" => "0".into(),
        _ => text.into(),
    }
}

/// Dry fine cells that the water reaches from the first step, if any.
pub(crate) fn flooded_at_once(report: &RefinementReport) -> Option<String> {
    (report.dry_cells_below_level > 0).then(|| {
        format!(
            "Fine zones: {} dry fine cells lie up to {} m below the water level of a neighbouring \
             study cell. They start dry and water may enter at once.",
            report.dry_cells_below_level,
            short(report.largest_depth_below_level_m)
        )
    })
}

/// Warnings of a run with fine zones. Each fits in a label.
pub(crate) fn notes(report: &RefinementReport) -> Vec<String> {
    let mut notes = vec![
        format!(
            "Fine zones: {} study cells touched by the outlines, {} divided further to grade them, \
             {} cells computed.",
            report.refined_cells, report.transition_cells, report.computed_cells
        ),
        "Fine zones: maps, sections and hazard values show the mean of each study cell. \
         Export refined for the depth of each fine cell."
            .into(),
    ];
    let smallest = report.smallest_cell_m;
    notes.extend(match report.ground_sample_m {
        None => Some(
            "Fine zones: no finer ground was given. The cells are smaller but their ground has no \
             more detail than the study."
                .into(),
        ),
        Some(sample) if sample > smallest => Some(format!(
            "Fine zones: the ground has samples of {} m for cells down to {} m. It adds no detail \
             below its own spacing.",
            short(sample),
            short(smallest)
        )),
        Some(_) => None,
    });
    if report.ground_sample_m.is_some() {
        notes.push(format!(
            "Fine zones: the mean of the finer ground differs from the study elevation by up to \
             {} m in a study cell.",
            short(report.largest_ground_gap_m)
        ));
    }
    notes.extend(flooded_at_once(report));
    // S-21 in docs/science/limits.md.
    notes.extend(
        [
            "Fine zones: a front on wet ground that crosses a zone edge leaves a ripple. In a \
             trial its error was 1.25 times that of a whole grid.",
            "Fine zones: a flow on a slope oblique to the grid is less accurate where cells \
             change size. In a trial its speed was 1.1% off.",
            "Fine zones: stability where cells change size was observed in trials. It is not proven.",
        ]
        .map(String::from),
    );
    notes
}

/// Result of an export of the fine cells.
#[derive(Clone, Debug, Serialize)]
pub struct FineExport {
    pub run_id: RunId,
    pub state: RunState,
    pub quality: ResultQuality,
    /// Cells in the table.
    pub cells: usize,
}

impl Application {
    /// Write one line per fine cell of a published run to a new CSV file.
    pub fn export_fine_cells(&self, id: &RunId, destination: &Path) -> Result<FineExport> {
        /// The rest of the file describes the study grid.
        #[derive(Deserialize)]
        struct Maxima {
            refined: FineDepths,
        }

        self.recover(id)?;
        let archive = self.archive(id)?;
        let run = archive.manifest();
        if archive.study().domain.refinement.is_none() {
            return Err(Error::Conflict(
                "the study of this run has no fine zones".into(),
            ));
        }
        if run.diagnostics.is_none() {
            return Err(Error::Conflict(format!(
                "{} run has no accepted state to export",
                result_quality(run).as_str()
            )));
        }
        let hydraulic = archive.study().hydraulic_study()?;
        let Maxima { refined } = serde_json::from_slice(&archive.read_maxima()?)?;
        let file = File::create_new(destination).map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                Error::Conflict(format!("output already exists: {}", destination.display()))
            } else {
                error.into()
            }
        })?;
        let mut output = BufWriter::new(file);
        let cells = write(archive.study(), &hydraulic, &refined, &mut output)?;
        output.flush()?;
        output.get_ref().sync_all()?;
        Ok(FineExport {
            run_id: id.clone(),
            state: run.state,
            quality: result_quality(run),
            cells,
        })
    }
}

/// Lines follow the study from south to north, then each study cell in the same way.
fn write(
    study: &Study,
    hydraulic: &HydraulicStudy,
    depths: &FineDepths,
    output: &mut impl Write,
) -> Result<usize> {
    let division = (hydraulic.division.as_ref())
        .filter(|division| {
            [&depths.max_depth_m, &depths.last_depth_m].map(Vec::len) == [division.h.len(); 2]
        })
        .ok_or_else(|| Error::invalid("fine depths differ from the study"))?;
    let (easting, northing) = study.domain.grid.storage_axes()?;
    let (west, south) = (easting.edge(0), northing.edge(northing.cell_count()));
    let count = [hydraulic.nx, hydraulic.ny];
    let (mut cell, mut lines) = (0, 0);
    writeln!(output, "{HEADER}")?;
    for (k, &level) in division.levels.iter().enumerate() {
        let [nx, ny] = parts(count, level);
        let [width, height] = [hydraulic.dx / nx as f64, hydraulic.dy / ny as f64];
        for fine in 0..nx * ny {
            if level > 0 {
                let x = (k % count[0] * nx + fine % nx) as f64 + 0.5;
                let y = (k / count[0] * ny + fine / nx) as f64 + 0.5;
                writeln!(
                    output,
                    "{},{},{width},{height},{},{},{}",
                    west + x * width,
                    south + y * height,
                    division.bed[cell],
                    depths.max_depth_m[cell],
                    depths.last_depth_m[cell]
                )?;
                lines += 1;
            }
            cell += 1;
        }
    }
    Ok(lines)
}

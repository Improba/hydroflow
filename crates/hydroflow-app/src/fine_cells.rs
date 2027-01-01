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

use hydroflow_store::RunArchive;

use crate::{
    Application, Error, Result,
    export::{ResultQuality, result_quality, series::section::Sampling},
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

/// Three decimals at most, or powers of ten for a value that they would hide or that has more than
/// nine digits before them. At most 14 characters.
pub(crate) fn short(value: f64) -> String {
    if value.abs() >= 1e9 {
        return format!("{value:.3e}");
    }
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
            "Fine zones: {} dry fine cells lie up to {} m below the water level of a study cell \
             beside them. Water may enter at once.",
            report.dry_cells_below_level,
            short(report.largest_depth_below_level_m)
        )
    })
}

/// Stands beside the discharge of a section that meets a divided cell.
pub(crate) const SECTION_NOTE: &str = "This discharge uses the mean of each study cell, so it can be \
    wrong where the section cuts only part of a divided cell. Extend the section to the limits of \
    the study cells, or place it outside the zone.";

/// Which cells of the study are divided, in its own order. Empty without fine zones.
pub(crate) fn divided_mask(study: &Study) -> Result<Vec<bool>> {
    if study.domain.refinement.is_none() {
        return Ok(Vec::new());
    }
    let hydraulic = study.hydraulic_study()?;
    let mut mask = vec![false; hydraulic.nx * hydraulic.ny];
    divided_cells(&hydraulic).for_each(|cell| mask[cell] = true);
    Ok(mask)
}

/// Warnings of a run, none without fine zones.
pub(crate) fn notes(study: &Study, report: Option<&RefinementReport>) -> Result<Vec<String>> {
    let Some(report) = report else {
        return Ok(Vec::new());
    };
    let divided = divided_mask(study)?;
    let sections = &study.domain.sections;
    let mut met = 0;
    for section in sections {
        let line = Sampling::new(&study.domain.grid, section.start, section.end)?;
        met += usize::from(line.meets(&divided));
    }
    Ok(sentences(report, [met, sections.len()]))
}

/// The same from what was found: `met` sections of a study meet a divided cell. Each sentence fits
/// in a label whatever the numbers.
fn sentences(report: &RefinementReport, [met, sections]: [usize; 2]) -> Vec<String> {
    let mut notes = vec![
        format!(
            "Fine zones: {} study cells touched by the outlines, {} divided further to grade them, \
             {} cells computed.",
            report.refined_cells, report.transition_cells, report.computed_cells
        ),
        "Fine zones: in a divided cell, maps, probes, speeds, times, hazard and diagnostics rest on \
         means. Water levels are read on its wet fine cells."
            .into(),
    ];
    if met > 0 {
        notes.push(format!(
            "Fine zones: {met} of {sections} sections meet a divided cell. Their discharge can be wrong \
             there. Extend them to study cell limits."
        ));
    }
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
            "Fine zones: beside a change of cell size, the acceleration of each small face is off by g/3 \
             times the slope of the water surface along the face.",
            "Fine zones: this error does not shrink with the cells. It cancels over the pair of faces \
             at first order. Read results away from that edge.",
            "Fine zones: stability where cells change size was observed in trials. It is not proven.",
        ]
        .map(String::from),
    );
    notes
}

/// Position of each divided study cell in the order of the study, in the order of the solver.
pub(crate) fn divided_cells(hydraulic: &HydraulicStudy) -> impl Iterator<Item = usize> {
    let (nx, ny) = (hydraulic.nx, hydraulic.ny);
    let levels = hydraulic
        .division
        .iter()
        .flat_map(|division| &division.levels);
    (levels.enumerate())
        .filter(|(_, level)| **level > 0)
        .map(move |(k, _)| (ny - 1 - k / nx) * nx + k % nx)
}

/// Position of each divided study cell in the order of the study, with its water level for these
/// depths of the fine cells. The level is the mean by area of ground plus depth over the wet fine
/// cells. There is none when no fine cell is wet.
///
/// Every level that a divided cell publishes comes from here. It is never the mean ground plus
/// the mean depth.
pub(crate) fn divided_levels(
    hydraulic: &HydraulicStudy,
    depths: &[f64],
) -> Vec<(usize, Option<f64>)> {
    let Some(division) = &hydraulic.division else {
        return Vec::new();
    };
    let starts = division.starts([hydraulic.nx, hydraulic.ny]);
    let divided = (0..division.levels.len()).filter(|&k| division.levels[k] > 0);
    (divided.zip(divided_cells(hydraulic)))
        .map(|(k, cell)| {
            let fine = starts[k]..starts[k + 1];
            let (mut sum, mut wet) = (0.0, 0);
            for (bed, depth) in division.bed[fine.clone()].iter().zip(&depths[fine]) {
                if *depth > hydraulic.dry_depth {
                    sum += bed + depth;
                    wet += 1;
                }
            }
            (cell, (wet > 0).then(|| sum / f64::from(wet)))
        })
        .collect()
}

/// Depths of the fine cells of a verified run.
pub(crate) fn stored_depths(
    archive: &RunArchive,
    hydraulic: &HydraulicStudy,
) -> Result<FineDepths> {
    /// The rest of the file describes the study grid.
    #[derive(Deserialize)]
    struct Maxima {
        refined: FineDepths,
    }

    let Maxima { refined } = serde_json::from_slice(&archive.read_maxima()?)?;
    let cells = hydraulic.division.as_ref().map(|division| division.h.len());
    if [&refined.max_depth_m, &refined.last_depth_m].map(|depths| Some(depths.len())) != [cells; 2]
    {
        return Err(Error::invalid("fine depths differ from the study"));
    }
    Ok(refined)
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
        let refined = stored_depths(&archive, &hydraulic)?;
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

#[cfg(test)]
mod tests {
    use hydroflow_model::{contract::Label, study::Study};
    use serde_json::{Value, json};

    use super::*;

    /// A run stops when a warning is too long for a label.
    #[test]
    fn every_warning_fits_a_label_whatever_its_numbers() {
        let widest = [
            f64::MAX,
            -f64::MAX,
            -f64::MIN_POSITIVE,
            -999_999_999.999,
            1e80,
        ];
        for value in widest {
            // No ground, then samples larger than the smallest cell, then smaller ones.
            for (ground_sample_m, smallest_cell_m) in [
                (None, value),
                (Some(value.abs()), value),
                (Some(value), value.abs()),
            ] {
                let report = RefinementReport {
                    zones: Vec::new(),
                    refined_cells: u64::MAX,
                    transition_cells: u64::MAX,
                    transition_area_m2: value,
                    starting_cells: u64::MAX,
                    computed_cells: u64::MAX,
                    smallest_cell_m,
                    ground_sample_m,
                    largest_ground_gap_m: value,
                    initial_volume_change_m3: value,
                    dry_cells_below_level: u64::MAX,
                    largest_depth_below_level_m: value,
                };
                let sentences = sentences(&report, [usize::MAX; 2]);
                assert!(sentences.iter().any(|s| s.contains("dry fine cells")));
                assert!(sentences.iter().any(|s| s.contains("sections")));
                for text in sentences {
                    let count = text.chars().count();
                    assert!(Label::new(&text).is_ok(), "{count} characters: {text}");
                }
            }
        }
    }

    #[test]
    fn a_level_is_the_mean_of_ground_and_depth_over_wet_fine_cells() {
        let mut study: Value = serde_json::from_slice(include_bytes!(
            "../../hydroflow-model/examples/hydraulic.json"
        ))
        .unwrap();
        study["domain"]["grid"]["cell_height_m"] = json!(5.0);
        // Inside the cell of the second row and the third column.
        let corners = [[11.0, 2.0], [14.0, 2.0], [14.0, 4.0]];
        let outline = corners.map(|[x, y]| [700_000.0 + x, 6_599_990.0 + y]);
        study["domain"]["refinement"] =
            json!({"zones": [{"id": "Mill", "outline": outline, "level": 1}]});
        study["numerics"]["scheme"] = json!({"kind": "staggered"});
        let study: Study = serde_json::from_value(study).unwrap();
        let mut hydraulic = study.hydraulic_study().unwrap();
        let division = hydraulic.division.as_mut().unwrap();
        // The solver counts from the south, so this is its third cell.
        assert_eq!(division.levels, [0, 0, 1, 0, 0, 0]);
        division.bed[2..6].copy_from_slice(&[0.25, 0.5, 3.0, 1.0]);
        let mut depths = vec![1.0; division.bed.len()];
        depths[2..6].copy_from_slice(&[1.0, 1.25, hydraulic.dry_depth, 0.0]);
        // Levels of 1.25 and 1.75 m. A film no deeper than the threshold does not count.
        assert_eq!(divided_levels(&hydraulic, &depths), [(5, Some(1.5))]);
        depths[2..6].fill(hydraulic.dry_depth);
        assert_eq!(divided_levels(&hydraulic, &depths), [(5, None)]);
        hydraulic.division = None;
        assert_eq!(divided_levels(&hydraulic, &[]), []);
    }
}

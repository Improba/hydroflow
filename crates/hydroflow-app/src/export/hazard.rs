//! Hazard maps of a published run, one GeoTIFF per quantity.

use std::{
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::{Path, PathBuf},
    process,
};

use hydroflow_geo::{MapRaster, NO_DATA, write_map};
use hydroflow_model::{
    contract::SafeUint,
    coordinates::VerticalDatum,
    manifest::{RunId, RunState, Sha256},
    study::{Study, Terrain},
};
use hydroflow_store::RunArchive;
use rustix::{
    fs::{CWD, RenameFlags, renameat_with},
    io::Errno,
};
use serde::Serialize;

use super::{ResultQuality, result_quality, storage};
use crate::{
    Application, Error, Result,
    fine_cells::{divided_levels, stored_depths},
    hazard::{HazardMaps, Quantity},
    rivers::maximum_note,
};

const INDEX: &str = "hazard.json";

/// Describes the rasters next to it. Also the command's result.
#[derive(Clone, Debug, Serialize)]
pub struct HazardExport {
    pub schema_version: u32,
    pub run_id: RunId,
    pub state: RunState,
    pub quality: ResultQuality,
    pub resolved_study_sha256: Sha256,
    /// Accepted steps and simulated time covered by the maps.
    pub step_count: u64,
    pub elapsed_s: f64,
    pub dry_depth_m: f64,
    pub projected_crs_epsg: u32,
    pub vertical_datum_epsg: Option<u32>,
    pub sample_type: &'static str,
    pub no_data: f64,
    /// Given with the staggered scheme only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_note: Option<&'static str>,
    pub rasters: Vec<HazardRaster>,
}

#[derive(Clone, Debug, Serialize)]
pub struct HazardRaster {
    pub file: String,
    pub quantity: &'static str,
    pub unit: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth_threshold_m: Option<f64>,
    /// What the value of a divided study cell rests on. Omitted without fine zones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub divided_cells: Option<&'static str>,
    pub cells_with_value: usize,
    pub size_bytes: SafeUint,
    pub sha256: Sha256,
}

struct Map {
    name: &'static str,
    unit: &'static str,
    label: &'static str,
    quantity: Quantity,
    threshold: Option<f64>,
}

fn maps(thresholds: &[f64]) -> Vec<Map> {
    let mut maps: Vec<_> = [
        ("max_depth", "m", "Maximum depth", Quantity::MaxDepth),
        ("max_level", "m", "Maximum water level", Quantity::MaxDepth),
        ("max_speed", "m/s", "Maximum speed", Quantity::MaxSpeed),
        (
            "max_depth_speed",
            "m2/s",
            "Maximum depth times speed",
            Quantity::MaxDepthSpeed,
        ),
        (
            "max_depth_time",
            "s",
            "Time of maximum depth",
            Quantity::MaxDepthTime,
        ),
    ]
    .into_iter()
    .map(|(name, unit, label, quantity)| Map {
        name,
        unit,
        label,
        quantity,
        threshold: None,
    })
    .collect();
    for (index, &depth) in thresholds.iter().enumerate() {
        for (name, label, quantity) in [
            (
                "arrival_time",
                "Arrival time of depth above",
                Quantity::Arrival(index),
            ),
            (
                "duration",
                "Time spent with depth above",
                Quantity::Duration(index),
            ),
        ] {
            maps.push(Map {
                name,
                unit: "s",
                label,
                quantity,
                threshold: Some(depth),
            });
        }
    }
    maps
}

/// The hazard values of a published run, checked against its study.
pub(super) struct Recorded {
    pub archive: RunArchive,
    pub hazard: HazardMaps,
    pub dry_depth_m: f64,
    /// Highest level of each divided cell, by its index in the study. Empty without fine zones.
    pub levels: Vec<(usize, Option<f64>)>,
}

impl Application {
    pub(super) fn recorded_hazard(&self, id: &RunId) -> Result<Recorded> {
        self.recover(id)?;
        let archive = self.archive(id)?;
        let run = archive.manifest();
        let study = archive.study();
        if study.outputs.hazard.is_none() {
            return Err(Error::Conflict(
                "the study of this run has no outputs.hazard, so its maximum maps, arrivals \
                 and durations cannot be exported"
                    .into(),
            ));
        }
        if run.diagnostics.is_none() {
            return Err(Error::Conflict(format!(
                "{} run has no accepted state to map",
                result_quality(run).as_str()
            )));
        }
        let hydraulic = study.hydraulic_study()?;
        let hazard = HazardMaps::read(&archive.read_hazard()?, study, &hydraulic)?;

        // For a highest level, each fine cell has its own ground and its own highest depth.
        let levels = match &hydraulic.division {
            Some(_) => {
                let depths = stored_depths(&archive, &hydraulic)?;
                divided_levels(&hydraulic, &depths.max_depth_m)
            }
            None => Vec::new(),
        };
        Ok(Recorded {
            hazard,
            dry_depth_m: hydraulic.dry_depth,
            levels,
            archive,
        })
    }

    /// Write the hazard maps of a published run into a new directory.
    pub fn export_hazard(&self, id: &RunId, destination: &Path) -> Result<HazardExport> {
        let recorded = self.recorded_hazard(id)?;
        let (hazard, run) = (&recorded.hazard, recorded.archive.manifest());
        let study = recorded.archive.study();
        let stage = Stage::new(destination)?;
        let rasters = write_rasters(study, hazard, &recorded.levels, &stage.path)?;
        let export = HazardExport {
            schema_version: 1,
            run_id: run.run_id.clone(),
            state: run.state,
            quality: result_quality(run),
            resolved_study_sha256: run.resolved_study_sha256.clone(),
            step_count: hazard.step(),
            elapsed_s: hazard.time(),
            dry_depth_m: recorded.dry_depth_m,
            projected_crs_epsg: study.domain.projected_crs.epsg.get(),
            vertical_datum_epsg: vertical_epsg(study),
            sample_type: "float64",
            no_data: NO_DATA,
            maximum_note: maximum_note(study),
            rasters,
        };
        let mut index = File::create_new(stage.path.join(INDEX))?;
        serde_json::to_writer_pretty(&mut index, &export)?;
        index.write_all(b"\n")?;
        index.sync_all()?;
        stage.publish(destination)?;
        Ok(export)
    }
}

pub(super) fn vertical_epsg(study: &Study) -> Option<u32> {
    match study.domain.vertical_datum {
        VerticalDatum::Unknown => None,
        VerticalDatum::Epsg(code) => Some(code.get()),
    }
}

/// `levels` replaces the highest level of the divided cells.
fn write_rasters(
    study: &Study,
    hazard: &HazardMaps,
    levels: &[(usize, Option<f64>)],
    output: &Path,
) -> Result<Vec<HazardRaster>> {
    let Terrain::Grid { elevation_m: bed } = &study.domain.terrain else {
        unreachable!("validated hydraulic terrain");
    };
    let thresholds: Vec<f64> = study
        .outputs
        .hazard
        .iter()
        .flat_map(|hazard| &hazard.depth_thresholds_m)
        .map(|depth| depth.get())
        .collect();
    let mut rasters = Vec::new();
    for map in maps(&thresholds) {
        let mut values: Vec<_> = hazard.rows(map.quantity).collect();
        // The bed is fixed, so the highest level comes with the greatest depth.
        if map.name == "max_level" {
            for (value, bed) in values.iter_mut().zip(bed) {
                *value = value.map(|depth| bed.get() + depth);
            }
            for &(cell, level) in levels {
                values[cell] = level;
            }
        }
        let (file, mut description) = match map.threshold {
            Some(depth) => (
                format!("{}_{depth}m.tif", map.name),
                format!("{} {depth} m", map.label),
            ),
            None => (format!("{}.tif", map.name), map.label.to_owned()),
        };
        let basis = study.domain.refinement.as_ref().map(|_| match map.name {
            "max_level" => "divided cells: mean of the highest levels of the fine cells",
            _ => "divided cells: from means",
        });
        if let Some(basis) = basis {
            description = format!("{description} ({basis})");
        }
        let mut target = File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(output.join(&file))?;
        let mut buffer = BufWriter::new(&mut target);
        write_map(
            &MapRaster {
                grid: &study.domain.grid,
                crs: study.domain.projected_crs,
                description: &description,
                unit: map.unit,
                values: &values,
            },
            &mut buffer,
        )
        .map_err(|error| Error::invalid(error.to_string()))?;
        buffer.flush()?;
        drop(buffer);
        target.sync_all()?;
        let size_bytes = SafeUint::new(target.metadata()?.len())?;
        rasters.push(HazardRaster {
            sha256: storage::fingerprint(&mut target, size_bytes)?,
            file,
            quantity: map.name,
            unit: map.unit,
            depth_threshold_m: map.threshold,
            divided_cells: basis,
            cells_with_value: values.iter().flatten().count(),
            size_bytes,
        });
    }
    Ok(rasters)
}

/// A private directory next to the destination, removed unless published.
struct Stage {
    path: PathBuf,
}

impl Stage {
    fn new(destination: &Path) -> Result<Self> {
        let destination = std::path::absolute(destination)?;
        let (Some(parent), Some(name)) = (destination.parent(), destination.file_name()) else {
            return Err(Error::invalid("select a new directory for the maps"));
        };
        if fs::symlink_metadata(&destination).is_ok() {
            return Err(exists(&destination));
        }
        let path = parent.join(format!(
            ".hydroflow-hazard-{}-{}",
            process::id(),
            name.to_string_lossy()
        ));
        fs::create_dir(&path)?;
        Ok(Self { path })
    }

    fn publish(self, destination: &Path) -> Result<()> {
        File::open(&self.path)?.sync_all()?;
        renameat_with(CWD, &self.path, CWD, destination, RenameFlags::NOREPLACE).map_err(|error| {
            match error {
                Errno::EXIST => exists(destination),
                error => io::Error::from(error).into(),
            }
        })
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn exists(destination: &Path) -> Error {
    Error::Conflict(format!(
        "export destination already exists: {}",
        destination.display()
    ))
}

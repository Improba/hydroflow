use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString},
    fs,
    path::{Path, PathBuf},
};

use hydroflow_model::{
    manifest::FloatPrecision,
    study::{FieldDimensions, FieldName, FieldUnit, Study, VerticalSampling},
};
use serde_json::{Value, json};

use crate::{Error, Result};

use super::chunks::GZIP_LEVEL;

pub(super) const METADATA: &str = "zarr.json";
/// Water level of each divided study cell, NaN elsewhere: docs/contracts/fine-zones.md.
pub(super) const DIVIDED_LEVEL: &str = "divided_level";

#[derive(Debug)]
pub(super) struct FieldLayout {
    pub arrays: Vec<ArrayLayout>,
    pub precision: FloatPrecision,
    domain: Value,
    start_time_utc: Value,
    period_s: u32,
    planned_frames: usize,
}

impl FieldLayout {
    pub fn new(study: &Study, precision: FloatPrecision) -> Result<Self> {
        study.validate()?;
        let grid = &study.domain.grid;
        let every_steps = study.outputs.every_steps.get();
        let mut arrays: Vec<_> = study
            .outputs
            .fields
            .iter()
            .map(|field| ArrayLayout {
                directory: field_directory(field.name),
                spatial_shape: match field.dimensions {
                    FieldDimensions::Scalar {} => None,
                    FieldDimensions::HorizontalGrid { .. } => {
                        Some([grid.rows.get() as usize, grid.columns.get() as usize])
                    }
                },
                name: Some(field.name),
                unit: field.unit,
                dimensions: field.dimensions.clone(),
            })
            .collect();
        if study.stores_divided_level() {
            arrays.push(ArrayLayout {
                directory: DIVIDED_LEVEL,
                spatial_shape: Some([grid.rows.get() as usize, grid.columns.get() as usize]),
                name: None,
                unit: FieldUnit::Metres,
                dimensions: FieldDimensions::HorizontalGrid {
                    vertical: VerticalSampling::Surface {},
                },
            });
        }
        Ok(Self {
            arrays,
            precision,
            domain: serde_json::to_value(&study.domain)?,
            start_time_utc: serde_json::to_value(&study.conditions.start_time_utc)?,
            period_s: study.period_s(),
            planned_frames: (study.step_count() / every_steps + 1) as usize,
        })
    }

    pub fn elapsed_s(&self, index: usize) -> Option<u32> {
        (index < self.planned_frames).then(|| index as u32 * self.period_s)
    }

    pub fn check_frame_count(&self, frames: usize, complete: bool) -> Result<()> {
        if frames > self.planned_frames || (complete && frames != self.planned_frames) {
            return Err(Error::invalid(format!(
                "stored field frame count {frames} does not match the {} planned frames",
                self.planned_frames
            )));
        }
        Ok(())
    }

    pub fn group_metadata(&self, frames: usize) -> Value {
        json!({
            "zarr_format": 3,
            "node_type": "group",
            "attributes": {
                "projected_crs": self.domain["projected_crs"],
                "vertical_datum": self.domain["vertical_datum"],
                "grid": self.domain["grid"],
                "time": {
                    "start_time_utc": self.start_time_utc,
                    "period_s": self.period_s,
                    "frame_count": frames,
                },
            },
        })
    }

    pub fn verify(
        &self,
        root: &Path,
        complete: bool,
        metadata_limit: Option<u64>,
    ) -> Result<usize> {
        verify_entries(
            root,
            [(METADATA, EntryKind::File)].into_iter().chain(
                self.arrays
                    .iter()
                    .map(|array| (array.directory, EntryKind::Directory)),
            ),
        )?;
        let group = read_metadata(root, metadata_limit)?;
        let frames = group
            .pointer("/attributes/time/frame_count")
            .and_then(Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .ok_or_else(|| Error::invalid("Zarr field group has no valid frame count"))?;
        self.check_frame_count(frames, complete)?;
        if group != self.group_metadata(frames) {
            return Err(Error::invalid(
                "Zarr field group metadata does not match the study",
            ));
        }
        for array in &self.arrays {
            let directory = root.join(array.directory);
            array.verify(&directory, frames, self.precision, metadata_limit)?;
        }
        Ok(frames)
    }
}

#[derive(Debug)]
pub(super) struct ArrayLayout {
    pub directory: &'static str,
    /// None for the level of divided cells, which a study does not declare.
    pub name: Option<FieldName>,
    unit: FieldUnit,
    dimensions: FieldDimensions,
    spatial_shape: Option<[usize; 2]>,
}

impl ArrayLayout {
    pub fn cell_count(&self) -> usize {
        self.spatial_shape
            .map_or(1, |[rows, columns]| rows * columns)
    }

    pub fn chunk_path(&self, index: usize) -> PathBuf {
        let chunk = Path::new(self.directory).join("c").join(index.to_string());
        match self.spatial_shape {
            Some(_) => chunk.join("0").join("0"),
            None => chunk,
        }
    }

    pub fn metadata(&self, frames: usize, precision: FloatPrecision) -> Value {
        let (shape, chunk_shape, dimensions) = match self.spatial_shape {
            Some([rows, columns]) => (
                vec![frames, rows, columns],
                vec![1, rows, columns],
                vec!["time", "y", "x"],
            ),
            None => (vec![frames], vec![1], vec!["time"]),
        };
        let data_type = match precision {
            FloatPrecision::F32 => "float32",
            FloatPrecision::F64 => "float64",
        };
        json!({
            "zarr_format": 3,
            "node_type": "array",
            "shape": shape,
            "data_type": data_type,
            "dimension_names": dimensions,
            "chunk_grid": {"name": "regular", "configuration": {"chunk_shape": chunk_shape}},
            "chunk_key_encoding": {"name": "default", "configuration": {"separator": "/"}},
            "fill_value": "NaN",
            "codecs": [
                {"name": "bytes", "configuration": {"endian": "little"}},
                {"name": "gzip", "configuration": {"level": GZIP_LEVEL}},
            ],
            "attributes": {
                "units": self.unit,
                "field_dimensions": self.dimensions,
            },
        })
    }

    fn verify(
        &self,
        path: &Path,
        frames: usize,
        precision: FloatPrecision,
        metadata_limit: Option<u64>,
    ) -> Result<()> {
        let mut entries = vec![(METADATA, EntryKind::File)];
        if frames != 0 {
            entries.push(("c", EntryKind::Directory));
        }
        verify_entries(path, entries)?;
        if read_metadata(path, metadata_limit)? != self.metadata(frames, precision) {
            return Err(Error::invalid(format!(
                "Zarr field metadata for {} does not match the study",
                self.directory
            )));
        }
        if frames == 0 {
            return Ok(());
        }

        let chunks = path.join("c");
        let entry_kind = if self.spatial_shape.is_some() {
            EntryKind::Directory
        } else {
            EntryKind::File
        };
        verify_entries(
            &chunks,
            (0..frames).map(|index| (index.to_string(), entry_kind)),
        )?;
        if entry_kind == EntryKind::Directory {
            for index in 0..frames {
                let instant = chunks.join(index.to_string());
                verify_entries(&instant, [("0", EntryKind::Directory)])?;
                verify_entries(&instant.join("0"), [("0", EntryKind::File)])?;
            }
        }
        Ok(())
    }
}

fn read_metadata(directory: &Path, limit: Option<u64>) -> Result<Value> {
    let path = directory.join(METADATA);
    let bytes = match limit {
        Some(limit) => crate::inventory::read_bounded_file(&path, limit)?,
        None => fs::read(path)?,
    };
    Ok(serde_json::from_slice(&bytes)?)
}

const fn field_directory(name: FieldName) -> &'static str {
    match name {
        FieldName::DummySignal => "dummy_signal",
        FieldName::DummyEastComponent => "dummy_east_component",
        FieldName::DummyNorthComponent => "dummy_north_component",
        FieldName::Depth => "depth",
        FieldName::VelocityEast => "velocity_east",
        FieldName::VelocityNorth => "velocity_north",
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EntryKind {
    Directory,
    File,
}

fn verify_entries<S: AsRef<OsStr>>(
    directory: &Path,
    expected: impl IntoIterator<Item = (S, EntryKind)>,
) -> Result<()> {
    let mut remaining: BTreeMap<OsString, EntryKind> = expected
        .into_iter()
        .map(|(name, kind)| (name.as_ref().to_os_string(), kind))
        .collect();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let Some(kind) = remaining.remove(&entry.file_name()) else {
            return Err(Error::invalid(format!(
                "unexpected Zarr field entry {}",
                entry.path().display()
            )));
        };
        if !(kind == EntryKind::File && file_type.is_file()
            || kind == EntryKind::Directory && file_type.is_dir())
        {
            return Err(Error::invalid(format!(
                "incorrect type for Zarr field entry {}",
                entry.path().display()
            )));
        }
    }
    if let Some((name, _)) = remaining.first_key_value() {
        return Err(Error::invalid(format!(
            "missing Zarr field entry {}",
            directory.join(name).display()
        )));
    }
    Ok(())
}

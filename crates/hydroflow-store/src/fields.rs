//! Restricted Zarr v3 storage for the fields declared by a resolved study.

mod chunks;
mod layout;
mod parallel;
#[cfg(test)]
mod tests;

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use hydroflow_model::{
    manifest::{ArtefactKind, FloatPrecision, RunArtefact, Sha256},
    study::{FieldName, Study},
};

use crate::{Error, FIELDS, Result, inventory};
use layout::{ArrayLayout, DIVIDED_LEVEL, FieldLayout, METADATA};
use parallel::for_each;

/// Byte count of the published Zarr metadata for a completed run.
pub fn planned_field_metadata_bytes(study: &Study, precision: FloatPrecision) -> Result<u64> {
    let layout = FieldLayout::new(study, precision)?;
    let frames = (study.step_count() / study.outputs.every_steps.get() + 1) as usize;
    let mut size = serde_json::to_vec_pretty(&layout.group_metadata(frames))?.len();
    for array in &layout.arrays {
        size += serde_json::to_vec_pretty(&array.metadata(frames, precision))?.len();
    }
    Ok(size as u64)
}

/// One output instant with exactly one value slice per declared field.
///
/// Grid slices follow the study's row order, with columns varying fastest.
/// A scalar field has a one-element slice. Fields may be supplied in any order.
#[derive(Debug)]
pub struct FieldFrame<'a> {
    pub elapsed_s: u32,
    pub values: &'a [(FieldName, &'a [f64])],
}

pub(crate) struct FieldWriter {
    root: PathBuf,
    layout: FieldLayout,
    frames: usize,
    incomplete_frame: bool,
    threads: usize,
}

impl FieldWriter {
    pub(crate) fn new(root: &Path, study: &Study, precision: FloatPrecision) -> Result<Self> {
        let layout = FieldLayout::new(study, precision)?;
        fs::create_dir(root)?;
        for array in &layout.arrays {
            fs::create_dir(root.join(array.directory))?;
        }
        Ok(Self {
            root: root.into(),
            layout,
            frames: 0,
            incomplete_frame: false,
            threads: study.threads() as usize,
        })
    }

    /// `level` holds the water level of each divided cell and NaN elsewhere, for a study that
    /// stores it.
    pub(crate) fn append(&mut self, frame: FieldFrame<'_>, level: Option<&[f64]>) -> Result<()> {
        let expected_time = self
            .layout
            .elapsed_s(self.frames)
            .ok_or_else(|| Error::invalid("all scheduled field frames are already stored"))?;
        if expected_time != frame.elapsed_s {
            return Err(Error::invalid(format!(
                "field frame {} has time {} s; expected {expected_time} s",
                self.frames, frame.elapsed_s
            )));
        }
        if frame.values.len() + usize::from(level.is_some()) != self.layout.arrays.len() {
            return Err(Error::invalid(
                "a frame must supply every declared field once",
            ));
        }
        let mut values = Vec::with_capacity(frame.values.len());
        for array in &self.layout.arrays {
            let given = match array.name {
                Some(wanted) => (frame.values.iter())
                    .find_map(|&(name, values)| (name == wanted).then_some(values)),
                None => level,
            };
            let Some(values_for_array) = given else {
                return Err(Error::invalid(format!(
                    "frame is missing field {}",
                    array.directory
                )));
            };
            if values_for_array.len() != array.cell_count() {
                return Err(Error::invalid(format!(
                    "field {} requires {} values; received {}",
                    array.directory,
                    array.cell_count(),
                    values_for_array.len(),
                )));
            }
            chunks::validate(
                values_for_array,
                self.layout.precision,
                array.directory,
                array.name.is_none(),
            )?;
            values.push(values_for_array);
        }

        self.incomplete_frame = true;
        let jobs: Vec<_> = self.layout.arrays.iter().zip(values).collect();
        for_each(self.threads, &jobs, |(array, values)| {
            let path = self.root.join(array.chunk_path(self.frames));
            chunks::write(&path, values, self.layout.precision)
        })?;
        self.incomplete_frame = false;
        self.frames += 1;
        Ok(())
    }

    pub(crate) fn finish(self, complete: bool) -> Result<()> {
        if self.incomplete_frame {
            return Err(Error::invalid("a field frame write did not finish"));
        }
        self.layout.check_frame_count(self.frames, complete)?;
        fs::write(
            self.root.join(METADATA),
            serde_json::to_vec_pretty(&self.layout.group_metadata(self.frames))?,
        )?;
        for array in &self.layout.arrays {
            let path = self.root.join(array.directory).join(METADATA);
            fs::write(
                path,
                serde_json::to_vec_pretty(&array.metadata(self.frames, self.layout.precision))?,
            )?;
        }
        Ok(())
    }

    pub(crate) fn copy_prefix(&mut self, source: &FieldReader) -> Result<()> {
        self.layout.check_frame_count(source.frames, false)?;
        for index in 0..source.frames {
            for_each(self.threads, &self.layout.arrays, |array| {
                let (compressed, _) = source.read_chunk(array, index)?;
                let destination = self.root.join(array.chunk_path(index));
                fs::create_dir_all(destination.parent().expect("chunk has a parent"))?;
                fs::write(destination, compressed)?;
                Ok(())
            })?;
        }
        self.frames = source.frames;
        Ok(())
    }
}

/// Checked access to the field arrays of an open run archive.
#[derive(Debug)]
pub struct FieldReader {
    root: PathBuf,
    layout: FieldLayout,
    frames: usize,
    chunks: BTreeMap<PathBuf, (u64, Sha256)>,
}

impl FieldReader {
    pub(crate) fn open(
        root: &Path,
        study: &Study,
        precision: FloatPrecision,
        complete: bool,
        artefacts: &[RunArtefact],
        metadata_limit: Option<u64>,
    ) -> Result<Self> {
        let mut layout = FieldLayout::new(study, precision)?;
        if !root.join(DIVIDED_LEVEL).exists() {
            // Archives written before this array existed are still read.
            layout.arrays.retain(|array| array.name.is_some());
        }
        let frames = layout.verify(root, complete, metadata_limit)?;
        let mut chunks = BTreeMap::new();
        for artefact in artefacts {
            if artefact.kind == ArtefactKind::Field
                && let Ok(path) = Path::new(artefact.path.as_str()).strip_prefix(FIELDS)
                && !path.ends_with(METADATA)
            {
                chunks.insert(
                    path.into(),
                    (artefact.size_bytes.get(), artefact.sha256.clone()),
                );
            }
        }
        if chunks.len() != frames * layout.arrays.len() {
            return Err(Error::invalid(
                "field chunk inventory does not match the layout",
            ));
        }
        Ok(Self {
            root: root.into(),
            layout,
            frames,
            chunks,
        })
    }

    pub(crate) fn relocate(&mut self, root: PathBuf) {
        self.root = root;
    }

    /// Number of stored output instants.
    pub fn frame_count(&self) -> usize {
        self.frames
    }

    /// Elapsed whole seconds at a stored output instant.
    pub fn elapsed_s(&self, index: usize) -> Option<u32> {
        if index >= self.frames {
            return None;
        }
        self.layout.elapsed_s(index)
    }

    /// Read one field at a stored output instant, checking its compressed bytes against
    /// the manifest. Float32 values are widened to float64 exactly.
    pub fn read_frame(&self, field: FieldName, index: usize) -> Result<Vec<f64>> {
        self.read_array(Some(field), index)?
            .ok_or_else(|| Error::invalid(format!("field {field:?} is not in this run")))
    }

    /// Water level of each divided study cell, NaN where a cell is whole or has no wet fine cell.
    /// None without fine zones, or in an archive written before this level was stored.
    pub fn read_divided_level(&self, index: usize) -> Result<Option<Vec<f64>>> {
        self.read_array(None, index)
    }

    fn read_array(&self, name: Option<FieldName>, index: usize) -> Result<Option<Vec<f64>>> {
        if index >= self.frames {
            return Err(Error::invalid(format!(
                "field frame {index} is out of range"
            )));
        }
        let array = self.layout.arrays.iter().find(|array| array.name == name);
        array
            .map(|array| Ok(self.read_chunk(array, index)?.1))
            .transpose()
    }

    fn read_chunk(&self, array: &ArrayLayout, index: usize) -> Result<(Vec<u8>, Vec<f64>)> {
        let relative = array.chunk_path(index);
        let path = self.root.join(&relative);
        let (size, digest) = self.chunks.get(&relative).ok_or_else(|| {
            Error::invalid(format!(
                "field chunk {} is absent from the inventory",
                path.display()
            ))
        })?;
        inventory::check_file_under(self.root.parent().unwrap_or(&self.root), &path)?;
        let compressed = chunks::read(&path, *size, digest)?;
        let values = chunks::decode(
            &path,
            &compressed,
            array.cell_count(),
            self.layout.precision,
            array.name.is_none(),
        )?;
        Ok((compressed, values))
    }
}

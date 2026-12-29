//! Restricted Zarr v3 storage for the fields declared by a resolved study.

mod chunks;
mod layout;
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
use layout::{FieldLayout, METADATA};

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
        })
    }

    pub(crate) fn append(&mut self, frame: FieldFrame<'_>) -> Result<()> {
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
        if frame.values.len() != self.layout.arrays.len() {
            return Err(Error::invalid(
                "a frame must supply every declared field once",
            ));
        }
        let mut values = Vec::with_capacity(frame.values.len());
        for array in &self.layout.arrays {
            let Some((_, values_for_array)) = frame
                .values
                .iter()
                .find(|(name, _)| *name == array.field.name)
            else {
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
            chunks::validate(values_for_array, self.layout.precision, array.directory)?;
            values.push(*values_for_array);
        }

        self.incomplete_frame = true;
        for (array, values_for_array) in self.layout.arrays.iter().zip(values) {
            let path = self.root.join(array.chunk_path(self.frames));
            chunks::write(&path, values_for_array, self.layout.precision)?;
        }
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
    ) -> Result<Self> {
        let layout = FieldLayout::new(study, precision)?;
        let frames = layout.verify(root, complete)?;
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
        if index >= self.frames {
            return Err(Error::invalid(format!(
                "field frame {index} is out of range"
            )));
        }
        let array = self
            .layout
            .arrays
            .iter()
            .find(|array| array.field.name == field)
            .ok_or_else(|| Error::invalid(format!("field {field:?} is not in this run")))?;
        let relative = array.chunk_path(index);
        let path = self.root.join(&relative);
        let (size, digest) = self.chunks.get(&relative).ok_or_else(|| {
            Error::invalid(format!(
                "field chunk {} is absent from the inventory",
                path.display()
            ))
        })?;
        inventory::check_file_under(self.root.parent().unwrap_or(&self.root), &path)?;
        chunks::read(
            &path,
            *size,
            digest,
            array.cell_count(),
            self.layout.precision,
        )
    }
}

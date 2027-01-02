use hydroflow_model::{
    contract::Finite,
    study::{FieldDimensions, FieldName, Grid, Study, StudyPoint},
};
use hydroflow_store::FieldReader;

use super::section::Sampling;
use crate::Result;

pub(in crate::export) struct Frame(Vec<(FieldName, Vec<f64>)>);

impl Frame {
    pub(in crate::export) fn read(
        study: &Study,
        reader: &FieldReader,
        index: usize,
        select: impl Fn(FieldName) -> bool,
    ) -> Result<Self> {
        let mut frame = Vec::new();
        for field in &study.outputs.fields {
            if matches!(field.dimensions, FieldDimensions::HorizontalGrid { .. })
                && select(field.name)
            {
                frame.push((field.name, reader.read_frame(field.name, index)?));
            }
        }
        Ok(Self(frame))
    }

    pub(super) fn fields(&self) -> &[(FieldName, Vec<f64>)] {
        &self.0
    }

    pub(in crate::export) fn values(&self, name: FieldName) -> Option<&[f64]> {
        self.0
            .iter()
            .find_map(|(field, values)| (*field == name).then_some(values.as_slice()))
    }

    pub(in crate::export) fn discharge(&self, sampling: &Sampling) -> Option<Finite> {
        let depth = self.values(FieldName::Depth)?;
        let east = self.values(FieldName::VelocityEast)?;
        let north = self.values(FieldName::VelocityNorth)?;
        Finite::new(sampling.discharge(depth, east, north)).ok()
    }
}

pub(in crate::export) fn cell_index(grid: &Grid, point: StudyPoint) -> Option<(u32, u32, usize)> {
    let (row, column) = grid.cell_at(point)?;
    let index = row as usize * grid.columns.get() as usize + column as usize;
    Some((row, column, index))
}

pub(in crate::export) fn speed(east: f64, north: f64) -> Option<Finite> {
    Finite::new(libm::hypot(east, north)).ok()
}

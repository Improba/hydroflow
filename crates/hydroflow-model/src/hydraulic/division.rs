//! Starting cells divided into finer ones, as the solver receives them.

use super::{HydraulicStudy, Scheme};
use crate::contract::ContractError;

/// Levels of the starting cells, and the ground and water of every cell after division.
///
/// Fine cells follow their starting cell in the order of the grid, then go from south to north
/// and from west to east within it. The study's own arrays hold the means of the initial water.
#[derive(Clone, Debug, PartialEq)]
pub struct Division {
    /// Times each starting cell is divided in four, or in two along a single row or column.
    pub levels: Vec<u32>,
    pub bed: Vec<f64>,
    pub h: Vec<f64>,
    pub qx: Vec<f64>,
    pub qy: Vec<f64>,
}

/// Parts of a starting cell along each axis.
pub fn parts([nx, ny]: [usize; 2], level: u32) -> [usize; 2] {
    [nx, ny].map(|count| if count == 1 { 1 } else { 1 << level })
}

impl Division {
    /// First fine cell of each starting cell, then their total number.
    pub fn starts(&self, count: [usize; 2]) -> Vec<usize> {
        let mut total = 0;
        let mut starts = Vec::with_capacity(self.levels.len() + 1);
        starts.push(0);
        for &level in &self.levels {
            let [x, y] = parts(count, level);
            total += x * y;
            starts.push(total);
        }
        starts
    }

    pub(super) fn validate(&self, study: &HydraulicStudy) -> Result<(), ContractError> {
        let refuse = |why: &str| Err(ContractError::new(format!("fine zones {why}")));
        if !matches!(study.scheme, Some(Scheme::Staggered {})) {
            return refuse("need numerics.scheme staggered");
        }
        if !study.structures.is_empty() {
            return refuse("do not support structures yet. Remove one or the other");
        }
        if study.nx * study.ny == 1 {
            return refuse("need a grid of more than one cell");
        }
        let cells = self.levels.len();
        let total = *self.starts([study.nx, study.ny]).last().expect("a total");
        let lengths = [&self.bed, &self.h, &self.qx, &self.qy].map(Vec::len);
        if cells != study.nx * study.ny || lengths != [total; 4] {
            return refuse("have arrays that differ from the grid");
        }
        let all = [&self.bed, &self.h, &self.qx, &self.qy];
        if all.into_iter().flatten().any(|v| !v.is_finite()) || self.h.iter().any(|h| *h < 0.0) {
            return refuse("need finite values and nonnegative depths");
        }
        Ok(())
    }
}

/// Mean over the fine cells of a starting cell, all of one size. One cell keeps its value.
pub fn mean(values: &[f64]) -> f64 {
    match values {
        [value] => *value,
        _ => values.iter().sum::<f64>() / values.len() as f64,
    }
}

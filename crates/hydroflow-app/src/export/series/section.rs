use hydroflow_model::study::{Grid, GridAxis, StudyPoint};

use crate::{Error, Result};

pub(crate) struct Sampling {
    axes: [AxisWalk; 2],
    columns: usize,
    length: f64,
    normal: [f64; 2],
}

impl Sampling {
    pub(crate) fn new(grid: &Grid, start: StudyPoint, end: StudyPoint) -> Result<Self> {
        let (easting, northing) = grid.storage_axes()?;
        let axes = [
            AxisWalk::new(easting, start.easting_m.get(), end.easting_m.get())?,
            AxisWalk::new(northing, start.northing_m.get(), end.northing_m.get())?,
        ];
        let [dx, dy] = axes.map(|axis| axis.delta);
        let length = libm::hypot(dx, dy);
        if length == 0.0 || !length.is_finite() {
            return Err(Error::invalid("section must have a finite positive length"));
        }
        Ok(Self {
            axes,
            columns: grid.columns.get() as usize,
            length,
            normal: [-dy / length, dx / length],
        })
    }

    pub(in crate::export) fn length(&self) -> f64 {
        self.length
    }

    /// Whether a part of the section reads a cell of this mask, which may be empty.
    pub(crate) fn meets(&self, mask: &[bool]) -> bool {
        let mut met = false;
        if !mask.is_empty() {
            self.visit_spans(|span| met |= mask[span.index]);
        }
        met
    }

    pub(in crate::export) fn visit_spans(&self, mut visit: impl FnMut(Span)) {
        // Merge the two ordered streams of grid-edge crossings. The same
        // parameter on both axes advances across a corner without an extra span.
        let mut axes = self.axes;
        let mut previous = 0.0;
        loop {
            let cuts = axes.map(AxisWalk::next_crossing);
            let edge = cuts[0].min(cuts[1]);
            if edge > previous {
                let [column, row] = axes.map(|axis| axis.cell);
                visit(Span {
                    row,
                    column,
                    index: row as usize * self.columns + column as usize,
                    start_m: previous * self.length,
                    end_m: edge * self.length,
                    length_m: (edge - previous) * self.length,
                });
            }
            if edge == 1.0 {
                return;
            }
            for (axis, cut) in axes.iter_mut().zip(cuts) {
                if cut == edge {
                    axis.advance();
                }
            }
            previous = edge;
        }
    }

    pub(in crate::export) fn discharge(&self, depth: &[f64], east: &[f64], north: &[f64]) -> f64 {
        let mut sum = 0.0_f64;
        let mut correction = 0.0;
        self.visit_spans(|span| {
            let index = span.index;
            let normal_speed = self.normal[0] * east[index] + self.normal[1] * north[index];
            let term = depth[index] * normal_speed * span.length_m;
            let next = sum + term;
            // Keep contributions from small spans when other flows cancel.
            correction += if sum.abs() >= term.abs() {
                (sum - next) + term
            } else {
                (term - next) + sum
            };
            sum = next;
        });
        sum + correction
    }
}

pub(in crate::export) struct Span {
    pub row: u32,
    pub column: u32,
    pub index: usize,
    pub start_m: f64,
    pub end_m: f64,
    length_m: f64,
}

#[derive(Clone, Copy)]
struct AxisWalk {
    axis: GridAxis,
    start: f64,
    delta: f64,
    forward: bool,
    cell: u32,
    end_cell: u32,
}

impl AxisWalk {
    fn new(axis: GridAxis, start: f64, end: f64) -> Result<Self> {
        let outside = || Error::invalid("section falls outside the verified grid");
        let delta = end - start;
        let forward = delta.signum() == axis.increment_m().signum();
        let start_cell = axis.cell_at(start).ok_or_else(outside)?;
        let end_cell = axis.cell_at(end).ok_or_else(outside)?;
        let mut cell = start_cell;
        if delta != 0.0 && !forward && cell > 0 && start == axis.edge(cell) {
            // Moving away from an interior edge can enter the preceding cell
            // immediately. The containing-cell convention still holds along an edge.
            cell -= 1;
        }
        Ok(Self {
            axis,
            start,
            delta,
            forward,
            cell,
            end_cell,
        })
    }

    fn next_crossing(self) -> f64 {
        if self.cell == self.end_cell {
            return 1.0;
        }
        let edge = self.axis.edge(self.cell + u32::from(self.forward));
        ((edge - self.start) / self.delta).clamp(0.0, 1.0)
    }

    fn advance(&mut self) {
        if self.forward {
            self.cell += 1;
        } else {
            self.cell -= 1;
        }
    }
}

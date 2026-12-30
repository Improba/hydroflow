use hydroflow_model::study::{Grid, GridAxis, Section};

use crate::{Error, Result};

pub(super) struct Sampling {
    axes: [AxisWalk; 2],
    columns: usize,
    length: f64,
    normal: [f64; 2],
}

impl Sampling {
    pub(super) fn new(grid: &Grid, section: &Section) -> Result<Self> {
        let (easting, northing) = grid.storage_axes()?;
        let axes = [
            AxisWalk::new(
                easting,
                section.start.easting_m.get(),
                section.end.easting_m.get(),
            )?,
            AxisWalk::new(
                northing,
                section.start.northing_m.get(),
                section.end.northing_m.get(),
            )?,
        ];
        let [dx, dy] = axes.map(|axis| axis.delta);
        let length = dx.hypot(dy);
        Ok(Self {
            axes,
            columns: grid.columns.get() as usize,
            length,
            normal: [-dy / length, dx / length],
        })
    }

    pub(super) fn discharge(&self, depth: &[f64], east: &[f64], north: &[f64]) -> f64 {
        // Merge the two ordered streams of grid-edge crossings. The same
        // parameter on both axes advances across a corner without an extra span.
        let mut axes = self.axes;
        let mut previous = 0.0;
        let mut sum = 0.0;
        let mut correction = 0.0;
        loop {
            let cuts = axes.map(AxisWalk::next_crossing);
            let edge = cuts[0].min(cuts[1]);
            if edge > previous {
                let index = axes[1].cell as usize * self.columns + axes[0].cell as usize;
                let normal_speed = self.normal[0] * east[index] + self.normal[1] * north[index];
                let term = depth[index] * normal_speed * ((edge - previous) * self.length);
                let next = sum + term;
                // Keep contributions from small spans when other flows cancel.
                correction += if sum.abs() >= term.abs() {
                    (sum - next) + term
                } else {
                    (term - next) + sum
                };
                sum = next;
            }
            if edge == 1.0 {
                return sum + correction;
            }
            for (axis, cut) in axes.iter_mut().zip(cuts) {
                if cut == edge {
                    axis.advance();
                }
            }
            previous = edge;
        }
    }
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

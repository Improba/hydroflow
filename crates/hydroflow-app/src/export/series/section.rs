use hydroflow_model::study::{Grid, GridAxis, Section};

use crate::{Error, Result};

pub(super) struct Sampling {
    normal: [f64; 2],
    spans: Vec<(usize, f64)>,
}

impl Sampling {
    pub(super) fn new(grid: &Grid, section: &Section) -> Result<Self> {
        let (easting, northing) = grid.storage_axes()?;
        let start = [
            section.start.easting_m.get(),
            section.start.northing_m.get(),
        ];
        let end = [section.end.easting_m.get(), section.end.northing_m.get()];
        let delta = [end[0] - start[0], end[1] - start[1]];
        let length = delta[0].hypot(delta[1]);
        let normal = [-delta[1] / length, delta[0] / length];
        let mut cuts = Vec::new();
        let mut cells = [0; 2];
        let mut steps = [0; 2];
        for (dimension, axis) in [easting, northing].into_iter().enumerate() {
            (cells[dimension], steps[dimension]) =
                split(axis, start[dimension], end[dimension], dimension, &mut cuts)?;
        }
        cuts.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let columns = grid.columns.get() as usize;
        let mut previous = 0.0;
        let mut spans = Vec::with_capacity(cuts.len() + 1);
        for (t, dimension) in cuts {
            if t > previous {
                let index = cells[1] as usize * columns + cells[0] as usize;
                spans.push((index, (t - previous) * length));
            }
            cells[dimension] += steps[dimension];
            previous = t;
        }
        let index = cells[1] as usize * columns + cells[0] as usize;
        spans.push((index, (1.0 - previous) * length));
        Ok(Self { normal, spans })
    }

    pub(super) fn discharge(&self, depth: &[f64], east: &[f64], north: &[f64]) -> f64 {
        // Integrate the archived cell-centred discharge across each intersected span.
        self.spans
            .iter()
            .map(|&(index, length)| {
                let normal_speed = self.normal[0] * east[index] + self.normal[1] * north[index];
                depth[index] * normal_speed * length
            })
            .sum()
    }
}

fn split(
    axis: GridAxis,
    start: f64,
    end: f64,
    dimension: usize,
    cuts: &mut Vec<(f64, usize)>,
) -> Result<(i64, i64)> {
    let outside = || Error::invalid("section falls outside the verified grid");
    let start_cell = axis.cell_at(start).ok_or_else(outside)?;
    let end_cell = axis.cell_at(end).ok_or_else(outside)?;
    let delta = end - start;
    if delta == 0.0 {
        return Ok((i64::from(start_cell), 0));
    }
    let step = if delta.signum() == axis.increment_m().signum() {
        1
    } else {
        -1
    };
    for edge in (start_cell.min(end_cell) + 1)..=start_cell.max(end_cell) {
        let t = (axis.edge(edge) - start) / delta;
        if t > 0.0 && t < 1.0 {
            cuts.push((t, dimension));
        }
    }
    // A section that starts on an interior edge and immediately enters the
    // preceding cell crosses that edge at zero length.
    let starts_on_edge = start_cell > 0 && start == axis.edge(start_cell);
    let initial = i64::from(start_cell) - i64::from(starts_on_edge && step < 0);
    Ok((initial, step))
}

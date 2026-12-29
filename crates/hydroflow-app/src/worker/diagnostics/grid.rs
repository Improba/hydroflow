use crate::{Error, Result};
use hydroflow_model::hydraulic::{Boundary, HydraulicStudy};
use serde::{Deserialize, Serialize};

#[derive(Default)]
struct Sum {
    total: f64,
    correction: f64,
}

impl Sum {
    fn add(&mut self, v: f64) {
        let next = self.total + v;
        self.correction += if self.total.abs() >= v.abs() {
            (self.total - next) + v
        } else {
            (v - next) + self.total
        };
        self.total = next;
    }

    fn merge(&mut self, block: Self) {
        self.add(block.total);
        self.add(block.correction);
    }

    fn value(self) -> f64 {
        self.total + self.correction
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Maps {
    pub max_bed_step_ratio: Vec<f64>,
    pub max_froude: Vec<f64>,
}

impl Maps {
    pub fn empty(cells: usize) -> Self {
        Self {
            max_bed_step_ratio: vec![0.0; cells],
            max_froude: vec![0.0; cells],
        }
    }

    pub fn covers(&self, maps: &Self) -> bool {
        let covers = |a: &[f64], b: &[f64]| {
            a.len() == b.len() && a.iter().zip(b).all(|(&x, &y)| x.is_finite() && x >= y)
        };
        covers(&self.max_bed_step_ratio, &maps.max_bed_step_ratio)
            && covers(&self.max_froude, &maps.max_froude)
    }

    pub fn observe(
        &mut self,
        study: &HydraulicStudy,
        bed_steps: &[f64],
        h: &[f64],
        qx: &[f64],
        qy: &[f64],
    ) -> Result<State> {
        if [h.len(), qx.len(), qy.len()]
            .iter()
            .any(|&count| count != bed_steps.len())
        {
            return Err(Error::invalid("diagnostic state and grid sizes differ"));
        }
        let mut total = Sum::default();
        let mut affected = Sum::default();
        let mut min_depth = f64::MAX;
        for (block, depths) in h.chunks(256).enumerate() {
            let mut local = Sum::default();
            let mut flagged = Sum::default();
            for (offset, &depth) in depths.iter().enumerate() {
                let i = block * 256 + offset;
                if !depth.is_finite() || depth < 0.0 || !qx[i].is_finite() || !qy[i].is_finite() {
                    return Err(Error::invalid(format!(
                        "invalid diagnostic state at cell {i}"
                    )));
                }
                min_depth = min_depth.min(depth);
                local.add(depth);
                if depth > study.dry_depth {
                    let ratio = bed_steps[i] / depth;
                    let speed = (qx[i] / depth).hypot(qy[i] / depth);
                    let wave_speed = study.gravity.sqrt() * depth.sqrt();
                    let froude = speed / wave_speed;
                    if !ratio.is_finite() || !froude.is_finite() {
                        return Err(Error::invalid(format!(
                            "unrepresentable wet-cell diagnostic at cell {i}"
                        )));
                    }
                    self.max_bed_step_ratio[i] = self.max_bed_step_ratio[i].max(ratio);
                    self.max_froude[i] = self.max_froude[i].max(froude);
                    if ratio > 1.0 {
                        flagged.add(depth);
                    }
                }
            }
            total.merge(local);
            affected.merge(flagged);
        }
        let total = total.value();
        let volume = total * study.dx * study.dy;
        if !volume.is_finite() || (total > 0.0 && volume == 0.0) {
            return Err(Error::invalid("unrepresentable diagnostic volume"));
        }
        Ok(State {
            volume,
            min_depth,
            affected: if total > 0.0 {
                affected.value() / total
            } else {
                0.0
            },
        })
    }
}

pub(super) struct State {
    pub volume: f64,
    pub min_depth: f64,
    pub affected: f64,
}

/// Face neighbours include the opposite cell and bed shift at periodic seams.
pub(super) fn bed_steps(study: &HydraulicStudy) -> Vec<f64> {
    let boundaries = study.boundaries.clone().unwrap_or_default();
    let mut steps = vec![0.0_f64; study.bed.len()];
    for i in 0..steps.len() {
        for (pos, len, stride, side) in [
            (i % study.nx, study.nx, 1, &boundaries.east),
            (i / study.nx, study.ny, study.nx, &boundaries.north),
        ] {
            let (j, shift) = if pos + 1 < len {
                (i + stride, 0.0)
            } else if let Boundary::Periodic { bed_offset_m } = side {
                (i - pos * stride, *bed_offset_m)
            } else {
                continue;
            };
            let jump = ((study.bed[j] - study.bed[i]) + shift).abs();
            steps[i] = steps[i].max(jump);
            steps[j] = steps[j].max(jump);
        }
    }
    steps
}

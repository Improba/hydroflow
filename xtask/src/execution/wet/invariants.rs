//! Invariants defined over every accepted state in the frozen cases.

use super::{Frame, MetricValue, cases};
use crate::model::Case;
use hydroflow_model::hydraulic::HydraulicStudy;
use serde::Serialize;

pub(super) struct IslandStats {
    negative_depth: f64,
    dry_depth: f64,
}

pub(super) enum AllSteps {
    Lake {
        stage: f64,
        surface: f64,
        discharge: f64,
        island: Option<IslandStats>,
    },
    Symmetry {
        transpose: f64,
        mirror_x: f64,
        mirror_y: f64,
    },
    Positivity {
        negative_depth: f64,
    },
    Building(cases::Building),
    None,
}

impl AllSteps {
    pub(super) fn new(case: &Case) -> Result<Self, String> {
        match case.id.as_str() {
            cases::LAKE | cases::LAKE_ISLAND => {
                let stage = case
                    .setup
                    .as_ref()
                    .and_then(|table| table.get("initial_surface_m"))
                    .and_then(toml::Value::as_float)
                    .filter(|value| value.is_finite())
                    .ok_or("missing or nonfinite initial_surface_m")?;
                Ok(Self::Lake {
                    stage,
                    surface: 0.0,
                    discharge: 0.0,
                    island: (case.id == cases::LAKE_ISLAND).then_some(IslandStats {
                        negative_depth: 0.0,
                        dry_depth: 0.0,
                    }),
                })
            }
            cases::DISK => Ok(Self::Symmetry {
                transpose: 0.0,
                mirror_x: 0.0,
                mirror_y: 0.0,
            }),
            cases::A06_INVARIANTS => Ok(Self::Positivity {
                negative_depth: 0.0,
            }),
            cases::L09 => {
                let setup = cases::Setup(case.setup.as_ref().ok_or("missing building setup")?);
                cases::Building::new(&setup).map(Self::Building)
            }
            _ => Ok(Self::None),
        }
    }

    pub(super) fn observe(&mut self, study: &HydraulicStudy, step: u64, frame: &Frame) {
        match self {
            Self::Lake {
                stage,
                surface,
                discharge,
                island,
            } => {
                for (cell, (depth, bed)) in frame.h.iter().zip(&study.bed).enumerate() {
                    if let Some(stats) = island {
                        stats.negative_depth = stats.negative_depth.max(-depth);
                        if study.h[cell] == 0.0 {
                            stats.dry_depth = stats.dry_depth.max(*depth);
                            continue;
                        }
                    }
                    *surface = surface.max((depth + bed - *stage).abs());
                }
                for (qx, qy) in frame.qx.iter().zip(&frame.qy) {
                    *discharge = discharge.max(libm::hypot(*qx, *qy));
                }
            }
            Self::Symmetry {
                transpose,
                mirror_x,
                mirror_y,
            } => {
                let n = study.nx;
                for j in 0..n {
                    for i in 0..n {
                        let h = frame.h[j * n + i];
                        *transpose = transpose.max((h - frame.h[i * n + j]).abs());
                        *mirror_x = mirror_x.max((h - frame.h[j * n + (n - 1 - i)]).abs());
                        *mirror_y = mirror_y.max((h - frame.h[(n - 1 - j) * n + i]).abs());
                    }
                }
            }
            Self::Positivity { negative_depth } => {
                for &depth in &frame.h {
                    *negative_depth = negative_depth.max(-depth);
                }
            }
            Self::Building(building) => building.observe(step, frame),
            Self::None => (),
        }
    }

    pub(super) fn metrics(self) -> Vec<MetricValue> {
        let metric = MetricValue::scalar;
        match self {
            Self::Lake {
                surface,
                discharge,
                island,
                ..
            } => {
                let mut metrics = vec![
                    metric("max-surface-deviation", surface),
                    metric("max-discharge", discharge),
                ];
                if let Some(stats) = island {
                    metrics.extend([
                        metric("min-depth", stats.negative_depth),
                        metric("max-depth-initially-dry", stats.dry_depth),
                    ]);
                }
                metrics
            }
            Self::Symmetry {
                transpose,
                mirror_x,
                mirror_y,
            } => vec![
                metric("asymmetry-transpose", transpose),
                metric("asymmetry-mirror-x", mirror_x),
                metric("asymmetry-mirror-y", mirror_y),
            ],
            Self::Positivity { negative_depth } => vec![metric("min-depth", negative_depth)],
            Self::Building(building) => building.metrics(),
            Self::None => Vec::new(),
        }
    }
}

#[derive(Clone, Serialize)]
struct Sample {
    step: u64,
    elapsed_s: f64,
}

#[derive(Clone, Serialize)]
pub(super) struct WettingProbe {
    #[serde(skip)]
    cell: usize,
    ix: usize,
    iy: usize,
    distance_m: f64,
    dry_depth_m: f64,
    sampling: &'static str,
    first_wetting: Option<Sample>,
    peak_depth_m: f64,
    peak: Sample,
}

impl WettingProbe {
    pub(super) fn for_case(id: &str, study: &HydraulicStudy) -> Result<Vec<Self>, String> {
        if !matches!(id, cases::A06 | cases::A06_INVARIANTS) {
            return Ok(Vec::new());
        }
        let (along_x, spacing) = match (study.nx, study.ny) {
            (400, 4) => (true, study.dx),
            (4, 400) => (false, study.dy),
            _ => return Err("A06 wetting probe requires the registered strip geometry".into()),
        };
        [(300, 7.5125), (240, 6.0125)]
            .into_iter()
            .map(|(index, distance_m)| {
                if (index as f64 + 0.5) * spacing != distance_m {
                    return Err("A06 wetting probe differs from its reference distance".into());
                }
                let (ix, iy) = if along_x { (index, 0) } else { (0, index) };
                Ok(Self {
                    cell: iy * study.nx + ix,
                    ix,
                    iy,
                    distance_m,
                    dry_depth_m: study.dry_depth,
                    sampling: "initialization-and-every-accepted-update",
                    first_wetting: None,
                    peak_depth_m: f64::NEG_INFINITY,
                    peak: Sample {
                        step: 0,
                        elapsed_s: 0.0,
                    },
                })
            })
            .collect()
    }

    pub(super) fn observe(&mut self, step: u64, elapsed_s: f64, frame: &Frame) {
        let depth = frame.h[self.cell];
        if depth > self.dry_depth_m && self.first_wetting.is_none() {
            self.first_wetting = Some(Sample { step, elapsed_s });
        }
        if depth > self.peak_depth_m {
            self.peak_depth_m = depth;
            self.peak = Sample { step, elapsed_s };
        }
    }
}

#[cfg(test)]
mod tests;

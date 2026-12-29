//! Invariants defined over every accepted state in the frozen cases.

use super::{Frame, MetricValue};
use crate::model::Case;
use hydroflow_model::hydraulic::HydraulicStudy;

pub(super) enum AllSteps {
    Lake {
        stage: f64,
        surface: f64,
        discharge: f64,
    },
    Symmetry {
        transpose: f64,
        mirror_x: f64,
        mirror_y: f64,
    },
    None,
}

impl AllSteps {
    pub(super) fn new(case: &Case) -> Result<Self, String> {
        match case.id.as_str() {
            "a01-lac-au-repos-immerge" => {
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
                })
            }
            "a04-symetries" => Ok(Self::Symmetry {
                transpose: 0.0,
                mirror_x: 0.0,
                mirror_y: 0.0,
            }),
            _ => Ok(Self::None),
        }
    }

    pub(super) fn observe(&mut self, study: &HydraulicStudy, frame: &Frame) {
        match self {
            Self::Lake {
                stage,
                surface,
                discharge,
            } => {
                for (depth, bed) in frame.h.iter().zip(&study.bed) {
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
            Self::None => (),
        }
    }

    pub(super) fn metrics(self) -> Vec<MetricValue> {
        let metric = |name: &str, value| MetricValue {
            name: name.into(),
            value,
            ..MetricValue::default()
        };
        match self {
            Self::Lake {
                surface, discharge, ..
            } => vec![
                metric("max-surface-deviation", surface),
                metric("max-discharge", discharge),
            ],
            Self::Symmetry {
                transpose,
                mirror_x,
                mirror_y,
            } => vec![
                metric("asymmetry-transpose", transpose),
                metric("asymmetry-mirror-x", mirror_x),
                metric("asymmetry-mirror-y", mirror_y),
            ],
            Self::None => Vec::new(),
        }
    }
}

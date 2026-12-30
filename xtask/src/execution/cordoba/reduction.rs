//! Binary64 reductions over the full grid for stationarity and the first row for stage.

use super::{Experiment, Frame, GRAVITY, HydraulicStudy, NX, NY, RELATIVE_CHANGE, compensated_sum};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Changes {
    pub(super) relative_depth_l1: f64,
    pub(super) relative_discharge_l1: f64,
}

impl Changes {
    pub(super) fn between(previous: &HydraulicStudy, next: &Frame) -> Result<Self, String> {
        if [next.h.len(), next.qx.len(), next.qy.len()] != [NX * NY; 3] {
            return Err("incomplete M01 final state".into());
        }
        for (i, &depth) in next.h.iter().enumerate() {
            if depth < 0.0
                || (depth <= previous.dry_depth && (next.qx[i] != 0.0 || next.qy[i] != 0.0))
            {
                return Err(format!("invalid M01 depth or dry momentum at cell {i}"));
            }
            if !(depth + previous.bed[i]).is_finite() {
                return Err(format!("invalid M01 stage at cell {i}"));
            }
        }
        let relative = |before: &[f64], after: &[f64], other: &[f64], updated: &[f64]| {
            let prior = before.iter().chain(other);
            let denominator = compensated_sum(prior.clone().map(|v| v.abs()));
            let numerator = compensated_sum(
                prior
                    .zip(after.iter().chain(updated))
                    .map(|(a, b)| (b - a).abs()),
            );
            let ratio = numerator / denominator;
            if denominator > 0.0 && denominator.is_finite() && ratio.is_finite() {
                Ok(ratio)
            } else {
                Err("undefined M01 relative L1 change".to_owned())
            }
        };
        Ok(Self {
            relative_depth_l1: relative(&previous.h, &next.h, &[], &[])?,
            relative_discharge_l1: relative(&previous.qx, &next.qx, &previous.qy, &next.qy)?,
        })
    }

    pub(super) fn streak(&self, previous: usize) -> usize {
        if self.relative_depth_l1 < RELATIVE_CHANGE && self.relative_discharge_l1 < RELATIVE_CHANGE
        {
            previous + 1
        } else {
            0
        }
    }
}

#[derive(Serialize)]
pub(super) struct Profile {
    center_x_m: Vec<f64>,
    depth_m: Vec<f64>,
    stage_m: Vec<f64>,
    qx_m2_s: Vec<f64>,
    qy_m2_s: Vec<f64>,
    critical_depth_m: f64,
    // Intervals crossing the imposed-discharge critical depth, never scored.
    rising_critical_depth_intervals_m: Vec<[f64; 2]>,
}

impl Profile {
    fn interpolate(&self, x: f64) -> Result<f64, String> {
        let right = self.center_x_m.partition_point(|&center| center < x);
        if right >= NX || !x.is_finite() {
            return Err("station outside M01 grid".into());
        }
        if self.center_x_m[right] == x {
            return Ok(self.stage_m[right]);
        }
        let left = right.checked_sub(1).ok_or("station before M01 grid")?;
        let fraction =
            (x - self.center_x_m[left]) / (self.center_x_m[right] - self.center_x_m[left]);
        Ok(self.stage_m[left] + fraction * (self.stage_m[right] - self.stage_m[left]))
    }
}

#[derive(Serialize)]
pub(super) struct Score {
    pub(super) stations: Vec<Residual>,
    pub(super) mean_signed_error_m: f64,
    pub(super) mean_absolute_error_m: f64,
    pub(super) maximum_absolute_error_m: f64,
}

#[derive(Serialize)]
pub(super) struct Residual {
    workbook_row: usize,
    x_m: f64,
    observed_stage_m: f64,
    modeled_stage_m: f64,
    pub(super) model_minus_observed_m: f64,
}

impl Experiment {
    pub(super) fn profile(&self, study: &HydraulicStudy) -> Profile {
        let center_x_m: Vec<_> = (0..NX).map(|i| self.center(i)).collect();
        let depth_m = study.h[..NX].to_vec();
        let stage_m = depth_m.iter().zip(&study.bed).map(|(d, z)| d + z).collect();
        let critical_depth_m = libm::cbrt(self.q * self.q / GRAVITY);
        let rising_critical_depth_intervals_m = depth_m
            .windows(2)
            .enumerate()
            .filter(|(_, h)| h[0] < critical_depth_m && h[1] >= critical_depth_m)
            .map(|(i, _)| [center_x_m[i], center_x_m[i + 1]])
            .collect();
        Profile {
            center_x_m,
            depth_m,
            stage_m,
            qx_m2_s: study.qx[..NX].to_vec(),
            qy_m2_s: study.qy[..NX].to_vec(),
            critical_depth_m,
            rising_critical_depth_intervals_m,
        }
    }

    pub(super) fn score(&self, profile: &Profile) -> Result<Score, String> {
        self.check_stations()?;
        let mut stations = Vec::with_capacity(self.stations.len());
        for measurement in &self.stations {
            let modeled = profile.interpolate(measurement.x)?;
            let difference = modeled - measurement.stage;
            if !difference.is_finite() {
                return Err(format!("nonfinite M01 residual at row {}", measurement.row));
            }
            stations.push(Residual {
                workbook_row: measurement.row,
                x_m: measurement.x,
                observed_stage_m: measurement.stage,
                modeled_stage_m: modeled,
                model_minus_observed_m: difference,
            });
        }
        let signed = stations.iter().map(|s| s.model_minus_observed_m);
        let absolute = signed.clone().map(f64::abs);
        let mean_signed_error_m = compensated_sum(signed) / stations.len() as f64;
        let mean_absolute_error_m = compensated_sum(absolute.clone()) / stations.len() as f64;
        let maximum_absolute_error_m = absolute.fold(0.0, f64::max);
        if !mean_signed_error_m.is_finite() || !mean_absolute_error_m.is_finite() {
            return Err("invalid M01 run mean".into());
        }
        Ok(Score {
            stations,
            mean_signed_error_m,
            mean_absolute_error_m,
            maximum_absolute_error_m,
        })
    }
}

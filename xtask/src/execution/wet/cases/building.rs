//! L09 model of a raised, initially dry building footprint.

use super::{Setup, grid};
use crate::execution::wet::{Frame, MetricValue, StudyRun};
use hydroflow_model::hydraulic::Stop;
use std::ops::Range;

const INITIAL_VOLUME: f64 = 46.0;

pub(in crate::execution::wet) struct Building {
    nx: usize,
    ny: usize,
    dx: f64,
    x: Range<usize>,
    y: Range<usize>,
    floor: f64,
    roof: f64,
    depth: f64,
    discharge: f64,
    first_depth_increment: f64,
    volume_drift: f64,
    negative_depth: f64,
    roof_depth: f64,
    roof_discharge: f64,
    flank_error: f64,
}

impl Building {
    pub(in crate::execution::wet) fn new(setup: &Setup<'_>) -> Result<Self, String> {
        let nx = setup.count("cells_x")?;
        let ny = setup.count("cells_y")?;
        let dx = setup.number("cell_size_m")?;
        let x = cell_range(setup, "footprint_x_m", nx, dx)?;
        let y = cell_range(setup, "footprint_y_m", ny, dx)?;
        let floor = setup.number("floor_elevation_m")?;
        let roof = setup.number("roof_elevation_m")?;
        let depth = setup.number("initial_floor_depth_m")?;
        let [u, v] = pair(setup, "initial_floor_velocity_m_s")?;
        let roof_velocity = pair(setup, "initial_roof_velocity_m_s")?;
        let cells = nx
            .checked_mul(ny)
            .ok_or("building grid dimensions overflow")?;
        let roof_cells = x.len() * y.len();
        let cfl = setup.number("cfl")?;
        let gravity = setup.gravity()?;
        if setup.number("initial_roof_depth_m")? != 0.0
            || roof_velocity != [0.0; 2]
            || v != 0.0
            || u <= 0.0
            || depth <= setup.number("dry_depth_threshold_m")?
            || (cells - roof_cells) as f64 * depth * dx * dx != INITIAL_VOLUME
            || (roof - floor) * dx * dx <= INITIAL_VOLUME
        {
            return Err(
                "building setup disagrees with the closed-volume and flank reference".into(),
            );
        }
        // The R0 wet floor has uniform flow. The prescribed walls and dry roof
        // do not increase the two directional signal speeds at initialization.
        let first_dt = cfl * dx / (u + 2.0 * libm::sqrt(gravity * depth));
        let discharge = depth * u;
        Ok(Self {
            nx,
            ny,
            dx,
            x,
            y,
            floor,
            roof,
            depth,
            discharge,
            first_depth_increment: first_dt * discharge / dx,
            volume_drift: 0.0,
            negative_depth: 0.0,
            roof_depth: 0.0,
            roof_discharge: 0.0,
            flank_error: 0.0,
        })
    }

    pub(super) fn study(&self, setup: &Setup<'_>) -> Result<StudyRun, String> {
        let stop = Stop::Steps(setup.count("steps")? as u64);
        grid(
            setup,
            [self.nx, self.ny],
            self.dx,
            stop,
            format!("building-{}x{}", self.nx, self.ny),
            |i, j| {
                if self.x.contains(&i) && self.y.contains(&j) {
                    [self.roof, 0.0, 0.0, 0.0]
                } else {
                    [self.floor, self.depth, self.discharge, 0.0]
                }
            },
        )
    }

    pub(in crate::execution::wet) fn observe(&mut self, step: u64, frame: &Frame) {
        let volume = accurate_sum(&frame.h) * self.dx * self.dx;
        let drift = if volume.is_finite() {
            (volume - INITIAL_VOLUME).abs() / INITIAL_VOLUME
        } else {
            f64::INFINITY
        };
        self.volume_drift = self.volume_drift.max(drift);
        for &depth in &frame.h {
            self.negative_depth = self.negative_depth.max(-depth);
        }
        for j in self.y.clone() {
            for i in self.x.clone() {
                let at = j * self.nx + i;
                self.roof_depth = self.roof_depth.max(frame.h[at].abs());
                self.roof_discharge = self
                    .roof_discharge
                    .max(frame.qx[at].abs())
                    .max(frame.qy[at].abs());
            }
            if step == 1 {
                let west = frame.h[j * self.nx + self.x.start - 1];
                let east = frame.h[j * self.nx + self.x.end];
                self.flank_error = self
                    .flank_error
                    .max((west - (self.depth + self.first_depth_increment)).abs())
                    .max((east - (self.depth - self.first_depth_increment)).abs());
            }
        }
    }

    pub(in crate::execution::wet) fn metrics(self) -> Vec<MetricValue> {
        [
            ("volume-drift", self.volume_drift),
            ("negative-depth", self.negative_depth),
            ("roof-depth", self.roof_depth),
            ("roof-discharge", self.roof_discharge),
            ("first-step-flank-depth-error", self.flank_error),
        ]
        .into_iter()
        .map(|(name, value)| MetricValue::scalar(name, value))
        .collect()
    }
}

fn pair(setup: &Setup<'_>, key: &str) -> Result<[f64; 2], String> {
    let invalid = || format!("expected two finite numbers in setup.{key}");
    let items = setup
        .0
        .get(key)
        .and_then(toml::Value::as_array)
        .ok_or_else(invalid)?;
    let [a, b] = items.as_slice() else {
        return Err(invalid());
    };
    let number = |item: &toml::Value| {
        item.as_float()
            .filter(|v| v.is_finite())
            .ok_or_else(invalid)
    };
    Ok([number(a)?, number(b)?])
}

fn cell_range(setup: &Setup<'_>, key: &str, count: usize, dx: f64) -> Result<Range<usize>, String> {
    let [lower, upper] = pair(setup, key)?.map(|position| position / dx);
    if lower.fract() != 0.0
        || upper.fract() != 0.0
        || lower < 1.0
        || upper >= count as f64
        || upper <= lower
    {
        return Err(format!("setup.{key} must align to interior cell faces"));
    }
    Ok(lower as usize..upper as usize)
}

// Neumaier compensation retains rounding residuals in a fixed cell order.
fn accurate_sum(values: &[f64]) -> f64 {
    let mut sum = 0.0_f64;
    let mut correction = 0.0;
    for &value in values {
        let next = sum + value;
        correction += if sum.abs() >= value.abs() {
            (sum - next) + value
        } else {
            (value - next) + sum
        };
        sum = next;
    }
    sum + correction
}

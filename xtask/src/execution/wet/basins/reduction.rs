//! Compensated all-step volume and the 101 registered observations.

use super::{Basin, inputs::Row};

pub(super) fn check_inactive(frame: &super::super::Frame, dry_depth: f64) -> Result<(), String> {
    for (i, &depth) in frame.h.iter().enumerate() {
        if (0.0..=dry_depth).contains(&depth)
            && (frame.qx[i].to_bits() != 0 || frame.qy[i].to_bits() != 0)
        {
            return Err(format!("nonzero inactive discharge at basin cell {i}"));
        }
    }
    Ok(())
}

fn sum(values: impl Iterator<Item = f64>) -> f64 {
    let mut total: f64 = 0.0;
    let mut correction = 0.0;
    for x in values {
        let next = total + x;
        correction += if total.abs() >= x.abs() {
            (total - next) + x
        } else {
            (x - next) + total
        };
        total = next;
    }
    total + correction
}

pub(super) fn norm(reference: &[f64], measured: &[f64], area: f64) -> Result<f64, String> {
    if reference.is_empty() || reference.len() != measured.len() {
        return Err("invalid terminal reference dimensions".into());
    }
    let l1 = sum(reference.iter().zip(measured).map(|(r, m)| (r - m).abs())) * area;
    l1.is_finite()
        .then_some(l1)
        .ok_or_else(|| "nonfinite L1 error".into())
}

#[derive(Default)]
pub(super) struct Volume {
    initial: Option<f64>,
    pub(super) drift: f64,
    pub(super) negative: f64,
}

impl Volume {
    pub(super) fn observe(&mut self, h: &[f64], dx: f64) -> Result<(), String> {
        let volume = sum(h.iter().copied()) * dx * dx;
        let initial = *self.initial.get_or_insert(volume);
        if !(volume.is_finite() && initial.is_finite() && initial > 0.0) {
            return Err("invalid basin volume or initial denominator".into());
        }
        let drift = (volume - initial).abs() / initial;
        if !drift.is_finite() {
            return Err("nonfinite basin volume deviation".into());
        }
        self.drift = self.drift.max(drift);
        self.negative = h.iter().fold(self.negative, |v, x| v.max(-x));
        Ok(())
    }
}

pub(super) struct Samples {
    count: u32,
    radius: f64,
    min: f64,
    max: f64,
    exact_min: f64,
    exact_max: f64,
    excess: f64,
}

impl Default for Samples {
    fn default() -> Self {
        Self {
            count: 0,
            radius: 0.0,
            min: f64::INFINITY,
            max: f64::NEG_INFINITY,
            exact_min: f64::INFINITY,
            exact_max: f64::NEG_INFINITY,
            excess: f64::NEG_INFINITY,
        }
    }
}

impl Samples {
    pub(super) fn observe(
        &mut self,
        basin: Basin,
        tick: u32,
        row: &Row,
        bed: &[f64],
        h: &[f64],
    ) -> Result<(), String> {
        let n = 200;
        if tick != self.count || tick > 100 || bed.len() != n * n || h.len() != bed.len() {
            return Err("invalid L02 sample order or grid".into());
        }
        let start = 99 * n + row.first;
        let stop = 99 * n + row.last;
        let tv = sum((start..stop).map(|i| ((h[i + 1] + bed[i + 1]) - (h[i] + bed[i])).abs()));
        let excess = tv - row.tv;
        if !excess.is_finite() {
            return Err(format!("invalid L02 variation at tick {tick}"));
        }
        self.excess = self.excess.max(excess);
        if tick >= 90 {
            if basin == Basin::Planar {
                let total = sum(h.iter().copied());
                let center = |i: usize| ((i as f64 + 0.5) * 0.02) - 2.0;
                let x = sum(h.iter().enumerate().map(|(i, v)| center(i % n) * v));
                let y = sum(h.iter().enumerate().map(|(i, v)| center(i / n) * v));
                let radius = libm::hypot(x / total, y / total);
                if total <= 0.0 || !radius.is_finite() {
                    return Err(format!("invalid planar centroid at tick {tick}"));
                }
                self.radius = self.radius.max(radius);
            } else {
                let central = h[99 * n + 99];
                self.min = self.min.min(central);
                self.max = self.max.max(central);
                self.exact_min = self.exact_min.min(row.center);
                self.exact_max = self.exact_max.max(row.center);
            }
        }
        self.count += 1;
        Ok(())
    }

    pub(super) fn finish(self, basin: Basin) -> Result<(f64, f64), String> {
        if self.count != 101 {
            return Err("incomplete tenth-period sampling sequence".into());
        }
        let amplitude = if basin == Basin::Planar {
            (self.radius - 0.5).abs() / 0.5
        } else {
            let exact = self.exact_max - self.exact_min;
            if exact <= 0.0 {
                return Err("invalid exact radial range".into());
            }
            ((self.max - self.min) - exact).abs() / exact
        };
        if !amplitude.is_finite() {
            return Err("nonfinite basin amplitude deviation".into());
        }
        Ok((amplitude, self.excess))
    }
}

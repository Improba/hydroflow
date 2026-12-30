use crate::{DX, Profile};
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

const LAYER_HEIGHT: f64 = 0.25;
const SIDE_BYTES: usize = 4 * size_of::<f64>();
const FACE_BYTES: usize = 2 * SIDE_BYTES;

pub struct Output {
    eta: File,
    psi: File,
    gradient: File,
    flux: File,
    pressure: BufWriter<File>,
    row: Vec<u8>,
    layer_pressures: Vec<Profile>,
    periodic: bool,
}

impl Output {
    pub fn new(path: &Path, periodic: bool, n: usize) -> io::Result<Self> {
        if let Some(entry) = path.read_dir()?.next() {
            entry?;
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "the trace directory must be empty",
            ));
        }
        Ok(Self {
            eta: File::create_new(path.join("eta.bin"))?,
            psi: File::create_new(path.join("psi.bin"))?,
            gradient: File::create_new(path.join("gradient.bin"))?,
            flux: File::create_new(path.join("flux.bin"))?,
            pressure: BufWriter::new(File::create_new(path.join("pressure.bin"))?),
            row: Vec::with_capacity((n + 1) * FACE_BYTES),
            layer_pressures: vec![[0.0; 4]; n],
            periodic,
        })
    }

    pub fn endpoint(
        &mut self,
        eta: &[f64],
        psi: &[Profile],
        saved_acceleration: Option<&[Profile]>,
    ) -> io::Result<()> {
        if eta.iter().any(|&value| value <= -1.0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "nonpositive depth",
            ));
        }
        self.row.clear();
        append(&mut self.row, eta.iter().copied())?;
        self.eta.write_all(&self.row)?;

        self.row.clear();
        append(&mut self.row, psi.iter().flatten().copied())?;
        self.psi.write_all(&self.row)?;

        if let Some(acceleration) = saved_acceleration {
            if acceleration
                .iter()
                .flatten()
                .any(|value| !value.is_finite())
            {
                return Err(nonfinite());
            }
            self.row.clear();
            for x in [20.0, 52.0] {
                let face = (x / DX) as usize;
                let pressure = |cell: usize| {
                    let gradient = difference(acceleration[cell], acceleration[cell + 1]);
                    bed_pressure(eta[cell], gradient)
                };
                append(&mut self.row, [0.5 * (pressure(face - 1) + pressure(face))])?;
            }
            self.pressure.write_all(&self.row)?;
        }
        Ok(())
    }

    pub fn stage(
        &mut self,
        mid_eta: &[f64],
        mid_psi: &[Profile],
        acceleration: &[Profile],
    ) -> io::Result<()> {
        self.row.clear();
        for (i, layer_pressures) in self.layer_pressures.iter_mut().enumerate() {
            let gradient = difference(acceleration[i], acceleration[i + 1]);
            append(&mut self.row, gradient)?;
            *layer_pressures = layer_pressure_means(mid_eta[i], gradient);
        }
        self.gradient.write_all(&self.row)?;

        self.row.clear();
        let n = self.layer_pressures.len();
        for (face, &psi) in mid_psi.iter().enumerate() {
            if face == n && self.periodic {
                self.row.extend_from_within(..FACE_BYTES);
                continue;
            }
            let left = if face == 0 && self.periodic {
                n - 1
            } else {
                face.saturating_sub(1)
            };
            let right = face.min(n - 1);
            let pressure = std::array::from_fn(|layer| {
                0.5 * (self.layer_pressures[left][layer] + self.layer_pressures[right][layer])
            });
            let rates = face_rates(psi, pressure);
            let start = self.row.len();
            append(&mut self.row, rates)?;
            self.row.extend_from_within(start..);
        }
        self.flux.write_all(&self.row)
    }

    pub fn bytes(&self) -> usize {
        self.row.capacity()
            + self.layer_pressures.capacity() * size_of::<Profile>()
            + self.pressure.capacity()
    }

    pub fn finish(mut self) -> io::Result<()> {
        self.pressure.flush()
    }
}

fn difference(left: Profile, right: Profile) -> Profile {
    std::array::from_fn(|node| (right[node] - left[node]) / DX)
}

fn bed_pressure(surface: f64, gradient: Profile) -> f64 {
    let [g1, g2, g3, g4] = gradient;
    surface - (LAYER_HEIGHT / 2.0) * (2.0 * (g1 + g2 + g3) + g4)
}

fn layer_pressure_means(surface: f64, gradient: Profile) -> Profile {
    let mut node_pressure = surface;
    let [g1, g2, g3, g4] = gradient;
    let lower = [0.0, g1, g2, g3];
    let upper = [g1, g2, g3, g4];
    let mut means = [0.0; 4];
    for layer in (0..4).rev() {
        // Pressure is quadratic in each layer because its gradient is linear.
        means[layer] = node_pressure - (LAYER_HEIGHT / 6.0) * (lower[layer] + 2.0 * upper[layer]);
        node_pressure -= (LAYER_HEIGHT / 2.0) * (lower[layer] + upper[layer]);
    }
    means
}

fn face_rates(psi: Profile, pressure: Profile) -> [f64; 4] {
    let discharge = psi[3];
    let force = LAYER_HEIGHT * pressure.iter().sum::<f64>();
    // The difference in cumulative discharge is the layer velocity times its thickness.
    let [p1, p2, p3, p4] = psi;
    let layer_discharges = [p1, p2 - p1, p3 - p2, p4 - p3];
    let power = layer_discharges
        .iter()
        .zip(pressure)
        .map(|(q, p)| q * p)
        .sum();
    [discharge, force, 0.0, power]
}

fn append(row: &mut Vec<u8>, values: impl IntoIterator<Item = f64>) -> io::Result<()> {
    for value in values {
        if !value.is_finite() {
            return Err(nonfinite());
        }
        row.extend_from_slice(&value.to_le_bytes());
    }
    Ok(())
}

fn nonfinite() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "nonfinite wave trace")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quadratic_pressure_gives_exact_force_and_power() {
        // P(s) = (1 + s²)/2 for height s above the bed.
        let gradient = [0.25, 0.5, 0.75, 1.0];
        let means = layer_pressure_means(1.0, gradient);
        assert_eq!(bed_pressure(1.0, gradient), 0.5);
        let [q, force, transverse, power] = face_rates([0.25, 0.25, 0.5, 1.0], means);
        assert_eq!(q, 1.0);
        assert_eq!(transverse, 0.0);
        assert!((force - 2.0 / 3.0).abs() < 1e-15);
        assert!((power - 143.0 / 192.0).abs() < 1e-15);
    }
}

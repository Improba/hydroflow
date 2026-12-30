//! Frozen packets of scripts/research/reduced_motion.py and docs/science/packet-spacing.md.
//! Only the initial conditions use harmonics. All subsequent operations are in physical space.

use crate::H;
use crate::factor::{Matrix, Vector, dot};
use std::array;
use std::f64::consts::TAU;

struct Band {
    first: usize,
    last: usize,
    centre: f64,
    sigma: f64,
}

pub struct Packet {
    period: usize,
    primary: Band,
    secondary: Option<Band>,
    centre: f64,
    periodic_end: f64,
    wall_end: Option<f64>,
}

impl Packet {
    pub fn parse(name: &str) -> Option<Self> {
        let (period, first, last, carrier, centre, periodic_end, wall_end) = match name {
            "lower" => (128, 18, 38, 28, 10.0, 128.0, 240.0),
            "higher" => (128, 43, 55, 49, 10.0, 201.0, 376.75),
            "crossing" => (130, 37, 49, 43, 10.0, 179.5, 341.875),
            "original" => (128, 16, 44, 30, 12.0, 116.0, 224.0),
            "spacing" => {
                return Some(Self {
                    period: 512,
                    primary: Band {
                        first: 6,
                        last: 35,
                        centre: 0.25,
                        sigma: 0.0625,
                    },
                    secondary: Some(Band {
                        first: 72,
                        last: 152,
                        centre: TAU * 28.0 / 128.0,
                        sigma: 0.22,
                    }),
                    centre: 10.0,
                    periodic_end: 224.0,
                    wall_end: None,
                });
            }
            _ => return None,
        };
        Some(Self {
            period,
            primary: Band {
                first,
                last,
                centre: TAU * carrier as f64 / period as f64,
                sigma: 0.22,
            },
            secondary: None,
            centre,
            periodic_end,
            wall_end: Some(wall_end),
        })
    }

    pub fn supports_wall(&self) -> bool {
        self.wall_end.is_some()
    }

    pub fn cells(&self, periodic: bool) -> usize {
        let n = (self.period as f64 / H) as usize;
        if periodic { n } else { n / 2 }
    }

    pub fn end(&self, periodic: bool) -> f64 {
        if periodic {
            self.periodic_end
        } else {
            self.wall_end.expect("wall packet")
        }
    }
}

// K (diagonal), G, basis integrals and bed derivatives in the junction basis.
pub struct Column<const N: usize> {
    pub k: Vector<N>,
    pub g: Matrix<N>,
    pub integrals: Vector<N>,
    slopes: Vector<N>,
}

impl Column<1> {
    pub fn one() -> Self {
        Self {
            k: [1.0],
            g: [[1.0 / 3.0]],
            integrals: [0.5],
            slopes: [1.0],
        }
    }
}

impl Column<2> {
    // v = b1 + lambda b2, including lambda = 0 for the cubic.
    pub fn pair(lambda: f64) -> Self {
        let square = lambda * lambda;
        let vv = 2.0 / 105.0 - 2.0 * lambda / 315.0 + 2.0 * square / 693.0;
        Self {
            k: [1.0, 1.0 / 5.0 + square / 9.0],
            g: [[1.0 / 3.0, -1.0 / 15.0], [-1.0 / 15.0, vv]],
            integrals: [0.5, -1.0 / 8.0 + lambda / 48.0],
            slopes: [1.0, -0.5 + 3.0 * lambda / 8.0],
        }
    }
}

impl Column<3> {
    pub fn quintic() -> Self {
        Self {
            k: [1.0, 1.0 / 5.0, 1.0 / 9.0],
            g: [
                [1.0 / 3.0, -1.0 / 15.0, 0.0],
                [-1.0 / 15.0, 2.0 / 105.0, -1.0 / 315.0],
                [0.0, -1.0 / 315.0, 2.0 / 693.0],
            ],
            integrals: [0.5, -1.0 / 8.0, 1.0 / 48.0],
            slopes: [1.0, -0.5, 3.0 / 8.0],
        }
    }
}

impl<const N: usize> Column<N> {
    // Unit-discharge minimiser of K + X G from reduced-column.md. The
    // free rows give f2/f1 for the quintic, then f1 for either larger space.
    fn profile(&self, x: f64) -> Vector<N> {
        let mut f = [0.0; N];
        f[0] = 1.0;
        if N > 1 {
            let mut d = self.k[1] + x * self.g[1][1];
            if N == 3 {
                f[2] = -x * self.g[2][1] / (self.k[2] + x * self.g[2][2]);
                d += x * self.g[1][2] * f[2];
            }
            f[1] = -x * self.g[1][0] / d;
            if N == 3 {
                f[2] *= f[1];
            }
        }
        let energy = self.k[0] + x * dot(self.g[0], f);
        let gain = 1.0 - x * dot(self.integrals, f) / energy;
        let slope = dot(self.slopes, f);
        assert!(
            [energy, gain, slope]
                .iter()
                .all(|v| v.is_finite() && *v > 0.0)
        );
        f
    }

    pub fn launch(&self, packet: &Packet, periodic: bool) -> (Vec<f64>, Vec<Vector<N>>) {
        let n = packet.cells(periodic);
        let mut eta = vec![0.0; n];
        let mut psi = vec![[0.0; N]; n + 1];
        let wave = |mode: usize| TAU * mode as f64 / packet.period as f64;
        for band in std::iter::once(&packet.primary).chain(&packet.secondary) {
            let weight = |mode| (-0.5 * ((wave(mode) - band.centre) / band.sigma).powi(2)).exp();
            let modes = band.first..=band.last;
            let total: f64 = modes.clone().map(weight).sum();
            for mode in modes {
                let k = wave(mode);
                let theta = k * H / 2.0;
                let amplitude = 0.001 * weight(mode) / total * theta.sin() / theta;
                // Undo face averaging to match the prescribed Airy cell discharge.
                let flux = amplitude * (k.tanh() / k).sqrt() / theta.cos();
                let shape = self.profile((2.0 * theta.sin() / H).powi(2));
                let harmonic = |x: f64| (k * (x - packet.centre)).cos();
                for (i, value) in eta.iter_mut().enumerate() {
                    let x = (i as f64 + 0.5) * H;
                    let image = if periodic { 0.0 } else { harmonic(-x) };
                    *value += amplitude * (harmonic(x) + image);
                }
                for (i, face) in psi[..n].iter_mut().enumerate().skip(usize::from(!periodic)) {
                    let x = i as f64 * H;
                    let image = if periodic { 0.0 } else { harmonic(-x) };
                    let q = flux * (harmonic(x) - image);
                    *face = array::from_fn(|j| face[j] + q * shape[j]);
                }
            }
        }
        psi[n] = psi[0];
        (eta, psi)
    }
}

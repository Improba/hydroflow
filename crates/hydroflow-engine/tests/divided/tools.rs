//! Random numbers, random divisions and short ways to build a run.

use hydroflow_engine::base::{Grid, Side};
use hydroflow_engine::divided::{Divided, Mesh, Setup};

pub const G: f64 = 9.81;
pub const WALLS: [Side; 4] = [Side::Wall; 4];
/// A longest step above any stable one: the engine chooses.
pub const FREE: f64 = 1e6;

/// Deterministic numbers (splitmix64).
pub struct Noise(pub u64);

impl Noise {
    /// In `[0, 1)`.
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1_u64 << 53) as f64
    }

    pub fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.next()
    }

    /// Uniform in `[low, high)` for a share of the values, zero for the others.
    pub fn some(&mut self, count: usize, share: f64, low: f64, high: f64) -> Vec<f64> {
        (0..count)
            .map(|_| {
                let value = self.between(low, high);
                if self.next() < share { value } else { 0.0 }
            })
            .collect()
    }

    /// Normal law, mean 0 and deviation 1.
    pub fn normal(&mut self) -> f64 {
        let radius = (-2.0 * (1.0 - self.next()).ln()).sqrt();
        radius * (std::f64::consts::TAU * self.next()).cos()
    }

    /// Levels up to 2, neighbours and corners differing by one at most.
    pub fn levels(&mut self, nx: usize, ny: usize) -> Vec<u32> {
        let mut levels: Vec<u32> = (0..nx * ny)
            .map(|_| {
                let level = (3.0 * self.next()) as u32;
                if self.next() < 0.4 { level } else { 0 }
            })
            .collect();
        graded(&mut levels, nx);
        levels
    }
}

/// Raise levels until neighbours, corners included, differ by one at most.
pub fn graded(levels: &mut [u32], nx: usize) {
    let ny = levels.len() / nx;
    for _ in 0..levels.iter().max().map_or(0, |l| *l) {
        let old = levels.to_vec();
        for (k, level) in levels.iter_mut().enumerate() {
            let (i, j) = (k % nx, k / nx);
            for q in j.saturating_sub(1)..(j + 2).min(ny) {
                for p in i.saturating_sub(1)..(i + 2).min(nx) {
                    *level = (*level).max(old[q * nx + p].saturating_sub(1));
                }
            }
        }
    }
}

pub fn mesh(nx: usize, ny: usize, dx: f64, levels: &[u32], periodic: bool) -> Mesh {
    Mesh::new(Grid { nx, ny, dx }, levels, [periodic; 2]).unwrap()
}

/// Square of `count` cells a side whose middle third is divided once.
pub fn middle(count: usize) -> Vec<u32> {
    let inside = count / 3..2 * count / 3;
    (0..count * count)
        .map(|k| u32::from(inside.contains(&(k % count)) && inside.contains(&(k / count))))
        .collect()
}

pub fn closed(mesh: Mesh, bed: Vec<f64>, n: f64, h: Vec<f64>, speeds: Option<Vec<f64>>) -> Divided {
    let manning = vec![n; bed.len()];
    let setup = Setup {
        sides: mesh.grid().whole(WALLS),
        mesh,
        bed,
        manning,
    };
    Divided::new(setup, h, speeds).unwrap()
}

/// Largest gap between two lists.
pub fn gap(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    let gaps = a.iter().zip(b).map(|(a, b)| (a - b).abs());
    gaps.fold(0.0, |worst, gap| if gap <= worst { worst } else { gap })
}

/// Speeds of the faces in a current at `angle` degrees.
pub fn current(mesh: &Mesh, froude: f64, angle: f64) -> Vec<f64> {
    let (sin, cos) = angle.to_radians().sin_cos();
    let speed = froude * G.sqrt();
    (mesh.faces().iter())
        .map(|face| speed * [cos, sin][face.axis])
        .collect()
}

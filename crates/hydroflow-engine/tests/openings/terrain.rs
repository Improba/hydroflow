//! Random terrains with openings.

use hydroflow_engine::base::Side;

use crate::scene::{Gate, OPEN, Random, Scene};

/// Closed `n` x `n` terrain at rest: beds, depths, friction and at most eight
/// openings per axis, some under a ceiling, some stacked, jets askew, c <= 1.
pub fn terrain(seed: u64, n: usize) -> Scene {
    let r = &mut Random(seed);
    let dx = r.pick(&[0.1, 1.0, 10.0]);
    let relief = r.pick(&[0.0, 0.1, 1.0, 10.0]);
    let deepest = r.pick(&[0.01, 1.0, 3.0]);
    let bed: Vec<f64> = (0..n * n).map(|_| relief * r.unit()).collect();
    let shift = r.unit();
    let mut h: Vec<f64> = bed
        .iter()
        .map(|b| (deepest * r.unit() - shift * b).max(0.0))
        .collect();
    h[0] += 0.01;
    let mut scene = Scene::new(n, n, dx, bed, h);
    scene.manning.fill(r.pick(&[0.0, 0.03]));
    for axis in 0..2 {
        let mut left = r.below(9);
        let mut taken = Vec::new();
        while left > 0 {
            let along = 1 + r.below(n - 1);
            let across = r.below(n);
            let (i, j) = if axis == 0 {
                (along, across)
            } else {
                (across, along)
            };
            if taken.contains(&(i, j)) {
                continue;
            }
            taken.push((i, j));
            let after = j * n + i;
            let before = after - if axis == 0 { 1 } else { n };
            let sill = scene.bed[before].max(scene.bed[after]);
            let mut gate = Gate::new(axis, i, j, sill + r.pick(&[-1.0, 0.0, 0.5]) * r.unit());
            if r.unit() < 0.5 {
                gate.top = gate.bottom + r.between(0.02, 1.0) * deepest;
            }
            let any = 1.0 - r.unit();
            gate.c = r.pick(&[1.0, 0.6, any]);
            if r.unit() < 0.5 {
                let angle = r.between(0.0, std::f64::consts::TAU);
                gate.dir = [angle.cos(), angle.sin()];
            }
            scene.gate(gate, 0.0);
            left -= 1;
            // A second passage above a deck.
            if gate.top < OPEN && left > 0 && r.unit() < 0.4 {
                let bottom = gate.top.max(sill) + r.between(0.01, 0.3) * deepest;
                let above = Gate {
                    bottom,
                    top: OPEN,
                    ..gate
                };
                scene.gate(above, 0.0);
                left -= 1;
            }
        }
    }
    scene
}

/// A terrain set moving: random speeds on faces and openings, and open sides
/// when asked for.
pub fn moving(seed: u64, n: usize, open: bool) -> Scene {
    let mut scene = terrain(seed, n);
    let r = &mut Random(seed ^ 0x5eed);
    scene.u.iter_mut().for_each(|u| *u = r.between(-3.0, 3.0));
    scene.v.iter_mut().for_each(|v| *v = r.between(-3.0, 3.0));
    scene
        .speeds
        .iter_mut()
        .for_each(|u| *u = r.between(-3.0, 3.0));
    if open {
        let level = scene.bed.iter().fold(0.0_f64, |m, &b| m.max(b)) / 2.0 + 0.3;
        for side in &mut scene.sides {
            *side = match r.below(4) {
                0 => Side::Wall,
                1 => Side::Discharge {
                    q: r.between(0.0, 1.0),
                    speed: None,
                    rate: 0.0,
                },
                2 => Side::Level {
                    eta: level,
                    speed: r.between(-1.0, 1.0),
                    rate: 0.0,
                },
                _ => Side::Free,
            };
        }
    }
    scene
}

/// Rugged sloping ground large enough for the engine to split its work.
pub fn rugged(nx: usize, ny: usize, seed: u64) -> Scene {
    let r = &mut Random(seed);
    let bed: Vec<f64> = (0..nx * ny)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            0.04 * i as f64 + 0.013 * j as f64 + r.between(0.0, 0.3)
        })
        .collect();
    let h = bed
        .iter()
        .enumerate()
        .map(|(k, b)| {
            let lump = if k % nx < nx / 3 && k / nx < ny / 2 {
                1.0
            } else {
                0.0
            };
            lump + (1.5 - b).max(0.0)
        })
        .collect();
    let mut scene = Scene::new(nx, ny, 0.5, bed, h);
    scene
        .manning
        .iter_mut()
        .for_each(|n| *n = r.between(0.0, 0.05));
    scene
}

//! G4, a uniform current across a change of size, and G10b, the decay of a noise on it.

use hydroflow_engine::divided::{Divided, Mesh};

use crate::tools::{FREE, G, Noise, closed, mesh, middle};

/// Speeds of the faces in a current at `angle` degrees.
fn current(mesh: &Mesh, froude: f64, angle: f64) -> Vec<f64> {
    let (sin, cos) = angle.to_radians().sin_cos();
    let speed = froude * G.sqrt();
    (mesh.faces().iter())
        .map(|face| speed * [cos, sin][face.axis])
        .collect()
}

#[test]
fn g4_a_uniform_current_is_exact() {
    let mut worst = 0.0_f64;
    for froude in [0.5, 2.0] {
        for angle in [0.0, 30.0, 45.0] {
            let mesh = mesh(12, 12, 1.0, &middle(12), true);
            let speeds = current(&mesh, froude, angle);
            let cells = mesh.cells().len();
            let flat = vec![0.0; cells];
            let mut run = closed(mesh, flat, 0.0, vec![1.0; cells], Some(speeds.clone()));
            for _ in 0..200 {
                run.step(FREE).unwrap();
            }
            let depth = run.h().iter().fold(0.0_f64, |m, h| m.max((h - 1.0).abs()));
            let gap = crate::tools::gap(run.speeds(), &speeds).max(depth);
            println!("G4 Froude {froude}, {angle} degrees: {gap:.1e}, limit 1e-12");
            worst = worst.max(gap);
        }
    }
    assert!(worst <= 1e-12);
}

/// Energy of the gap to the current: `g dh^2 + h (du^2 + dv^2)`, the depth being 1 m.
fn noise_energy(run: &Divided, speeds: &[f64]) -> f64 {
    let mesh = run.mesh();
    let mean = run.volume() / mesh.areas().iter().sum::<f64>();
    let water = (run.h().iter().zip(mesh.areas())).map(|(h, a)| G * (h - mean).powi(2) * a);
    let moving = (run.speeds().iter().zip(speeds).zip(mesh.face_areas()))
        .map(|((u, v), a)| (u - v).powi(2) * a);
    water.sum::<f64>() + moving.sum::<f64>()
}

/// Three angles and two draws for one Froude number.
fn noise_decays(froude: f64) {
    let mut failed = false;
    for angle in [0.0, 30.0, 45.0] {
        let regular = mesh(24, 24, 1.0, &[0; 576], true);
        let speeds = current(&regular, froude, angle);
        let mut still = closed(regular, vec![0.0; 576], 0.0, vec![1.0; 576], Some(speeds));
        let end = 800.0 * still.step(FREE).unwrap().dt;
        for seed in [11, 12] {
            let mut noise = Noise(seed);
            let noise: Vec<f64> = (0..576).map(|_| 1e-6 * noise.normal()).collect();
            let mesh = mesh(24, 24, 1.0, &middle(24), true);
            let speeds = current(&mesh, froude, angle);
            let h: Vec<f64> = (mesh.cells().iter())
                .map(|c| {
                    let [x, y] = mesh.centre(c);
                    1.0 + noise[y as usize * 24 + x as usize]
                })
                .collect();
            let mut run = closed(mesh, vec![0.0; h.len()], 0.0, h, Some(speeds.clone()));
            let mut energies = vec![noise_energy(&run, &speeds)];
            for _ in 0..5 {
                run.advance(end / 5.0).unwrap();
                energies.push(noise_energy(&run, &speeds));
            }
            let held = energies.windows(2).all(|e| e[1] < e[0]);
            let shown: Vec<_> = energies.iter().map(|e| format!("{e:.1e}")).collect();
            println!(
                "G10b Froude {froude}, {angle} degrees, draw {seed}: {} {}",
                shown.join(" "),
                if held { "held" } else { "MISSED" }
            );
            failed |= !held;
        }
    }
    assert!(!failed);
}

#[test]
fn g10b_a_noise_decays_at_froude_05() {
    noise_decays(0.5);
}

#[test]
fn g10b_a_noise_decays_at_froude_1() {
    noise_decays(1.0);
}

#[test]
fn g10b_a_noise_decays_at_froude_2() {
    noise_decays(2.0);
}

#[test]
fn g10b_a_noise_decays_at_froude_3() {
    noise_decays(3.0);
}

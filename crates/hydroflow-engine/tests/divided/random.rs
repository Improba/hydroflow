//! G1, lakes at rest, and G2, random closed grounds, on random divisions in one and two dimensions.

use hydroflow_engine::divided::Mesh;

use crate::tools::{FREE, Noise, closed, mesh};

/// One run in four is a row of cells.
fn random_mesh(noise: &mut Noise, case: u64) -> Mesh {
    let (nx, ny) = if case.is_multiple_of(4) {
        (24, 1)
    } else {
        (8, 8)
    };
    let levels = noise.levels(nx, ny);
    mesh(nx, ny, 1.0, &levels, false)
}

#[test]
fn g1_lakes_stay_at_rest() {
    let (mut speed, mut level) = (0.0_f64, 0.0_f64);
    for case in 0..60 {
        let mut noise = Noise(case);
        let mesh = random_mesh(&mut noise, case);
        let cells = mesh.cells().len();
        let bed = noise.some(cells, 0.6, 0.0, 2.0);
        let surface = noise.between(0.3, 1.8);
        let h: Vec<f64> = bed.iter().map(|b| (surface - b).max(0.0)).collect();
        let n = if case % 2 == 0 { 0.0 } else { 0.03 };
        let mut run = closed(mesh, bed, n, h.clone(), None);
        for _ in 0..100 {
            run.step(FREE).unwrap();
        }
        speed = run.speeds().iter().fold(speed, |m, u| m.max(u.abs()));
        level = (run.h().iter().zip(&h)).fold(level, |m, (a, b)| m.max((a - b).abs()));
    }
    println!("G1: speed {speed:.1e} m/s, level {level:.1e} m, limit 1e-12");
    assert!(speed <= 1e-12 && level <= 1e-12);
}

#[test]
fn g2_random_grounds_keep_their_water() {
    let (mut mass, mut lowest, mut redone, mut worst) = (0.0_f64, 0.0_f64, 0, 0);
    for case in 0..200 {
        let mut noise = Noise(1000 + case);
        let mesh = random_mesh(&mut noise, case);
        let (cells, faces) = (mesh.cells().len(), mesh.faces().len());
        let bed = noise.some(cells, 0.6, 0.0, 2.0);
        let h = noise.some(cells, 0.6, 0.0, 2.0);
        let speeds = noise.some(faces, 1.0, -4.0, 4.0);
        let n = if noise.next() < 0.5 { 0.0 } else { 0.03 };
        let mut run = closed(mesh, bed, n, h, Some(speeds));
        let water = run.volume();
        for _ in 0..100 {
            let info = run.step(FREE).unwrap();
            assert!(info.dt > 0.0, "case {case}: no step");
            lowest = lowest.min(info.lowest);
            redone += info.redone;
            worst = worst.max(info.redone);
        }
        mass = mass.max((run.volume() / water - 1.0).abs());
    }
    println!(
        "G2: mass {mass:.1e}, limit 1e-12; lowest depth before erasing {lowest:.1e} m; \
         {redone} restarts, {worst} at most in a step"
    );
    assert!(mass <= 1e-12 && lowest >= 0.0);
    // The prototype gave up after 60: that is its step without issue.
    assert!(worst < 60);
}

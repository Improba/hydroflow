//! O7: random closed terrains. O8: water at rest. O13: openings gaining head,
//! every second face. O16: two cells.

use rayon::prelude::*;

use crate::scene::{FREE, Gate, Random, Run, Scene, worst};
use crate::terrain::terrain;

/// O7: mass, and largest rise of the energy in one step, relative to its start.
const MASS: f64 = 1e-11;
const RISE: f64 = 5e-3;
/// Rounding allowed on "never above", relative to the initial energy (D3).
const ROUNDING: f64 = 1e-12;
/// energy() against the sum recomputed here, relative; rounding only.
const READING: f64 = 1e-10;
/// O8: speeds, discharges and level changes.
const REST: f64 = 1e-12;
/// O13: spread of the level against the initial one.
const SPREAD: f64 = 1.2;

struct Closed {
    rises: usize,
    rise: f64,
    above: f64,
}

/// Mass by cell and in total, discharges consistent with the openings, energy.
fn watched(seed: u64) -> Result<Closed, String> {
    let scene = terrain(seed, 10);
    let (nx, ny) = (scene.nx, scene.ny);
    let mut run = scene.start(&format!("O7 seed {seed}"));
    let total: f64 = scene.h.iter().sum();
    let first = run.energy();
    let (mut previous, mut ceiling) = (first, first);
    let mut out = Closed {
        rises: 0,
        rise: 0.0,
        above: 0.0,
    };
    for step in 1..=300 {
        let before = run.base.h().to_vec();
        let info = run.step(FREE);
        let fail = |what: String| Err(format!("seed {seed} step {step}: {what}"));
        let (h, (fx, fy)) = (run.base.h(), run.base.fluxes());
        let fields = [
            h,
            run.base.u(),
            run.base.v(),
            fx,
            fy,
            run.base.opening_speeds(),
            run.base.opening_flows(),
        ];
        if fields.iter().any(|f| f.iter().any(|x| !x.is_finite())) {
            return fail("a value is not finite".into());
        }
        if let Some(h) = h.iter().find(|&&h| h < 0.0) {
            return fail(format!("negative depth {h:e}"));
        }
        let mut through = [vec![0.0; fx.len()], vec![0.0; fy.len()]];
        let mut open = [vec![false; fx.len()], vec![false; fy.len()]];
        for (gate, flow) in scene.gates.iter().zip(run.base.opening_flows()) {
            through[gate.axis][gate.face(nx)] += flow;
            open[gate.axis][gate.face(nx)] = true;
        }
        let faces = [(fx, run.base.u()), (fy, run.base.v())];
        for (d, (flux, speed)) in faces.into_iter().enumerate() {
            for k in (0..flux.len()).filter(|&k| open[d][k]) {
                if speed[k] != 0.0 {
                    return fail(format!("speed on an opening face {k} of axis {d}"));
                }
                if (flux[k] - through[d][k]).abs() > 1e-12 * flux[k].abs().max(1.0) {
                    return fail(format!("fluxes() differs from opening_flows() at {k}"));
                }
            }
        }
        let lambda = info.dt / scene.dx;
        for j in 0..ny {
            for i in 0..nx {
                let (k, w) = (j * nx + i, j * (nx + 1) + i);
                let entering = [fx[w], -fx[w + 1], fy[k], -fy[k + nx]];
                let net: f64 = entering.iter().sum();
                let gross: f64 = entering.iter().map(|f| f.abs()).sum();
                let rest = (h[k] - before[k] - lambda * net).abs();
                let size = h[k].max(before[k]).max(lambda * gross).max(1.0);
                if rest > MASS * size {
                    return fail(format!("mass of cell {k}: {:e}", rest / size));
                }
            }
        }
        let drift = (h.iter().sum::<f64>() - total).abs() / total;
        if drift > MASS {
            return fail(format!("total mass drifts by {drift:e}"));
        }
        let energy = run.energy();
        let reading = (run.base.energy() - energy).abs();
        if reading > READING * energy.abs().max(first) {
            return fail(format!("energy() {} for {energy}", run.base.energy()));
        }
        if step == 1 {
            ceiling = first.max(energy);
        } else {
            let rise = (energy - previous) / first;
            out.rises += usize::from(rise > ROUNDING);
            out.rise = worst(out.rise, rise);
            out.above = worst(out.above, (energy - ceiling) / first);
        }
        previous = energy;
    }
    Ok(out)
}

fn campaign(range: std::ops::Range<u64>) {
    let results: Vec<(u64, Result<Closed, String>)> = range
        .clone()
        .into_par_iter()
        .map(|seed| (seed, watched(seed)))
        .collect();
    let (mut rises, mut rise, mut above) = (0, 0.0_f64, 0.0_f64);
    let mut failed = Vec::new();
    for (seed, result) in &results {
        match result {
            Err(e) => failed.push(e.clone()),
            Ok(c) => {
                rises += c.rises;
                rise = rise.max(c.rise);
                above = above.max(c.above);
                if c.rise > RISE || c.above > ROUNDING {
                    failed.push(format!(
                        "seed {seed}: rise {:e}, above the start by {:e}",
                        c.rise, c.above
                    ));
                }
            }
        }
    }
    println!(
        "O7 terrains {range:?}: {rises} steps raise the energy, largest rise {rise:e}, above the start {above:e}, {} failed",
        failed.len()
    );
    assert!(
        failed.is_empty(),
        "O7: {:#?}",
        &failed[..failed.len().min(10)]
    );
}

#[test]
fn o7_terrains_0() {
    campaign(0..100);
}

#[test]
fn o7_terrains_1() {
    campaign(100..200);
}

#[test]
fn o7_terrains_2() {
    campaign(200..300);
}

#[test]
fn o7_terrains_3() {
    campaign(300..400);
}

/// A lake over `bed` at a level, islands standing out of it.
fn lake(bed: &[f64], level: f64) -> Vec<f64> {
    bed.iter().map(|b| (level - b).max(0.0)).collect()
}

/// Largest speed, discharge and level change over 300 steps.
fn rest(name: &str, scene: &Scene) -> f64 {
    let mut run = scene.start(name);
    let mut moved = 0.0;
    for _ in 0..300 {
        run.step(FREE);
        let (fx, fy) = run.base.fluxes();
        let still = [
            run.base.u(),
            run.base.v(),
            fx,
            fy,
            run.base.opening_speeds(),
            run.base.opening_flows(),
        ];
        for x in still.into_iter().flatten() {
            moved = worst(moved, x.abs());
        }
        for (h, h0) in run.base.h().iter().zip(&scene.h) {
            moved = worst(moved, (h - h0).abs());
        }
    }
    moved
}

#[test]
fn o8_rest_between_two_lines() {
    let r = &mut Random(3);
    let bed: Vec<f64> = (0..144).map(|_| r.unit()).collect();
    let mut scene = Scene::new(12, 12, 1.0, bed.clone(), lake(&bed, 0.6));
    for j in 0..12 {
        scene.gate(Gate::new(0, 4, j, 0.3), 0.0);
        let low = Gate {
            top: 0.3,
            c: 0.6,
            ..Gate::new(0, 7, j, 0.1)
        };
        scene.gate(low, 0.0);
    }
    let moved = rest("O8 lines", &scene);
    println!("O8 two lines: {moved:e}");
    assert!(moved <= REST, "O8: water moves by {moved:e}");
}

#[test]
fn o8_rest_random_openings() {
    let moved = (0..60u64)
        .into_par_iter()
        .map(|seed| {
            let mut scene = terrain(800 + seed, 12);
            let r = &mut Random(seed);
            let highest = scene.bed.iter().fold(0.0_f64, |m, &b| m.max(b));
            scene.h = lake(&scene.bed, r.between(0.3, 1.2) * highest.max(1.0));
            rest(&format!("O8 seed {seed}"), &scene)
        })
        .reduce(|| 0.0, worst);
    println!("O8 60 random lakes: {moved:e}");
    assert!(moved <= REST, "O8: water moves by {moved:e}");
}

fn every_second_face(rows: usize) {
    const N: usize = 40;
    let r = &mut Random(13);
    let h: Vec<f64> = (0..N * rows)
        .map(|_| 1.0 + 1e-6 * r.between(-1.0, 1.0))
        .collect();
    let mut scene = Scene::new(N, rows, 1.0, vec![0.0; N * rows], h);
    for face in (2..N).step_by(2) {
        for j in 0..rows {
            let gate = Gate {
                c: 1.5,
                ..Gate::new(0, face, j, 0.0)
            };
            scene.gate(gate, 0.0);
        }
    }
    let name = format!("O13 rows={rows}");
    let mut run = scene.start(&name);
    let spread = |h: &[f64]| {
        let high = h.iter().fold(f64::MIN, |m, &x| m.max(x));
        high - h.iter().fold(f64::MAX, |m, &x| m.min(x))
    };
    let first = spread(&scene.h);
    let mut largest = 0.0;
    for _ in 0..600 {
        run.step(FREE);
        largest = worst(largest, spread(run.base.h()));
    }
    println!(
        "{name}: level spread at most {:.3} times the start, final {:.3}",
        largest / first,
        spread(run.base.h()) / first
    );
    assert!(
        largest <= SPREAD * first,
        "{name}: spread {largest:e} from {first:e}"
    );
}

#[test]
fn o13_one_row() {
    every_second_face(1);
}

#[test]
fn o13_sixteen_rows() {
    every_second_face(16);
}

fn two_cells(speed: f64) {
    let mut scene = Scene::channel(1.0, vec![0.0; 2], vec![1.1, 1.0]);
    scene.gate(Gate::new(0, 1, 0, 0.0), speed);
    let name = format!("O16 U={speed}");
    let mut run: Run = scene.start(&name);
    let first = run.energy();
    let (mut previous, mut rise, mut above) = (first, 0.0_f64, 0.0_f64);
    for _ in 0..3000 {
        let info = run.step(0.01);
        assert_eq!(info.dt, 0.01, "{name}: the step was shortened");
        let energy = run.energy();
        rise = worst(rise, (energy - previous) / first);
        above = worst(above, (energy - first) / first);
        assert!(
            (run.base.energy() - energy).abs() <= READING * first,
            "{name}: energy() {} for {energy}",
            run.base.energy()
        );
        previous = energy;
    }
    println!(
        "{name}: largest rise {rise:e}, above the start {above:e}, end {:e}",
        (previous - first) / first
    );
    assert!(
        above <= ROUNDING,
        "{name}: energy above the start by {above:e}"
    );
}

#[test]
fn o16_moving() {
    two_cells(2.0);
}

#[test]
fn o16_at_rest() {
    two_cells(0.0);
}

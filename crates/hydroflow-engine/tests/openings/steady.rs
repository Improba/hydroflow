//! O1: a plate between two openings. O2: drowned steps. O3: free and drowned
//! sluice gates. Established flows along one axis.
//!
//! The table fixes no duration. Those of D1a and of the prototype leave the
//! discharge above its limit: O1 runs on, 20 s at a time, until it is steady
//! and at most 600 s; O3 runs 200 s.

use hydroflow_engine::base::Side;

use crate::scene::{G, Gate, Run, Scene, worst};

const Q_PLATE: f64 = 0.058;
/// O1: upstream head over the plate, mm.
const PLATE_MM: f64 = 104.99;
const PLATE_TOLERANCE_MM: f64 = 0.10;
/// O1 and O2: steady discharge; "to 1e-6" is read against min(q, 1).
const STEADY: f64 = 1e-6;
/// O2: head lost going up, m; and the Borda loss going down.
const CLIMB_LOSS: f64 = 5e-5;
const BORDA: f64 = 0.05;
/// O3: steady discharge, upstream head and drowned depth.
const GATE_STEADY: f64 = 1e-5;
const GATE_HEAD: f64 = 0.002;
const GATE_DEPTH: f64 = 0.01;

/// D1a with a full opening at each end of the plate, along x (`d` 0) or y.
fn plate(crest: usize, d: usize) {
    const ROWS: usize = 3;
    let n = 60 + crest + 20;
    let column = |i: usize| {
        if (60..60 + crest).contains(&i) {
            0.2
        } else {
            0.0
        }
    };
    let (nx, ny) = if d == 0 { (n, ROWS) } else { (ROWS, n) };
    let along = |k: usize| if d == 0 { k % nx } else { k / nx };
    let bed: Vec<f64> = (0..nx * ny).map(|k| column(along(k))).collect();
    let h: Vec<f64> = (0..nx * ny)
        .map(|k| {
            let i = along(k);
            if i < 60 + crest {
                0.31 - column(i)
            } else {
                0.0
            }
        })
        .collect();
    let mut scene = Scene::new(nx, ny, 0.01, bed, h);
    scene.sides[2 * d] = Side::Discharge {
        q: Q_PLATE,
        speed: None,
        rate: 0.0,
    };
    scene.sides[2 * d + 1] = Side::Free;
    for face in [60, 60 + crest] {
        for row in 0..ROWS {
            let (i, j) = if d == 0 { (face, row) } else { (row, face) };
            scene.gate(Gate::new(d, i, j, 0.2), 0.0);
        }
    }
    let name = format!("O1 crest {crest} axis {d}");
    let mut run = scene.start(&name);
    let mut off = f64::INFINITY;
    while off > STEADY * Q_PLATE && run.time < 600.0 {
        run.advance(20.0);
        off = run.unsteady(d, Q_PLATE);
    }
    let (mut lowest, mut highest) = (f64::MAX, f64::MIN);
    for i in 20..40 {
        for row in 0..ROWS {
            let h = run.base.h()[if d == 0 { row * nx + i } else { i * nx + row }];
            let mm = 1000.0 * (h + (Q_PLATE / h).powi(2) / (2.0 * G) - 0.2);
            (lowest, highest) = (lowest.min(mm), highest.max(mm));
        }
    }
    println!(
        "{name}: head {lowest:.4} to {highest:.4} mm, discharge off by {off:e} m2/s at {} s, {} steps",
        run.time, run.steps
    );
    assert!(off <= STEADY * Q_PLATE, "{name}: discharge off by {off:e}");
    assert!(
        (lowest - PLATE_MM).abs() <= PLATE_TOLERANCE_MM
            && (highest - PLATE_MM).abs() <= PLATE_TOLERANCE_MM,
        "{name}: head {lowest} to {highest} mm"
    );
}

#[test]
fn o1_crest_1_x() {
    plate(1, 0);
}

#[test]
fn o1_crest_1_y() {
    plate(1, 1);
}

#[test]
fn o1_crest_2_x() {
    plate(2, 0);
}

#[test]
fn o1_crest_2_y() {
    plate(2, 1);
}

#[test]
fn o1_crest_10_x() {
    plate(10, 0);
}

#[test]
#[ignore = "over a minute, run on demand"]
fn o1_crest_10_y() {
    plate(10, 1);
}

#[test]
#[ignore = "over a minute, run on demand"]
fn o1_crest_40_x() {
    plate(40, 0);
}

#[test]
#[ignore = "over a minute, run on demand"]
fn o1_crest_40_y() {
    plate(40, 1);
}

/// A step of 0.5 m up at 20 and down at 40, both drowned, the level held by a
/// weir at 60; friction damps the start, then none.
#[test]
fn o2_drowned_steps() {
    let q: f64 = 1.0;
    let bed: Vec<f64> = (0..64)
        .map(|i| match i {
            20..40 => 0.5,
            60.. => -0.5 * (i - 60) as f64,
            _ => 0.0,
        })
        .collect();
    let critical = 1.5 * (q * q / G).cbrt();
    let weir = 1.5 - critical + (q / 1.5).powi(2) / (2.0 * G);
    let h = (0..64)
        .map(|i| if i < 60 { 1.5 - bed[i] } else { 0.0 })
        .collect();
    let mut scene = Scene::channel(1.0, bed.clone(), h);
    scene.sides[0] = Side::Discharge {
        q,
        speed: None,
        rate: 0.0,
    };
    scene.sides[1] = Side::Free;
    scene.manning.fill(0.1);
    for (face, bottom) in [(20, 0.5), (40, 0.5), (60, weir)] {
        scene.gate(Gate::new(0, face, 0, bottom), 0.0);
    }
    let mut rough = scene.start("O2");
    rough.advance(150.0);
    let mut run = rough.without_friction();
    run.advance(350.0);
    let off = run.unsteady(0, q);
    let (depth, fluxes) = (run.base.h(), run.base.fluxes().0);
    let speed = |i: usize| fluxes[i] / depth[i];
    let head = |i: usize| depth[i] + bed[i] + speed(i).powi(2) / (2.0 * G);
    let climb = head(10) - head(30);
    let drop = head(30) - head(50);
    let borda = (speed(30) - speed(50)).powi(2) / (2.0 * G);
    println!(
        "O2: climb loses {:.4} mm, drop loses {:.4} mm for Borda {:.4} mm, depth at 50 {:.5} m, discharge off by {off:e}",
        1000.0 * climb,
        1000.0 * drop,
        1000.0 * borda,
        depth[50]
    );
    assert!(off <= STEADY, "O2: discharge off by {off:e}");
    assert!(climb.abs() <= CLIMB_LOSS, "O2: climb loses {climb} m");
    assert!(
        (drop - borda).abs() <= BORDA * borda,
        "O2: drop loses {drop} m, Borda {borda} m"
    );
}

const OPENING: f64 = 0.061;
const Q_GATE: f64 = 0.2;

/// Sluice gate at face 20; drowned by a weir at face 70 when asked for.
fn sluice(drowned: bool) -> (Run, f64) {
    let bed: Vec<f64> = (0..80)
        .map(|i| if i < 70 { 0.0 } else { -0.05 * (i - 70) as f64 })
        .collect();
    let h = (0..80)
        .map(|i| {
            if i < 20 || (drowned && i < 70) {
                0.6
            } else {
                0.0
            }
        })
        .collect();
    let mut scene = Scene::channel(0.1, bed, h);
    scene.sides[0] = Side::Discharge {
        q: Q_GATE,
        speed: None,
        rate: 0.0,
    };
    scene.sides[1] = Side::Free;
    let mut gate = Gate::new(0, 20, 0, 0.0);
    gate.top = OPENING;
    scene.gate(gate, 0.0);
    if drowned {
        scene.gate(Gate::new(0, 70, 0, 0.45), 0.0);
        scene.manning.fill(0.03);
    }
    let mut run = scene.start(if drowned { "O3 drowned" } else { "O3 free" });
    run.advance(25.0);
    if drowned {
        run = run.without_friction();
    }
    run.advance(175.0);
    let h = run.base.h();
    let (upstream, behind) = (h[10], h[20]);
    let head = upstream + (run.base.fluxes().0[10] / upstream).powi(2) / (2.0 * G);
    let theory = behind.max(OPENING) + (Q_GATE / OPENING).powi(2) / (2.0 * G);
    let off = run.unsteady(0, Q_GATE);
    println!(
        "{}: upstream head {head:.5} m, theory {theory:.5} m ({:+.4} %), A {behind:.5} m, discharge off by {off:e}",
        run.name,
        100.0 * (head / theory - 1.0)
    );
    assert!(
        off <= GATE_STEADY * Q_GATE,
        "{}: discharge off by {off:e}",
        run.name
    );
    assert!(
        worst(0.0, (head / theory - 1.0).abs()) <= GATE_HEAD,
        "{}: head {head} against {theory}",
        run.name
    );
    (run, behind)
}

#[test]
fn o3_free_gate() {
    sluice(false);
}

#[test]
fn o3_drowned_gate() {
    let (run, behind) = sluice(true);
    let far = run.base.h()[60];
    let momentum = far * far + 2.0 * Q_GATE.powi(2) * (1.0 / far - 1.0 / OPENING) / G;
    let theory = momentum.sqrt();
    println!(
        "O3 drowned: A {behind:.5} m, from h_t {far:.5} m: {theory:.5} m ({:+.3} %)",
        100.0 * (behind / theory - 1.0)
    );
    assert!(behind > OPENING, "O3: the gate is not drowned, A {behind}");
    assert!(
        (behind / theory - 1.0).abs() <= GATE_DEPTH,
        "O3: A {behind} against {theory}"
    );
}

//! O10: dikes straight and oblique spilling into a free fall. O15: 200 openings
//! in a row on a falling bed, at equilibrium.

use crate::current::line;
use crate::law;
use crate::scene::{G, Gate, Random, Scene, worst};

/// O10: mean of the faces, and total over the projected length.
const DIKE: f64 = 0.03;
/// O15: departure of h against the initial one.
const GROWTH: f64 = 1.5;

/// `period` is the length after which the staircase repeats, `periods` the
/// number of them read around the middle of the dike.
fn dike(angle: f64, period: f64, periods: usize) {
    const N: usize = 40;
    const CREST: f64 = 14.8;
    let normal = [angle.cos(), angle.sin()];
    let middle = (normal[0] + normal[1]) * N as f64 / 2.0;
    let upstream = |k: usize| {
        let (x, y) = ((k % N) as f64 + 0.5, (k / N) as f64 + 0.5);
        normal[0] * x + normal[1] * y - middle <= 1e-9
    };
    let bed = (0..N * N).map(|k| if upstream(k) { 5.0 } else { 0.0 });
    let h = (0..N * N).map(|k| if upstream(k) { 10.0 } else { 0.0 });
    let mut scene = Scene::new(N, N, 1.0, bed.collect(), h.collect());
    line(&mut scene, normal, normal, CREST, 0.0);
    let name = format!("O10 dike at {:.1} deg", angle.to_degrees());
    let mut run = scene.start(&name);
    run.advance(12.0);
    let (h, (fx, fy)) = (run.base.h(), run.base.fluxes());
    // Total head of a cell, its velocity from the mean discharge of its faces.
    let total = |k: usize| {
        let (i, j) = (k % N, k / N);
        let west = j * (N + 1) + i;
        let u = (fx[west] + fx[west + 1]) / (2.0 * h[k]);
        let v = (fy[k] + fy[k + N]) / (2.0 * h[k]);
        h[k] + scene.bed[k] - CREST + (u * u + v * v) / (2.0 * G)
    };
    let length = period * periods as f64;
    let (mut ratios, mut discharge, mut expected, mut projected) = (Vec::new(), 0.0, 0.0, 0.0);
    for (gate, flow) in scene.gates.iter().zip(run.base.opening_flows()) {
        let [i, j] = gate.cell;
        let (x, y) = if gate.axis == 0 {
            (i as f64, j as f64 + 0.5)
        } else {
            (i as f64 + 0.5, j as f64)
        };
        let half = N as f64 / 2.0;
        let along = -normal[1] * (x - half) + normal[0] * (y - half) - 0.1234;
        if !(-length / 2.0..length / 2.0).contains(&along) {
            continue;
        }
        assert!(
            (x - half).abs() < 10.0 && (y - half).abs() < 10.0,
            "{name}: a face read near a side"
        );
        let (left, right) = gate.cells(N);
        let from = if upstream(left) { left } else { right };
        let q = law::free_fall(total(from));
        ratios.push(flow.abs() / (gate.n_a() * q));
        discharge += flow.abs();
        expected += gate.n_a() * q;
        projected += gate.n_a();
    }
    assert!(
        (projected - length).abs() < 1e-9,
        "{name}: trial invalid, projected {projected} for {length}"
    );
    let count = ratios.len() as f64;
    let mean = ratios.iter().sum::<f64>() / count;
    let whole = discharge / expected;
    println!(
        "{name}: {count} faces, mean ratio {mean:.4}, sum |F| over sum n_a q {whole:.4}, sum n_a q {expected:.5} m2/s"
    );
    assert!(expected > 0.0, "{name}: no head over the crest");
    assert!(
        (mean - 1.0).abs() <= DIKE && (whole - 1.0).abs() <= DIKE,
        "{name}: mean {mean}, total {whole}"
    );
}

#[test]
fn o10_straight() {
    dike(0.0, 1.0, 16);
}

#[test]
fn o10_at_45() {
    dike(std::f64::consts::FRAC_PI_4, std::f64::consts::SQRT_2, 12);
}

#[test]
fn o10_at_26() {
    dike(0.5_f64.atan(), 5.0_f64.sqrt(), 7);
}

/// `a - kappa U^2 / 2` for depth 1, bed falling by `slope` per cell.
fn residual(c: f64, slope: f64, speed: f64) -> f64 {
    let from = law::Side {
        h: 1.0,
        eta: 1.0,
        approach: c * speed,
    };
    let to = law::Side {
        h: 1.0,
        eta: 1.0 - slope,
        approach: 0.0,
    };
    let (t, a) = law::section(0.0, f64::INFINITY, c, from, to).expect("a wet opening");
    a - speed * speed / (2.0 * t * t)
}

/// Equilibrium root with `0 < c U <= sqrt(g)`.
fn equilibrium(c: f64, slope: f64) -> f64 {
    let (mut low, mut high) = (1e-3, G.sqrt() / c);
    // At c = 1 the root can be the critical speed itself, the end of the interval.
    assert!(residual(c, slope, low) > 0.0 && residual(c, slope, high) < 1e-12);
    for _ in 0..200 {
        let mid = (low + high) / 2.0;
        if residual(c, slope, mid) > 0.0 {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

fn cascade(c: f64, slope: f64, random: bool) {
    const N: usize = 201;
    let speed = equilibrium(c, slope);
    let off = residual(c, slope, speed);
    let bed: Vec<f64> = (0..N).map(|i| -slope * i as f64).collect();
    let r = &mut Random(15);
    let h: Vec<f64> = (0..N)
        .map(|i| {
            let noise = if random {
                r.between(-1.0, 1.0)
            } else if i % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            1.0 + 1e-6 * noise
        })
        .collect();
    let mut scene = Scene::channel(1.0, bed.clone(), h.clone());
    for face in 1..N {
        let gate = Gate {
            c,
            ..Gate::new(0, face, 0, bed[face - 1])
        };
        scene.gate(gate, speed);
    }
    let kind = if random { "random" } else { "alternating" };
    let name = format!("O15 c={c:.3} slope={slope} {kind}");
    let mut run = scene.start(&name);
    let window = 90..110;
    let departure = |h: &[f64]| {
        window
            .clone()
            .fold(0.0, |m, i| worst(m, (h[i] - 1.0).abs()))
    };
    let first = departure(&h);
    let mut largest = 0.0_f64;
    run.until(80.0 / (speed * c + 2.0 * G.sqrt()), |run| {
        largest = largest.max(departure(run.base.h()));
    });
    println!(
        "{name}: U {speed:.5}, Fr {:.3}, residual {off:.1e}, {} steps, largest departure {:.3} times the start, final {:.3}",
        c * speed / G.sqrt(),
        run.steps,
        largest / first,
        departure(run.base.h()) / first
    );
    assert!(off.abs() <= 1e-12, "{name}: equilibrium residual {off:e}");
    assert!(
        largest <= GROWTH * first,
        "{name}: departure {largest:e} from {first:e}"
    );
}

fn noises(c: f64, slope: f64) {
    rayon::join(|| cascade(c, slope, false), || cascade(c, slope, true));
}

#[test]
fn o15_c_eight_ninths() {
    noises(8.0 / 9.0, 0.1);
}

#[test]
fn o15_c_one() {
    noises(1.0, 0.25);
}

#[test]
fn o15_c_half() {
    noises(0.5, 0.25);
}

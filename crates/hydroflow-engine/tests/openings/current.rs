//! O5: a uniform current crosses openings unchanged, in a row, in a thin film
//! or along an oblique line. O14: a torrent at Froude 3 over a step up and down.

use hydroflow_engine::base::Side;

use crate::scene::{FREE, G, Gate, Random, Run, Scene, worst};

/// O5: relative gap of h, u, v and U.
const UNIFORM: f64 = 2e-5;
/// O5, thin film: relative gap of h and of the speeds.
const FILM: f64 = 1e-6;
/// O14: relative gap of the depth.
const TORRENT: f64 = 1e-3;

/// A current of depth `depth` along a row, entering with its speed.
fn current(cells: usize, depth: f64, speed: f64) -> Scene {
    let mut scene = Scene::channel(1.0, vec![0.0; cells], vec![depth; cells]);
    scene.u.fill(speed);
    scene.sides[0] = Side::Discharge {
        q: depth * speed,
        speed: Some(speed),
        rate: 0.0,
    };
    scene.sides[1] = Side::Free;
    scene
}

/// 300 cells, noise of 1e-6 on the depth, openings on `count` faces in a row,
/// 150 steps; the window stands away from both ends.
fn row(froude: f64, first: usize, count: usize) {
    let speed = froude * G.sqrt();
    let r = &mut Random(1);
    let mut scene = current(300, 1.0, speed);
    scene.h.iter_mut().for_each(|h| *h += 1e-6 * r.normal());
    for face in first..first + count {
        scene.gate(Gate::new(0, face, 0, 0.0), speed);
    }
    let name = format!("O5 Fr={froude} openings={count}");
    let mut run = scene.start(&name);
    let window = 120..210;
    let (mut dh, mut du, mut gate_du) = (0.0, 0.0, 0.0);
    for _ in 0..150 {
        run.step(FREE);
        for i in window.clone() {
            dh = worst(dh, (run.base.h()[i] - 1.0).abs());
            if !(first..first + count).contains(&i) {
                du = worst(du, (run.base.u()[i] / speed - 1.0).abs());
            }
        }
        for u in run.base.opening_speeds() {
            gate_du = worst(gate_du, (u / speed - 1.0).abs());
        }
    }
    let v = run.base.v().iter();
    let dv = v.fold(0.0, |m, v| worst(m, v.abs() / speed));
    println!("{name}: h {dh:.2e}, u {du:.2e}, v {dv:.2e}, U {gate_du:.2e}");
    let all = dh.max(du).max(dv).max(gate_du);
    assert!(all <= UNIFORM, "{name}: departs by {all:e}");
}

fn rows(froude: f64) {
    for (first, count) in [(150, 1), (150, 10), (140, 60)] {
        row(froude, first, count);
    }
}

#[test]
fn o5_row_fr03() {
    rows(0.3);
}

#[test]
fn o5_row_fr1() {
    rows(1.0);
}

#[test]
fn o5_row_fr3() {
    rows(3.0);
}

/// A film of 1e-10 m at Froude 40 000 through one full opening, 20 steps.
#[test]
fn o5_thin_film() {
    const DEPTH: f64 = 1e-10;
    let speed = 40_000.0 * (G * DEPTH).sqrt();
    let mut scene = current(100, DEPTH, speed);
    scene.gate(Gate::new(0, 50, 0, 0.0), speed);
    let mut run = scene.start("O5 film");
    for _ in 0..20 {
        run.step(FREE);
    }
    let gap = |values: &[f64], expected: f64| {
        values
            .iter()
            .fold(0.0, |m, x| worst(m, (x / expected - 1.0).abs()))
    };
    let dh = gap(run.base.h(), DEPTH);
    let u = run.base.u();
    // The face of an imposed discharge holds no speed, by convention.
    let du = gap(&u[1..50], speed).max(gap(&u[51..100], speed));
    let gate_du = gap(run.base.opening_speeds(), speed);
    println!("O5 film: speed {speed:.6} m/s, h {dh:.2e}, u {du:.2e}, U {gate_du:.2e}");
    assert!(
        dh.max(du).max(gate_du) < FILM,
        "O5 film: h {dh:e}, u {du:e}, U {gate_du:e}"
    );
}

const N: usize = 44;

/// Openings on the staircase of faces between the cells on both sides of the
/// line of normal `normal` through the middle of the grid, jets along `dir`.
pub fn line(scene: &mut Scene, normal: [f64; 2], dir: [f64; 2], bottom: f64, speed: f64) {
    let (nx, ny) = (scene.nx, scene.ny);
    let middle = (normal[0] * nx as f64 + normal[1] * ny as f64) / 2.0;
    // Ties of cells on the line go to the same side.
    let beyond = |i: usize, j: usize| {
        normal[0] * (i as f64 + 0.5) + normal[1] * (j as f64 + 0.5) - middle > 1e-9
    };
    for axis in 0..2 {
        for j in axis..ny {
            for i in (1 - axis)..nx {
                if beyond(i, j) != beyond(i - (1 - axis), j - axis) {
                    let gate = Gate {
                        dir,
                        ..Gate::new(axis, i, j, bottom)
                    };
                    let sign = if dir[axis] < 0.0 { -1.0 } else { 1.0 };
                    scene.gate(gate, sign * speed);
                }
            }
        }
    }
}

/// A uniform current of direction `angle + turn` through a line of normal
/// `angle`, the jets following the current.
fn oblique(angle: f64, turn: f64, froude: f64) {
    let unit = |a: f64| [a.to_radians().cos(), a.to_radians().sin()];
    let (normal, dir) = (unit(angle), unit(angle + turn));
    let speed = froude * G.sqrt();
    let mut scene = Scene::new(N, N, 1.0, vec![0.0; N * N], vec![1.0; N * N]);
    scene.u.fill(speed * dir[0]);
    scene.v.fill(speed * dir[1]);
    line(&mut scene, normal, dir, 0.0, speed);
    let name = format!("O5 line {angle} deg, current at {turn} deg, Fr={froude}");
    let mut run = scene.start(&name);
    let window = N / 2 - 4..N / 2 + 5;
    let (mut dh, mut du, mut gate_du, mut read) = (0.0, 0.0, 0.0, 0);
    let measure = |run: &Run| {
        let mut shut = [vec![false; (N + 1) * N], vec![false; N * (N + 1)]];
        for (gate, u) in run.scene.gates.iter().zip(run.base.opening_speeds()) {
            shut[gate.axis][gate.face(N)] = true;
            if gate.cell.iter().all(|c| window.contains(c)) {
                gate_du = worst(gate_du, (u / speed - 1.0).abs());
                read += 1;
            }
        }
        let fields = [run.base.u(), run.base.v()];
        for j in window.clone() {
            for i in window.clone() {
                dh = worst(dh, (run.base.h()[j * N + i] - 1.0).abs());
                for d in 0..2 {
                    let face = j * (N + 1 - d) + i;
                    if !shut[d][face] {
                        du = worst(du, (fields[d][face] / speed - dir[d]).abs());
                    }
                }
            }
        }
    };
    run.until(9.0 / (1.0 + speed + G.sqrt()), measure);
    println!(
        "{name}: h {dh:.2e}, u and v {du:.2e}, U {gate_du:.2e}, {} steps",
        run.steps
    );
    assert!(read > 0, "{name}: no opening in the window");
    let all = dh.max(du).max(gate_du);
    assert!(all <= UNIFORM, "{name}: departs by {all:e}");
}

fn lines(turn: f64) {
    for angle in [45.0, 20.0] {
        for froude in [0.3, 3.0] {
            oblique(angle, turn, froude);
        }
    }
}

#[test]
fn o5_lines_across_the_current() {
    lines(0.0);
}

#[test]
fn o5_lines_with_given_direction() {
    lines(30.0);
}

/// Torrent of 1 m at Froude 3; the bed changes by `step` at cell 300 of 330.
fn torrent(name: &str, step: f64, expected: f64) {
    let speed = 3.0 * G.sqrt();
    let mut scene = current(330, 1.0, speed);
    scene.bed[300..].fill(step);
    scene.gate(Gate::new(0, 300, 0, step.max(0.0)), speed);
    let mut run = scene.start(name);
    run.advance(15.0);
    let h = run.base.h();
    let off = |range: std::ops::Range<usize>, value: f64| {
        range.fold(0.0, |m, i| worst(m, (h[i] / value - 1.0).abs()))
    };
    let (upstream, downstream) = (off(0..300, 1.0), off(300..330, expected));
    println!(
        "{name}: h at 299, 300, 301: {:.5}, {:.5}, {:.5}; expected downstream {expected:.5}; worst gap upstream {upstream:.2e}, downstream {downstream:.2e}",
        h[299], h[300], h[301]
    );
    assert!(
        upstream <= TORRENT && downstream <= TORRENT,
        "{name}: upstream off by {upstream:e}, downstream by {downstream:e}"
    );
}

#[test]
fn o14_step_up() {
    // Supercritical root of h + q^2 / (2 g h^2) + 0.1 = 1 + q^2 / (2 g), q^2 = 9 g.
    let (mut low, mut high) = (1.0_f64, 9.0_f64.cbrt());
    for _ in 0..100 {
        let h = (low + high) / 2.0;
        if h + 4.5 / (h * h) + 0.1 > 5.5 {
            low = h;
        } else {
            high = h;
        }
    }
    torrent("O14 step up", 0.1, low);
}

#[test]
fn o14_step_down() {
    torrent("O14 step down", -0.5, 1.0);
}

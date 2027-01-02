//! D8: a uniform frictionless current of 1 m of water over a flat bed with a
//! perturbation of 1e-6 on the depth, either random noise or a smooth wave 20
//! cells long along the stream, aligned with the grid and at 45 degrees, over
//! 200 steps of the engine.
//!
//! Cells of 1 m. The sides upstream give the discharge and speed of the
//! current; downstream a level (Fr below 1) or a free outlet. The measured
//! window stands MARGIN cells from every side crossed by water. An aligned
//! current runs in a channel 16 cells wide between walls. At 45 degrees water
//! enters without its tangential velocity, which disturbs the sides strongly: a
//! run without perturbation proves that nothing reaches the window.

use crate::case::{Case, Edge, FREE, State, Watch, start};
use crate::d3::Random;
use crate::physics::G;

const AMPLITUDE: f64 = 1e-6;
/// Length of the smooth wave, in cells.
const WAVE: f64 = 20.0;
const STEPS: usize = 200;
/// Length of the measured window, in cells, and its distance to crossed sides
/// (SOCLE-3 asks for 200 at least).
const WINDOW: usize = 40;
const MARGIN: usize = 220;
const CHANNEL: usize = 16;
/// D8: between the start and step 200 the measure stays under this many times
/// its start; at step 200 it is at most its start.
const PEAK: f64 = 20.0;
/// Largest departure of the unperturbed run: the sides must stay away.
const UNDISTURBED: f64 = 1e-8;

struct Flow {
    case: Case,
    /// Velocity components of the current.
    speed: [f64; 2],
    /// Rows of the measured window.
    rows: std::ops::Range<usize>,
}

fn current(froude: f64, oblique: bool) -> Flow {
    let total = froude * G.sqrt();
    let speed = if oblique {
        [total * std::f64::consts::FRAC_1_SQRT_2; 2]
    } else {
        [total, 0.0]
    };
    let nx = WINDOW + 2 * MARGIN;
    let ny = if oblique { nx } else { CHANNEL };
    let mut case = Case::new(nx, ny, 1.0, vec![0.0; nx * ny], vec![1.0; nx * ny]);
    case.u.fill(speed[0]);
    case.v.fill(speed[1]);
    // The speed of a level side is positive inwards.
    let outlet = |v: f64| {
        if froude < 1.0 {
            Edge::Level {
                eta: 1.0,
                speed: -v,
            }
        } else {
            Edge::Free
        }
    };
    let inlet = |v: f64| Edge::Discharge {
        q: v,
        speed: Some(v),
    };
    case.sides[0] = inlet(speed[0]);
    case.sides[1] = outlet(speed[0]);
    if oblique {
        case.sides[2] = inlet(speed[1]);
        case.sides[3] = outlet(speed[1]);
    }
    let rows = if oblique {
        MARGIN..MARGIN + WINDOW
    } else {
        0..ny
    };
    Flow { case, speed, rows }
}

/// Sum of g dh^2 + h (du^2 + dv^2) over the window, with the velocities of the
/// low faces of each cell, and the largest departure in any of them.
fn departure(flow: &Flow, state: &State) -> (f64, f64) {
    let nx = flow.case.nx;
    let (mut sum, mut worst) = (0.0, 0.0_f64);
    for j in flow.rows.clone() {
        for i in MARGIN..MARGIN + WINDOW {
            let h = state.h[j * nx + i];
            let dh = h - 1.0;
            let du = state.u[j * (nx + 1) + i] - flow.speed[0];
            let dv = state.v[j * nx + i] - flow.speed[1];
            sum += G * dh * dh + h * (du * du + dv * dv);
            worst = worst.max(dh.abs()).max(du.abs()).max(dv.abs());
        }
    }
    (sum, worst)
}

#[derive(Clone, Copy, Debug)]
enum Perturbation {
    Noise,
    Wave,
}

fn perturbed(flow: &Flow, kind: Perturbation) -> Case {
    let mut case = flow.case.clone();
    let r = &mut Random(8);
    let nx = case.nx;
    let [u, v] = flow.speed;
    let (along_x, along_y) = (u / u.hypot(v), v / u.hypot(v));
    for (k, h) in case.h.iter_mut().enumerate() {
        let shape = match kind {
            Perturbation::Noise => r.between(-1.0, 1.0),
            Perturbation::Wave => {
                let (x, y) = ((k % nx) as f64 + 0.5, (k / nx) as f64 + 0.5);
                (std::f64::consts::TAU * (x * along_x + y * along_y) / WAVE).sin()
            }
        };
        *h *= 1.0 + AMPLITUDE * shape;
    }
    case
}

fn history(name: &str, mut watch: Watch, flow: &Flow) -> Vec<(f64, f64)> {
    let mut out = vec![departure(flow, &watch.state)];
    for _ in 0..STEPS {
        if let Err(e) = watch.step(FREE) {
            panic!("{name}: {e}");
        }
        out.push(departure(flow, &watch.state));
    }
    out
}

fn judge(froude: f64, oblique: bool, kind: Perturbation) {
    let flow = current(froude, oblique);
    let name = format!("D8 Fr={froude} oblique={oblique} {kind:?}");
    let (quiet, moved) = rayon::join(
        || history(&name, start(&name, &flow.case), &flow),
        || history(&name, start(&name, &perturbed(&flow, kind)), &flow),
    );
    let disturbed = quiet.iter().skip(1).fold(0.0_f64, |m, d| m.max(d.1));
    assert!(
        disturbed <= UNDISTURBED,
        "{name}: trial invalid, the sides disturb the window by {disturbed:e}"
    );
    let first = moved[0].0;
    let largest = moved.iter().fold(0.0_f64, |m, d| m.max(d.0));
    let last = moved[STEPS].0;
    println!(
        "{name}: start {first:.3e}, peak {:.2} times, step 200 {:.2e} times",
        largest / first,
        last / first
    );
    assert!(
        largest <= PEAK * first,
        "{name}: perturbation reaches {largest:e} from {first:e}"
    );
    assert!(
        last <= first,
        "{name}: perturbation {last:e} at step 200 from {first:e}"
    );
}

#[test]
fn d8_aligned_fr03() {
    judge(0.3, false, Perturbation::Noise);
}

#[test]
fn d8_aligned_fr1() {
    judge(1.0, false, Perturbation::Noise);
}

#[test]
fn d8_aligned_fr3() {
    judge(3.0, false, Perturbation::Noise);
}

#[test]
fn d8_oblique_fr03() {
    judge(0.3, true, Perturbation::Noise);
}

#[test]
fn d8_oblique_fr1() {
    judge(1.0, true, Perturbation::Noise);
}

#[test]
fn d8_oblique_fr3() {
    judge(3.0, true, Perturbation::Noise);
}

#[test]
fn d8_wave_aligned_fr03() {
    judge(0.3, false, Perturbation::Wave);
}

#[test]
fn d8_wave_aligned_fr1() {
    judge(1.0, false, Perturbation::Wave);
}

#[test]
fn d8_wave_aligned_fr3() {
    judge(3.0, false, Perturbation::Wave);
}

#[test]
fn d8_wave_oblique_fr03() {
    judge(0.3, true, Perturbation::Wave);
}

#[test]
fn d8_wave_oblique_fr1() {
    judge(1.0, true, Perturbation::Wave);
}

#[test]
fn d8_wave_oblique_fr3() {
    judge(3.0, true, Perturbation::Wave);
}

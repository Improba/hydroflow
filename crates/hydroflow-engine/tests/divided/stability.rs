//! G12: a uniform current with a perturbation of 1e-6, on 48 x 48 periodic cells of which 16 x 16
//! are divided once, over the time of 200 steps of the undivided grid. At every step the sum of
//! `g dh^2` over the cells and `h (du^2 + dv^2)` over the faces stays under 20 times its start, and
//! it ends at most at its start. These are the criteria of D8, for the base scheme.

use hydroflow_engine::divided::{Divided, Mesh};

use crate::tools::{FREE, G, Noise, closed, current, mesh, middle};

const COUNT: usize = 48;
const AMPLITUDE: f64 = 1e-6;
const PEAK: f64 = 20.0;

#[derive(Clone, Copy, Debug)]
enum Shape {
    /// On the depth of every cell.
    Everywhere(u64),
    /// On depths and speeds, within two cells on each side of the change of size.
    Transition(u64),
    /// The periodic wave nearest to 20 cells along the current.
    Wave,
}

const SHAPES: [Shape; 5] = [
    Shape::Everywhere(1),
    Shape::Everywhere(2),
    Shape::Transition(1),
    Shape::Transition(2),
    Shape::Wave,
];

/// Signed distance of a place to the edge of the divided square, positive outside, by the largest
/// of both coordinates, m.
fn outside([x, y]: [f64; 2]) -> f64 {
    (x - 24.0).abs().max((y - 24.0).abs()) - 8.0
}

/// Whether a cell lies within two cells of its own size of the change of size.
fn near(mesh: &Mesh, cell: usize) -> bool {
    let cell = &mesh.cells()[cell];
    outside(mesh.centre(cell)).abs() < 2.0 * mesh.size(cell)[0]
}

/// Depths and speeds added to the current.
fn perturbation(mesh: &Mesh, shape: Shape, angle: f64) -> (Vec<f64>, Vec<f64>) {
    let (cells, faces) = (mesh.cells().len(), mesh.faces().len());
    let mut still = vec![0.0; faces];
    match shape {
        Shape::Everywhere(draw) => {
            let mut noise = Noise(12_000 + draw);
            let depths = (0..cells).map(|_| AMPLITUDE * noise.between(-1.0, 1.0));
            (depths.collect(), still)
        }
        Shape::Transition(draw) => {
            let mut noise = Noise(12_100 + draw);
            let mut value = |inside: bool| {
                let value = AMPLITUDE * noise.between(-1.0, 1.0);
                if inside { value } else { 0.0 }
            };
            let depths = (0..cells).map(|k| value(near(mesh, k))).collect();
            for (speed, face) in still.iter_mut().zip(mesh.faces()) {
                *speed = value(face.cells.iter().all(|k| near(mesh, *k)));
            }
            (depths, still)
        }
        Shape::Wave => {
            let [m, n] = match angle {
                0.0 => [2.0, 0.0],
                30.0 => [2.0, 1.0],
                _ => [2.0, 2.0],
            };
            let depth = |[x, y]: [f64; 2]| {
                AMPLITUDE * (std::f64::consts::TAU * (m * x + n * y) / COUNT as f64).cos()
            };
            let centres = mesh.cells().iter().map(|c| mesh.centre(c));
            (centres.map(depth).collect(), still)
        }
    }
}

/// Energy of the gap to the current in each cell, half of that of a face in each of its cells.
fn energies(run: &Divided, speeds: &[f64]) -> Vec<f64> {
    let mesh = run.mesh();
    let mean = run.volume() / mesh.areas().iter().sum::<f64>();
    let water = run.h().iter().zip(mesh.areas());
    let mut energies: Vec<f64> = water.map(|(h, a)| G * (h - mean).powi(2) * a).collect();
    let faces = mesh.faces().iter().zip(mesh.face_areas());
    for ((face, area), (u, current)) in faces.zip(run.speeds().iter().zip(speeds)) {
        let [a, b] = face.cells;
        let moving = 0.5 * (run.h()[a] + run.h()[b]) * (u - current).powi(2) * area;
        energies[a] += 0.5 * moving;
        energies[b] += 0.5 * moving;
    }
    energies
}

/// Shares of the energy far outside, within two large cells outside, within one metre inside and
/// further inside, then the cell that holds most.
fn places(mesh: &Mesh, energies: &[f64]) -> String {
    let mut parts = [0.0; 4];
    for (cell, energy) in mesh.cells().iter().zip(energies) {
        let part = match outside(mesh.centre(cell)) {
            d if d > 2.0 => 0,
            d if d > 0.0 => 1,
            d if d > -1.0 => 2,
            _ => 3,
        };
        parts[part] += energy;
    }
    let sum: f64 = parts.iter().sum();
    let parts = parts.map(|part| format!("{:.0}%", 100.0 * part / sum));
    let most = (0..energies.len()).max_by(|a, b| energies[*a].total_cmp(&energies[*b]));
    let centre = mesh.centre(&mesh.cells()[most.unwrap()]);
    format!(
        "far, near, edge inside, inside: {}; most at {centre:?}",
        parts.join(" ")
    )
}

/// Run a case, print it, and tell whether it holds.
fn held(levels: &[u32], froude: f64, angle: f64, shape: Shape) -> bool {
    let whole = mesh(COUNT, COUNT, 1.0, &[0; COUNT * COUNT], true);
    let (cells, speeds) = (whole.cells().len(), current(&whole, froude, angle));
    let mut whole = closed(whole, vec![0.0; cells], 0.0, vec![1.0; cells], Some(speeds));
    let end = 200.0 * whole.step(FREE).unwrap().dt;

    let mesh = mesh(COUNT, COUNT, 1.0, levels, true);
    let speeds = current(&mesh, froude, angle);
    let (dh, du) = perturbation(&mesh, shape, angle);
    let h: Vec<f64> = dh.iter().map(|dh| 1.0 + dh).collect();
    let start = speeds.iter().zip(&du).map(|(u, du)| u + du).collect();
    let mut run = closed(mesh, vec![0.0; h.len()], 0.0, h, Some(start));
    let total = |energies: &[f64]| energies.iter().sum::<f64>();
    let mut curve = vec![total(&energies(&run, &speeds))];
    let (mut left, mut peak) = (end, (0, energies(&run, &speeds)));
    while left > 0.0 {
        let info = run.step(left).unwrap();
        left = if info.dt == left { 0.0 } else { left - info.dt };
        let energies = energies(&run, &speeds);
        curve.push(total(&energies));
        if curve[curve.len() - 1] > curve[peak.0] {
            peak = (curve.len() - 1, energies);
        }
    }
    let steps = curve.len() - 1;
    let ratio = |k: usize| curve[k] / curve[0];
    let held = ratio(peak.0) <= PEAK && ratio(steps) <= 1.0;
    println!(
        "G12 Froude {froude}, {angle} degrees, {shape:?}: start {:.2e}, highest x {:.3} at step {} \
         of {steps}, end x {:.2e} {}",
        curve[0],
        ratio(peak.0),
        peak.0,
        ratio(steps),
        if held { "held" } else { "MISSED" }
    );
    if !held {
        let shown: Vec<_> = (0..=20)
            .map(|k| format!("{:.2e}", ratio(k * steps / 20)))
            .collect();
        println!("  curve at 21 even steps: {}", shown.join(" "));
        println!("  highest, {}", places(run.mesh(), &peak.1));
        println!("  end, {}", places(run.mesh(), &energies(&run, &speeds)));
    }
    held
}

fn all_held(levels: &[u32], froude: f64, angle: f64) -> bool {
    (SHAPES.iter()).fold(true, |all, shape| {
        held(levels, froude, angle, *shape) && all
    })
}

/// One test per current, so that they can run side by side.
macro_rules! bounded {
    ($($name:ident: $froude:literal, $angle:literal;)*) => {$(
        #[test]
        fn $name() {
            assert!(all_held(&middle(COUNT), $froude, $angle));
        }
    )*};
}

bounded! {
    g12_froude_03_at_0_degrees: 0.3, 0.0;
    g12_froude_03_at_30_degrees: 0.3, 30.0;
    g12_froude_03_at_45_degrees: 0.3, 45.0;
    g12_froude_1_at_0_degrees: 1.0, 0.0;
    g12_froude_1_at_30_degrees: 1.0, 30.0;
    g12_froude_1_at_45_degrees: 1.0, 45.0;
    g12_froude_3_at_0_degrees: 3.0, 0.0;
    g12_froude_3_at_30_degrees: 3.0, 30.0;
    g12_froude_3_at_45_degrees: 3.0, 45.0;
}

#[test]
#[ignore = "for information: the same cases without division"]
fn g12_undivided() {
    for froude in [0.3, 1.0, 3.0] {
        for angle in [0.0, 30.0, 45.0] {
            all_held(&[0; COUNT * COUNT], froude, angle);
        }
    }
}

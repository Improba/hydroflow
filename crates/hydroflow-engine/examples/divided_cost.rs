//! G9: cost of a grid divided in places against the number of cells times the number of steps.
//!
//! divided_cost [REPEATS]
//! One thread: keep it on one core (`taskset -c 12`) where cores differ. A bump of water spreads for
//! 4 s over 96 x 96 cells of 1 m, with friction. Ten by ten of them are divided twice, with one band
//! in between. Medians of alternating runs are compared.
//! The process fails beyond 30% of the prediction. The regular scheme is timed for information.

use std::{env, process::ExitCode, time::Instant};

use hydroflow_engine::base::{Base, Grid, Setup as BaseSetup, Side};
use hydroflow_engine::divided::{Divided, Mesh, Setup};

const N: usize = 96;
const END: f64 = 4.0;
/// G9: largest gap to the prediction.
const LIMIT: f64 = 0.3;
const GRID: Grid = Grid {
    nx: N,
    ny: N,
    dx: 1.0,
};

fn levels() -> Vec<u32> {
    let within = |k: usize, low: usize, high: usize| {
        (low..high).contains(&(k % N)) && (low..high).contains(&(k / N))
    };
    (0..N * N)
        .map(|k| u32::from(within(k, 39, 51)) + u32::from(within(k, 40, 50)))
        .collect()
}

fn bump([x, y]: [f64; 2]) -> f64 {
    1.0 + 0.1 * (-((x - 48.0).powi(2) + (y - 48.0).powi(2)) / 50.0).exp()
}

/// Seconds, steps and cells of a run on the mesh.
fn divided(levels: &[u32]) -> (f64, usize, usize) {
    let mesh = Mesh::new(GRID, levels, [false; 2]).unwrap();
    let h: Vec<f64> = mesh.cells().iter().map(|c| bump(mesh.centre(c))).collect();
    let cells = h.len();
    let setup = Setup {
        mesh,
        bed: vec![0.0; cells],
        manning: vec![0.03; cells],
        sides: GRID.whole([Side::Wall; 4]),
    };
    let mut run = Divided::new(setup, h, None).unwrap();
    let start = Instant::now();
    let steps = run.advance(END).unwrap().len();
    (start.elapsed().as_secs_f64(), steps, cells)
}

/// The same on the regular scheme.
fn regular() -> (f64, usize, usize) {
    let h = (0..N * N)
        .map(|k| bump([(k % N) as f64 + 0.5, (k / N) as f64 + 0.5]))
        .collect();
    let setup = BaseSetup {
        grid: GRID,
        bed: vec![0.0; N * N],
        manning: vec![0.03; N * N],
        sides: GRID.whole([Side::Wall; 4]),
    };
    let mut run = Base::new(setup, h, None, None).unwrap();
    let start = Instant::now();
    let steps = run.advance(END).unwrap().len();
    (start.elapsed().as_secs_f64(), steps, N * N)
}

fn main() -> ExitCode {
    let repeats = env::args()
        .nth(1)
        .map_or(15, |n| n.parse().expect("a number of repeats"));
    // The divided scheme has one thread anyway.
    let pool = rayon::ThreadPoolBuilder::new().num_threads(1).build();
    let pool = pool.expect("a pool of one thread");
    let (whole, none) = (levels(), vec![0; N * N]);
    let names = ["divided", "same, undivided", "regular scheme"];
    let mut runs: [Vec<(f64, usize, usize)>; 3] = Default::default();
    for _ in 0..repeats {
        runs[0].push(divided(&whole));
        runs[1].push(divided(&none));
        runs[2].push(pool.install(regular));
    }
    let medians = runs.map(|mut all| {
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all[all.len() / 2]
    });
    for (name, (seconds, steps, cells)) in names.iter().zip(&medians) {
        let each = 1e9 * seconds / (steps * cells) as f64;
        println!(
            "{name}: {:.2} ms, {steps} steps, {cells} cells, {each:.0} ns per cell and step",
            1000.0 * seconds
        );
    }
    let work = |k: usize| (medians[k].1 * medians[k].2) as f64;
    let (ratio, predicted) = (medians[0].0 / medians[1].0, work(0) / work(1));
    let gap = ratio / predicted - 1.0;
    println!(
        "G9: time x {ratio:.2}, predicted {predicted:.2}, gap {:+.0}%, limit 30%",
        100.0 * gap
    );
    println!(
        "Undivided, the mesh costs {:.2} times the regular scheme",
        medians[1].0 / medians[2].0
    );
    if gap.abs() <= LIMIT {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

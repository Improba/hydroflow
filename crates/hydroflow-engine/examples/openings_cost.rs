//! O12: cost of 200 opening faces in the valley of D6, against the same flood
//! without any, on the explicit base engine.
//!
//! openings_cost [END_S] [THREADS]
//! Defaults: 200 s, and both 1 and 6 threads as for D6. Each run is timed three
//! times, alternating, and the shortest is kept. The process fails on any engine
//! error, a negative depth or a ratio above 1.1.

use hydroflow_engine::base::{Base, Grid, Opening, Setup, Side};
use std::{env, error::Error, f64::consts::TAU, process::ExitCode, time::Instant};

const NX: usize = 400;
const NY: usize = 120;
const DX: f64 = 5.0;
const N: f64 = 0.035;
/// Four cross sections of the valley floor, as face columns.
const SECTIONS: [usize; 4] = [70, 90, 110, 130];
const FACES: usize = 50;
/// O12: at most this many times the cost without openings.
const RATIO_LIMIT: f64 = 1.1;

/// Middle of the valley at the distance `x`.
fn thalweg(x: f64) -> f64 {
    NY as f64 * DX / 2.0 + 80.0 * (TAU * x / 800.0).sin()
}

/// The valley of D6: bed and reservoir.
fn valley() -> (Vec<f64>, Vec<f64>) {
    let (mut bed, mut h) = (Vec::new(), Vec::new());
    for j in 0..NY {
        for i in 0..NX {
            let (x, y) = ((i as f64 + 0.5) * DX, (j as f64 + 0.5) * DX);
            let z = 0.01 * (NX as f64 * DX - x) + 0.04 * (y - thalweg(x)).abs();
            let level = 0.01 * (NX as f64 * DX - 300.0) + 6.0;
            bed.push(z);
            h.push(if x < 300.0 { (level - z).max(0.0) } else { 0.0 });
        }
    }
    (bed, h)
}

/// Full openings on the floor of the valley, so that the flood changes little.
fn openings(bed: &[f64]) -> Vec<Opening> {
    let mut out = Vec::new();
    for i in SECTIONS {
        let first = (thalweg(i as f64 * DX) / DX) as usize - FACES / 2;
        for j in first..first + FACES {
            out.push(Opening {
                axis: 0,
                cell: [i, j],
                bottom: bed[j * NX + i - 1].max(bed[j * NX + i]),
                top: f64::INFINITY,
                coefficient: 1.0,
                direction: [1.0, 0.0],
            });
        }
    }
    out
}

struct Run {
    seconds: f64,
    steps: usize,
    lowest: f64,
    passing: usize,
}

fn run(end: f64, threads: usize, open: bool) -> Result<Run, Box<dyn Error>> {
    let (bed, h) = valley();
    let list = if open { openings(&bed) } else { Vec::new() };
    let grid = Grid {
        nx: NX,
        ny: NY,
        dx: DX,
    };
    let setup = Setup {
        grid,
        bed,
        manning: vec![N; NX * NY],
        sides: grid.whole([Side::Wall, Side::Free, Side::Wall, Side::Wall]),
    };
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()?;
    let result: Result<Run, String> = pool.install(|| {
        let start = Instant::now();
        let mut base = if open {
            Base::with_openings(setup, h, None, None, list, None)?
        } else {
            Base::new(setup, h, None, None)?
        };
        let steps = base.advance(end)?.len();
        let seconds = start.elapsed().as_secs_f64();
        let passing = if open {
            base.opening_flows().iter().filter(|&&q| q != 0.0).count()
        } else {
            0
        };
        Ok(Run {
            seconds,
            steps,
            lowest: base.h().iter().fold(0.0_f64, |m, &d| m.min(d)),
            passing,
        })
    });
    Ok(result?)
}

fn compare(end: f64, threads: usize) -> Result<bool, Box<dyn Error>> {
    let mut best = [f64::INFINITY; 2];
    let mut steps = [0; 2];
    let (mut passing, mut lowest) = (0, 0.0_f64);
    for _ in 0..3 {
        for (k, open) in [false, true].into_iter().enumerate() {
            let one = run(end, threads, open)?;
            best[k] = best[k].min(one.seconds);
            steps[k] = one.steps;
            passing = passing.max(one.passing);
            lowest = lowest.min(one.lowest);
        }
    }
    let ratio = best[1] / best[0];
    println!(
        "O12 threads={threads} end_s={end}: without steps={} time_s={:.3}; with {} opening faces ({passing} passing water) steps={} time_s={:.3}",
        steps[0],
        best[0],
        SECTIONS.len() * FACES,
        steps[1],
        best[1]
    );
    println!(
        "O12 threads={threads} cost ratio={ratio:.3} (limit {RATIO_LIMIT}), lowest depth={lowest:e}"
    );
    Ok(ratio <= RATIO_LIMIT && lowest >= 0.0 && passing > 0)
}

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let end: f64 = args.first().map_or(Ok(200.0), |v| v.parse())?;
    let threads = match args.get(1) {
        Some(v) => vec![v.parse()?],
        None => vec![1, 6],
    };
    let mut held = true;
    for threads in threads {
        held &= compare(end, threads)?;
    }
    Ok(if held {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

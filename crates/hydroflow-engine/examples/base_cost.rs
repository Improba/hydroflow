//! D6: cost of the explicit base engine against the first-order scheme for a
//! flood on dry ground in a synthetic valley, over the same simulated time.
//!
//! base_cost [END_S] [THREADS]
//! Defaults: 200 s, and both 1 and 6 threads as SOCLE-3 asks. The process fails
//! on any engine error, a negative depth or a ratio above 5.

use hydroflow_engine::base::{Base, Grid, Setup, Side};
use hydroflow_engine::solver2d::integrate_threaded_with_workers;
use hydroflow_model::hydraulic::{
    Boundaries, Boundary, HydraulicStudy, Manning, Roughness, Scheme, Stop,
};
use std::{env, error::Error, f64::consts::TAU, process::ExitCode, time::Instant};

const NX: usize = 400;
const NY: usize = 120;
const DX: f64 = 5.0;
const N: f64 = 0.035;
/// D6: at most this many times the cost of the first-order scheme.
const RATIO_LIMIT: f64 = 5.0;

/// A meandering V-shaped valley falling 1 % eastwards, with a reservoir of up
/// to 6 m over its first 300 m and dry ground below.
fn valley() -> (Vec<f64>, Vec<f64>) {
    let (mut bed, mut h) = (Vec::new(), Vec::new());
    for j in 0..NY {
        for i in 0..NX {
            let (x, y) = ((i as f64 + 0.5) * DX, (j as f64 + 0.5) * DX);
            let middle = NY as f64 * DX / 2.0 + 80.0 * (TAU * x / 800.0).sin();
            let z = 0.01 * (NX as f64 * DX - x) + 0.04 * (y - middle).abs();
            let level = 0.01 * (NX as f64 * DX - 300.0) + 6.0;
            bed.push(z);
            h.push(if x < 300.0 { (level - z).max(0.0) } else { 0.0 });
        }
    }
    (bed, h)
}

struct Run {
    seconds: f64,
    steps: u64,
    h: Vec<f64>,
}

fn first_order(end: f64, threads: usize) -> Result<Run, Box<dyn Error>> {
    let (bed, h) = valley();
    let study = HydraulicStudy {
        schema_version: 1,
        nx: NX,
        ny: NY,
        dx: DX,
        dy: DX,
        gravity: 9.81,
        cfl: 0.9,
        dry_depth: 1e-6,
        bed,
        h,
        qx: vec![0.0; NX * NY],
        qy: vec![0.0; NX * NY],
        manning: Some(Manning {
            default: Roughness {
                n: N,
                source: "Synthetic cost case".into(),
            },
            zones: vec![],
            zone_ids: vec![],
        }),
        scheme: Some(Scheme::FirstOrder {}),
        boundaries: Some(Boundaries {
            west: Boundary::Wall,
            east: Boundary::Outflow,
            south: Boundary::Wall,
            north: Boundary::Wall,
        }),
        structures: vec![],
        division: None,
        stop: Stop::Time(end),
    };
    study.validate()?;
    let mut run = Run {
        seconds: 0.0,
        steps: 0,
        h: Vec::new(),
    };
    let start = Instant::now();
    integrate_threaded_with_workers(
        &study,
        None,
        None,
        threads,
        |step, time, [h, _, _], _, _, _| {
            run.steps = step;
            if time == end {
                run.h = h.to_vec();
            }
            Ok(true)
        },
    )?;
    run.seconds = start.elapsed().as_secs_f64();
    Ok(run)
}

fn explicit(end: f64, threads: usize) -> Result<(Run, u64), Box<dyn Error>> {
    let (bed, h) = valley();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()?;
    let result: Result<(Run, u64), String> = pool.install(|| {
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
        let start = Instant::now();
        let mut base = Base::new(setup, h, None, None)?;
        let steps = base.advance(end)?;
        let run = Run {
            seconds: start.elapsed().as_secs_f64(),
            steps: steps.len() as u64,
            h: base.h().to_vec(),
        };
        Ok((run, steps.iter().map(|s| u64::from(s.redone)).sum()))
    });
    Ok(result?)
}

/// Stored water, wet area above 0.1 m and the furthest such cell eastwards.
fn summary(h: &[f64]) -> (f64, f64, f64) {
    let volume = h.iter().sum::<f64>() * DX * DX;
    let wet = h.iter().filter(|&&d| d > 0.1).count() as f64 * DX * DX;
    let front = h
        .iter()
        .enumerate()
        .filter(|&(_, &d)| d > 0.1)
        .map(|(k, _)| (k % NX) as f64 * DX + DX / 2.0)
        .fold(0.0, f64::max);
    (volume, wet, front)
}

/// Both engines on the same number of threads; true when the limits hold.
fn compare(end: f64, threads: usize) -> Result<bool, Box<dyn Error>> {
    let old = first_order(end, threads)?;
    println!(
        "D6 cells={} end_s={end} threads={threads} first_order: steps={} time_s={:.2}",
        NX * NY,
        old.steps,
        old.seconds
    );
    let (new, redone) = explicit(end, threads)?;
    let ratio = new.seconds / old.seconds;
    println!(
        "D6 base: steps={} redone={redone} time_s={:.2}",
        new.steps, new.seconds
    );
    for (name, h) in [("first_order", &old.h), ("base", &new.h)] {
        let (volume, wet, front) = summary(h);
        println!("D6 {name}: volume_m3={volume:.1} wet_m2={wet:.0} front_m={front:.1}");
    }
    let lowest = new.h.iter().fold(0.0_f64, |m, &d| m.min(d));
    println!(
        "D6 threads={threads} cost ratio={ratio:.2} (limit {RATIO_LIMIT}), lowest depth={lowest:e}"
    );
    Ok(ratio <= RATIO_LIMIT && lowest >= 0.0)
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

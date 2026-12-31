//! D6: cost of the implicit base engine against the first-order scheme for a
//! flood on dry ground in a synthetic valley, over the same simulated time.
//!
//! base_cost [END_S] [THREADS] [DT_S]
//! Defaults: 300 s, 5 threads.
//! DT_S defaults to the mean step of the first-order run, the same number of
//! steps for both. The process fails on any engine failure or a ratio above 5.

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

struct Implicit {
    run: Run,
    halved: u64,
    newton: usize,
    linear: usize,
}

fn implicit(end: f64, dt: f64, threads: usize) -> Result<Implicit, Box<dyn Error>> {
    let (bed, h) = valley();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()?;
    let result: Result<Implicit, String> = pool.install(|| {
        let setup = Setup {
            grid: Grid {
                nx: NX,
                ny: NY,
                dx: DX,
            },
            bed,
            manning: vec![N; NX * NY],
            sides: [Side::Wall, Side::Free, Side::Wall, Side::Wall],
            sigma: [0.64, 1.0],
        };
        let start = Instant::now();
        let mut base = Base::new(setup, h, None, None)?;
        let steps = (end / dt - 1e-9).ceil().max(1.0) as u64;
        let step = end / steps as f64;
        let (mut taken, mut newton, mut linear) = (0, 0, 0);
        for k in 0..steps {
            let pieces = base.advance(step).map_err(|e| {
                format!(
                    "NotConverged at step {k}: time={} dt={:e} residual={:e}",
                    e.time, e.dt, e.residual
                )
            })?;
            taken += pieces.len() as u64;
            newton += pieces.iter().map(|p| p.newton).sum::<usize>();
            linear += pieces.iter().map(|p| p.linear).sum::<usize>();
        }
        Ok(Implicit {
            run: Run {
                seconds: start.elapsed().as_secs_f64(),
                steps: taken,
                h: base.h().to_vec(),
            },
            halved: taken - steps,
            newton,
            linear,
        })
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

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let end: f64 = args.first().map_or(Ok(300.0), |v| v.parse())?;
    let threads: usize = args.get(1).map_or(Ok(5), |v| v.parse())?;
    let old = first_order(end, threads)?;
    let dt: f64 = match args.get(2) {
        Some(v) => v.parse()?,
        None => end / old.steps as f64,
    };
    println!(
        "D6 cells={} end_s={end} threads={threads} first_order: steps={} time_s={:.2}",
        NX * NY,
        old.steps,
        old.seconds
    );
    let new = implicit(end, dt, threads)?;
    let ratio = new.run.seconds / old.seconds;
    println!(
        "D6 base: dt_s={dt:.4} substeps={} halved={} newton={} linear={} time_s={:.2}",
        new.run.steps, new.halved, new.newton, new.linear, new.run.seconds
    );
    for (name, h) in [("first_order", &old.h), ("base", &new.run.h)] {
        let (volume, wet, front) = summary(h);
        println!("D6 {name}: volume_m3={volume:.1} wet_m2={wet:.0} front_m={front:.1}");
    }
    let lowest = new.run.h.iter().fold(0.0_f64, |m, &d| m.min(d));
    println!("D6 cost ratio={ratio:.2} (limit 5), lowest depth={lowest:e}");
    Ok(if ratio <= 5.0 && lowest >= 0.0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

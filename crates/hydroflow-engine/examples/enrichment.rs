//! Smooth waves of docs/science/local-enrichment.md through the production engine.
//!
//! enrichment CASE LEVEL OUT [DX] [THREADS]   CASE: bar | shoal | flat
//! LEVEL: first | sw | a threshold, zero enriching all deep water
//! OUT.csv receives time then the water level at five probes.

use hydroflow_engine::solver2d::integrate_threaded_with_workers;
use hydroflow_model::hydraulic::{Enrichment, HydraulicStudy, Scheme, Stop};
use std::{env, error::Error, fmt::Write, fs, time::Instant};

const DEPTH: f64 = 10.0;

fn smooth(x: f64, a: f64, b: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [case, level, out, rest @ ..] = &args[..] else {
        return Err("usage: enrichment CASE LEVEL OUT [DX] [THREADS]".into());
    };
    let wide = case == "shoal";
    let dx: f64 = rest
        .first()
        .map_or(Ok(if wide { 4.0 } else { 1.0 }), |v| v.parse())?;
    let threads: usize = rest.get(1).map_or(Ok(1), |v| v.parse())?;
    let (nx, ny) = (
        (3000.0 / dx) as usize,
        if wide { (400.0 / dx) as usize } else { 1 },
    );
    let scheme = match level.as_str() {
        "first" => Scheme::FirstOrder {},
        "sw" => Scheme::SecondOrder { enrichment: None },
        value => Scheme::SecondOrder {
            enrichment: Some(Enrichment {
                threshold: value.parse()?,
            }),
        },
    };
    let g = 9.81_f64;
    let (mut bed, mut h, mut qx) = (vec![], vec![], vec![]);
    for c in 0..nx * ny {
        let x = ((c % nx) as f64 + 0.5) * dx;
        let y = ((c / nx) as f64 + 0.5) * dx;
        let hill = match case.as_str() {
            "bar" => smooth(x, 1400.0, 1500.0) - smooth(x, 1600.0, 1700.0),
            "shoal" => 1.0 - smooth((x - 1500.0).hypot(y - 150.0), 30.0, 120.0),
            _ => 0.0,
        };
        let rise = 0.8 * (-((x - 500.0) / 120.0).powi(2) / 2.0).exp();
        let speed = 2.0 * ((g * (DEPTH + rise)).sqrt() - (g * DEPTH).sqrt());
        bed.push(-DEPTH + 7.5 * hill);
        h.push(rise + DEPTH - 7.5 * hill);
        qx.push(h[c] * speed);
    }
    let study = HydraulicStudy {
        schema_version: 1,
        nx,
        ny,
        dx,
        dy: dx,
        gravity: g,
        cfl: 0.9,
        dry_depth: 1e-6,
        qy: vec![0.0; nx * ny],
        bed,
        h,
        qx,
        manning: None,
        boundaries: None,
        scheme: Some(scheme),
        structures: vec![],
        division: None,
        stop: Stop::Time(210.0),
    };
    study.validate()?;
    let probes = [1100.0, 1550.0, 1750.0, 1900.0, 2400.0].map(|x| {
        let row = if wide { (170.0 / dx) as usize } else { 0 };
        row * nx + (x / dx) as usize
    });
    let volume = |h: &[f64]| h.iter().sum::<f64>();
    let start = Instant::now();
    let (mut table, mut steps, mut cells, mut last) = (String::new(), 0, 0.0, 0.0);
    integrate_threaded_with_workers(
        &study,
        None,
        None,
        threads,
        |step, time, [h, ..], _, enriched, _| {
            write!(table, "{time}").unwrap();
            for c in probes {
                write!(table, ",{:.9e}", h[c] + study.bed[c]).unwrap();
            }
            table.push('\n');
            (steps, last) = (step, volume(h));
            cells += enriched.cells().unwrap_or(0) as f64;
            Ok(true)
        },
    )?;
    fs::write(format!("{out}.csv"), table)?;
    println!(
        "{case} {level} cells={} steps={steps} time_s={:.2} enriched_share={:.4} volume_drift={:.1e}",
        nx * ny,
        start.elapsed().as_secs_f64(),
        cells / (steps + 1) as f64 / (nx * ny) as f64,
        last / volume(&study.h) - 1.0,
    );
    Ok(())
}

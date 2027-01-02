//! A dam break over a surveyed valley, read from a folder outside the repository.
//!
//! valley FOLDER LEVEL OUT MANNING [END] [THREADS]
//! LEVEL: first | sw | a threshold, zero enriching all deep water
//! The folder holds dims.txt (nx ny dx x0 y0), z.f64 and h0.f64, rows from the south.
//! OUT receives the largest depth and arrival times above 0.1 m as little-endian
//! f32. All four sides are walls.

use hydroflow_engine::solver2d::integrate_threaded_with_workers;
use hydroflow_model::hydraulic::{Enrichment, HydraulicStudy, Manning, Roughness, Scheme, Stop};
use std::{env, error::Error, fs, time::Instant};

fn read(path: &str) -> std::io::Result<Vec<f64>> {
    let bytes = fs::read(path)?;
    Ok(bytes
        .chunks_exact(8)
        .map(|b| f64::from_le_bytes(b.try_into().unwrap()))
        .collect())
}

fn save(path: String, values: &[f32]) -> std::io::Result<()> {
    let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
    fs::write(path, bytes)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [folder, level, out, n, rest @ ..] = &args[..] else {
        return Err("usage: valley FOLDER LEVEL OUT MANNING [END] [THREADS]".into());
    };
    let end: f64 = rest.first().map_or(Ok(2600.0), |v| v.parse())?;
    let threads: usize = rest.get(1).map_or(Ok(1), |v| v.parse())?;
    let dims: Vec<f64> = fs::read_to_string(format!("{folder}/dims.txt"))?
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let (nx, ny, dx) = (dims[0] as usize, dims[1] as usize, dims[2]);
    let cells = nx * ny;
    let scheme = match level.as_str() {
        "first" => Scheme::FirstOrder {},
        "sw" => Scheme::SecondOrder { enrichment: None },
        value => Scheme::SecondOrder {
            enrichment: Some(Enrichment {
                threshold: value.parse()?,
            }),
        },
    };
    let study = HydraulicStudy {
        schema_version: 1,
        nx,
        ny,
        dx,
        dy: dx,
        gravity: 9.81,
        cfl: 0.9,
        dry_depth: 1e-6,
        bed: read(&format!("{folder}/z.f64"))?,
        h: read(&format!("{folder}/h0.f64"))?,
        qx: vec![0.0; cells],
        qy: vec![0.0; cells],
        manning: Some(Manning {
            default: Roughness {
                n: n.parse()?,
                source: "Command line".into(),
            },
            zones: vec![],
            zone_ids: vec![],
        }),
        scheme: Some(scheme),
        boundaries: None,
        structures: vec![],
        division: None,
        stop: Stop::Time(end),
    };
    study.validate()?;
    fs::create_dir_all(out)?;
    let mut top = vec![0.0_f32; cells];
    let mut arrival = vec![f32::NAN; cells];
    let start = Instant::now();
    let (mut steps, mut share, mut last, mut volume, mut fastest) = (0, 0.0, 0.0, 0.0, 0.0_f64);
    integrate_threaded_with_workers(
        &study,
        None,
        None,
        threads,
        |step, time, [h, qx, qy], _, enriched, _| {
            let mut wet = 0.0;
            for (i, &h) in h.iter().enumerate() {
                if h > 0.1 {
                    wet += 1.0;
                    top[i] = top[i].max(h as f32);
                    if arrival[i].is_nan() {
                        arrival[i] = time as f32;
                    }
                    if step % 100 == 0 {
                        fastest = fastest.max(qx[i].hypot(qy[i]) / h);
                    }
                }
            }
            share += (time - last) * enriched.cells().unwrap_or(0) as f64 / wet;
            (steps, last) = (step, time);
            if time == end {
                volume = h.iter().sum::<f64>();
            }
            Ok(true)
        },
    )?;
    let clock = start.elapsed().as_secs_f64();
    save(format!("{out}/hmax.f32"), &top)?;
    save(format!("{out}/arrivee_0.1.f32"), &arrival)?;
    fs::write(
        format!("{out}/meta.json"),
        format!(
            "{{\"nx\":{nx},\"ny\":{ny},\"dx\":{dx},\"x0\":{},\"y0\":{},\"duree_s\":{end},\"pas\":{steps},\"horloge_s\":{clock:.1},\"part_enrichie\":{:.4}}}",
            dims[3],
            dims[4],
            share / end
        ),
    )?;
    println!(
        "valley {level} steps={steps} time_s={clock:.1} threads={threads} enriched_wet_share={:.3} volume_drift={:.1e} max_speed={fastest:.1}",
        share / end,
        volume / study.h.iter().sum::<f64>() - 1.0
    );
    Ok(())
}

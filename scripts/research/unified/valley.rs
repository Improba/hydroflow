//! A dam break over a surveyed valley, read from a folder outside the repository.
//!
//! unified valley:<folder> LEVEL OUT    needs MANNING; BREAK=1, LAYERS and INERTIA as usual
//! The folder holds dims.txt (nx ny dx x0 y0), z.f64 and h0.f64, rows from south to north.
//! OUT is a folder. It receives hmax, tmax, arrival times and the share of time each cell
//! spent enriched, as little-endian f32, and a volume and energy history.
//! END sets the duration in seconds, MARGIN the width added around detected cells in metres.
use crate::G;
use crate::water::{Level, Opt, Sim};
use std::{env, fs, io::Write, time::Instant};

const ARRIVAL: [f64; 4] = [1e-4, 0.01, 0.1, 0.5];

fn read(path: String) -> Vec<f64> {
    fs::read(path)
        .unwrap()
        .chunks(8)
        .map(|b| f64::from_le_bytes(b.try_into().unwrap()))
        .collect()
}

pub fn run(folder: &str, level: Level, opt: Opt, out: &str) {
    let var = |k: &str, d: f64| env::var(k).ok().map_or(d, |v| v.parse().unwrap());
    let dims = fs::read_to_string(format!("{folder}/dims.txt")).unwrap();
    let dims: Vec<f64> = dims
        .split_whitespace()
        .map(|v| v.parse().unwrap())
        .collect();
    let (nx, ny, dx, end) = (
        dims[0] as usize,
        dims[1] as usize,
        dims[2],
        var("END", 2600.0),
    );
    let (z, h0) = (
        read(format!("{folder}/z.f64")),
        read(format!("{folder}/h0.f64")),
    );
    let mut s = Sim::new(nx, ny, dx, level, opt);
    s.margin = var("MARGIN", 3.0 * dx);
    let at = |x: f64, y: f64| (y / dx) as usize * nx + (x / dx) as usize;
    s.fill(|x, y| z[at(x, y)], |x, y| (z[at(x, y)] + h0[at(x, y)], 0.0));
    fs::create_dir_all(out).unwrap();
    let n = nx * ny;
    let (mut top, mut when) = (s.h.clone(), vec![0.0; n]);
    let mut first = ARRIVAL.map(|a| {
        s.h.iter()
            .map(|&h| if h > a { 0.0 } else { f64::NAN })
            .collect::<Vec<_>>()
    });
    let (mut rich, mut broken) = (vec![0.0; n], vec![0.0; n]);
    let mut log = fs::File::create(format!("{out}/volume.csv")).unwrap();
    writeln!(
        log,
        "t,pas,volume_m3,hmin,vitesse_max,energie,part_enrichie_mouillee,cisaillement"
    )
    .unwrap();
    let (mut t, mut count, mut next, mut iters, mut share) = (0.0, 0usize, 0.0, 0usize, 0.0);
    let clock = Instant::now();
    loop {
        let wet = s.h.iter().filter(|&&h| h > 0.1).count() as f64;
        let part = s.share() * n as f64 / wet;
        if t >= next || t >= end {
            let g = s.gauge(f64::MAX);
            // Difference between the layers over the mean flow, cells deeper than 1 m.
            let (mut top, mut low) = (0.0, 1e-9);
            for &c in s.list.iter().filter(|&&c| s.h[c] > 1.0) {
                top += s.m[3][c].powi(2) + s.m[4][c].powi(2);
                low += s.m[0][c].powi(2) + s.m[1][c].powi(2);
            }
            let shear = (top / low).sqrt();
            let low = s.h.iter().copied().fold(f64::MAX, f64::min);
            writeln!(
                log,
                "{t:.4},{count},{:.17e},{low:e},{:.4},{:.9e},{part:.4},{shear:.4}",
                s.volume(),
                g[6],
                g[0]
            )
            .unwrap();
            next += 20.0;
        }
        if t >= end {
            break;
        }
        let dt = (0.24 * dx / s.signal()).min(end - t).max(1e-9);
        iters += s.step(dt);
        t += dt;
        count += 1;
        share += part * dt;
        for c in 0..n {
            let h = s.h[c];
            if h <= ARRIVAL[0] {
                continue;
            }
            if h > top[c] {
                (top[c], when[c]) = (h, t);
            }
            for (f, a) in first.iter_mut().zip(ARRIVAL) {
                if h > a && f[c].is_nan() {
                    f[c] = t;
                }
            }
            broken[c] += s.broken[c] as u8 as f64 * dt;
        }
        for &c in &s.list {
            rich[c] += dt;
        }
    }
    let secs = clock.elapsed().as_secs_f64();
    let save = |name: &str, v: &[f64]| {
        let b: Vec<u8> = v.iter().flat_map(|&v| (v as f32).to_le_bytes()).collect();
        fs::write(format!("{out}/{name}.f32"), b).unwrap();
    };
    save("hmax", &top);
    save("tmax", &when);
    save("enrichi_s", &rich);
    save("deferle_s", &broken);
    for (f, a) in first.iter().zip(ARRIVAL) {
        save(&format!("arrivee_{a}"), f);
    }
    fs::write(
        format!("{out}/meta.json"),
        format!(
            "{{\"nx\":{nx},\"ny\":{ny},\"dx\":{dx},\"x0\":{},\"y0\":{},\"duree_s\":{end},\"pas\":{count},\"horloge_s\":{secs:.1},\"manning\":{},\"double\":{},\"part_enrichie\":{:.4}}}",
            dims[3], dims[4], opt.manning, opt.double, share / end
        ),
    )
    .unwrap();
    println!(
        "valley steps={count} time_s={secs:.1} enriched_wet_share={:.4} cg_per_solve={:.1} volume_drift={:.2e} clipped={:.2e} g={G}",
        share / end,
        iters as f64 / (2 * count) as f64,
        s.volume() / (h0.iter().sum::<f64>() * dx * dx) - 1.0,
        s.clipped
    );
}

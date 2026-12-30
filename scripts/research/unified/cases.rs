//! Hard cases: moving shorelines, breaking fronts, friction. Limits are set in check.py.
//!
//! Names, 1D unless noted, reference depth 10 m:
//!   ritter            dam break on a dry flat bed
//!   bowl:<a>:<s>      planar oscillation in a parabola of half-width a, displacement s
//!   dish:<a>:<s>      the same in 2D, centre moving on a circle, depth 5 m
//!   soliton:<A/H>     solitary wave of the enriched equations on flat ground
//!   beach:<A/H>:<cot> the same wave on a plane beach
//!   bore:<Fr>         steady bore into still water
//!   channel:<S>:<h>:<k> uniform water released from rest on a slope, k time scales (needs MANNING)
//! Writes OUT.csv (time series, one header line) and OUT.map (final state).
use crate::water::{Level, Opt, Sim};
use crate::{G, smooth};
use std::{env, fs, io::Write, time::Instant};

pub const NAMES: [&str; 7] = [
    "ritter", "bowl", "dish", "soliton", "beach", "bore", "channel",
];

pub fn run(case: &str, label: &str, level: Level, opt: Opt, out: &str) {
    let part: Vec<&str> = case.split(':').collect();
    let arg = |i: usize| part[i].parse::<f64>().unwrap();
    let var = |k: &str, d: f64| env::var(k).ok().map_or(d, |v| v.parse().unwrap());
    let h0 = 10.0;
    let line = |l: f64, dx: f64| Sim::new((l / dx).round() as usize, 1, dx, level, opt);
    // Water level that marks the front in the time series.
    let mut mark = f64::MAX;
    let solitary = move |a: f64, x: f64| {
        let k = (a / (h0 * h0 * (h0 + a))).sqrt();
        let e = a / (k * x).cosh().powi(2);
        (e, (G * (h0 + a)).sqrt() * e / (h0 + e))
    };
    let (mut s, end) = match part[0] {
        "ritter" => {
            let mut s = line(2000.0, var("DX", 2.0));
            s.fill(|_, _| 0.0, |x, _| (if x < 1000.0 { h0 } else { 0.0 }, 0.0));
            (s, 40.0)
        }
        "bowl" => {
            let (a, d) = (arg(1), arg(2));
            let l = 2.0 * (a + d) * 1.1;
            let mut s = line(l, var("DX", a / 125.0));
            let mid = 0.5 * s.nx as f64 * s.dx;
            let bed = move |x: f64, _: f64| h0 * (((x - mid) / a).powi(2) - 1.0);
            s.fill(bed, |x, y| {
                let h = h0 * (1.0 - ((x - mid - d) / a).powi(2));
                (bed(x, y) + h.max(0.0), 0.0)
            });
            (s, 4.0 * std::f64::consts::PI * a / (2.0 * G * h0).sqrt())
        }
        "dish" => {
            let (a, d, deep) = (arg(1), arg(2), 5.0);
            let dx = var("DX", a / 40.0);
            let n = (2.2 * (a + d) / dx).round() as usize;
            let mut s = Sim::new(n, n, dx, level, opt);
            let mid = 0.5 * n as f64 * dx;
            let om = (2.0 * G * deep).sqrt() / a;
            let bed =
                move |x: f64, y: f64| deep * ((x - mid).hypot(y - mid).powi(2) / (a * a) - 1.0);
            s.fill2(bed, |x, y| {
                let h = deep * (1.0 - (x - mid - d).hypot(y - mid).powi(2) / (a * a));
                (bed(x, y) + h.max(0.0), 0.0, d * om)
            });
            (s, 2.0 * std::f64::consts::PI / om)
        }
        "soliton" => {
            let a = arg(1) * h0;
            let mut s = line(1500.0, var("DX", 1.0));
            s.fill(|_, _| -h0, |x, _| solitary(a, x - 350.0));
            (s, 800.0 / (G * (h0 + a)).sqrt())
        }
        "beach" => {
            // Toe at 700 m, crest starts at 350 m. The beach ends 30 m above still water.
            let (a, cot) = (arg(1) * h0, arg(2));
            let mut s = line(700.0 + 4.0 * h0 * cot, var("DX", 1.0));
            s.fill(
                |x, _| -h0 + (x - 700.0).max(0.0) / cot,
                |x, _| solitary(a, x - 350.0),
            );
            (s, var("END", 120.0))
        }
        "bore" => {
            let fr = arg(1);
            let (c, h2) = (
                (G * h0).sqrt(),
                0.5 * h0 * ((1.0 + 8.0 * fr * fr).sqrt() - 1.0),
            );
            mark = 0.5 * (h2 - h0);
            let mut s = line(1500.0, var("DX", 1.0));
            s.fill(
                |_, _| -h0,
                |x, _| {
                    let e = 0.5 * (h2 - h0) * (1.0 - ((x - 600.0) / (2.0 * h0)).tanh());
                    // At rest at the left wall, which would otherwise suck at time zero.
                    (e, fr * c * e / (h0 + e) * smooth(x, 0.0, 250.0))
                },
            );
            (s, 750.0 / (fr * c))
        }
        "channel" => {
            let (slope, h) = (arg(1), arg(2));
            let un = h.powf(2.0 / 3.0) * slope.sqrt() / opt.manning;
            // End effects travel less than half the length.
            let end = arg(3) * un / (G * slope);
            let l = 2.2 * end * (un + (G * h).sqrt());
            let mut s = line(l, var("DX", l / 1000.0));
            s.fill(|x, _| -slope * x, |x, _| (h - slope * x, 0.0));
            (s, end)
        }
        _ => panic!("case"),
    };
    let (v0, clock) = (s.volume(), Instant::now());
    let (mut t, mut n, mut it, mut share, mut top) = (0.0, 0usize, 0usize, 0.0, 0.0f64);
    let mut f = std::io::BufWriter::new(fs::File::create(format!("{out}.csv")).unwrap());
    writeln!(
        f,
        "t,volume,energy,crest,x_crest,front,shore_bed,speed_wet,speed_all,share,broken"
    )
    .unwrap();
    let mut next = 0.0;
    loop {
        let d = s.gauge(mark);
        top = top.max(d[6]);
        if !d[1].is_finite() {
            println!("{case} {label} BLOWUP t={t:.3} steps={n}");
            return;
        }
        if t >= next || t >= end {
            write!(f, "{t:.6e},{:.15e}", s.volume()).unwrap();
            for v in d {
                write!(f, ",{v:.9e}").unwrap();
            }
            writeln!(f).unwrap();
            next += end / 400.0;
        }
        if t >= end {
            break;
        }
        let cfl = if s.ny > 1 { 0.2 } else { 0.35 };
        let dt = (cfl * s.dx / s.signal()).min(end - t).max(1e-9);
        if n > 400_000 {
            println!("{case} {label} STALLED t={t:.3} steps={n} dt={dt:.2e}");
            return;
        }
        it += s.step(dt);
        share += s.share();
        t += dt;
        n += 1;
    }
    let mut f = std::io::BufWriter::new(fs::File::create(format!("{out}.map")).unwrap());
    s.dump(&mut f);
    println!(
        "{case} {label} cells={} dx={} steps={n} time_s={:.2} enriched_share={:.4} \
         cg_per_solve={:.1} volume_drift={:.2e} clipped={:.2e} max_speed={top:.3}",
        s.nx * s.ny,
        s.dx,
        clock.elapsed().as_secs_f64(),
        share / n as f64,
        it as f64 / (2 * n) as f64,
        (s.volume() - v0) / v0,
        s.clipped * s.dx * s.dx / v0,
    );
}

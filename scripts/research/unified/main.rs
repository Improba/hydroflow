//! One state, two levels of physics, chosen per place and per time.
//!
//! State per cell: depth h, momentum (hu, hv), vertical momentum hw.
//! Everywhere: second-order shallow-water balances (hydrostatic).
//! Where enriched: a bed pressure q, linear in height, enforces
//!     G^T (u, v, w) = 0,   i.e.  h div(u)/2 - u.grad(b) + w = 0,
//! and pushes back with G q. Removing nodal unknowns q returns shallow water
//! there. The same balances and face fluxes serve both levels, so changing the
//! region needs no state transfer. The projection is orthogonal in the
//! h-weighted norm for any choice of region.
//!
//! Decision rule fixed before the first comparison, against the run enriched
//! everywhere: history error at the scored probe <= 5 %, added upstream signal
//! <= 1 % of the incident amplitude, relative volume drift <= 1e-10, and in 2D
//! elapsed time <= 50 %.
//!
//! rustc --edition 2024 -O -C target-cpu=native main.rs -o unified
//! unified CASE LEVEL OUT      CASE: disp:<kH> | rest | flat | bar | shoal | flume:<H>
//!                             or a hard case listed in cases.rs, or valley:<folder>
//!                             LEVEL: sw | full | adapt:<tol> | box:<x0>:<x1>
//!                             | layers:<map>, see layers_run.rs
//! Environment: DX, END, BREAK=1, MANNING=<n>, INERTIA=<g>, LAYERS=1|2, MIX=1, ROBUST=0|1 (shoreline handling; on by
//! default in the hard cases, off in the first ones so that they repeat byte for byte).
use std::{env, fs, io::Write, time::Instant};
const G: f64 = 9.81;
const DRY: f64 = 1e-3;

mod balances;
mod cases;
mod flume;
mod layers;
mod layers_run;
mod layers_solve;
mod pressure;
mod pressure2;
mod region;
mod solve;
mod valley;
mod water;
use water::{Level, Opt, Sim};

fn smooth(x: f64, a: f64, b: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn main() {
    let a: Vec<String> = env::args().collect();
    let (case, level, out) = (&a[1], &a[2], &a[3]);
    if let Some(map) = level.strip_prefix("layers:") {
        return layers_run::run(case, map, out);
    }
    let level = match level.split(':').collect::<Vec<_>>()[..] {
        ["sw"] => Level::Hydrostatic,
        ["full"] => Level::Everywhere,
        ["adapt", t] => Level::Adaptive(t.parse().unwrap()),
        ["box", x0, x1] => Level::Box(x0.parse().unwrap(), x1.parse().unwrap()),
        _ => panic!("level"),
    };
    let var = |k: &str| env::var(k).ok().map(|v| v.parse::<f64>().unwrap());
    let hard = cases::NAMES.contains(&case.split(':').next().unwrap());
    let opt = Opt {
        robust: var("ROBUST").map_or(hard || case.starts_with("valley:"), |v| v > 0.0),
        breaking: var("BREAK").is_some_and(|v| v > 0.0),
        manning: var("MANNING").unwrap_or(0.0),
        mixing: var("MIX").is_some_and(|v| v > 0.0),
        double: var("LAYERS").is_some_and(|v| v > 1.0),
        inertia: var("INERTIA").unwrap_or(1.0) - 1.0,
    };
    if let Some(folder) = case.strip_prefix("valley:") {
        return valley::run(folder, level, opt, out);
    }
    if hard {
        return cases::run(case, &a[2], level, opt, out);
    }
    if let Some(height) = case.strip_prefix("flume:") {
        return run_flume(&flume::dingemans(height.parse().unwrap()), level, opt, out);
    }
    let scale: f64 = env::var("DX").ok().map_or(0.0, |v| v.parse().unwrap());
    let or = |d: f64| if scale > 0.0 { scale } else { d };
    let depth = 10.0;
    let (mut sim, end, probes): (Sim, f64, Vec<(f64, f64)>) = if let Some(kh) =
        case.strip_prefix("disp:")
    {
        // Standing wave between walls, half a wavelength long.
        let k = kh.parse::<f64>().unwrap() / depth;
        let l = std::f64::consts::PI / k;
        let n = (128.0 / or(1.0)) as usize;
        let mut s = Sim::new(n, 1, l / n as f64, level, opt);
        s.fill(|_, _| -depth, |x, _| (1e-3 * (k * x).cos(), 0.0));
        (
            s,
            6.0 * 2.0 * std::f64::consts::PI / (k * (G * depth).sqrt()),
            vec![(0.01, 0.0)],
        )
    } else {
        let two = case == "shoal";
        let dx = or(if two || case == "rest" { 4.0 } else { 1.0 });
        let (nx, ny) = (
            (3000.0 / dx) as usize,
            if !(two || case == "rest") {
                1
            } else {
                (400.0 / dx) as usize
            },
        );
        let mut s = Sim::new(nx, ny, dx, level, opt);
        let bar =
            |x: f64, _: f64| -depth + 7.5 * (smooth(x, 1400.0, 1500.0) - smooth(x, 1600.0, 1700.0));
        let shoal = |x: f64, y: f64| {
            let r = ((x - 1500.0).powi(2) + (y - 150.0).powi(2)).sqrt();
            -depth + 7.5 * (1.0 - smooth(r, 30.0, 120.0))
        };
        let wave = move |x: f64| {
            let e = 0.8 * (-((x - 500.0) / 120.0).powi(2) / 2.0).exp();
            (e, 2.0 * ((G * (depth + e)).sqrt() - (G * depth).sqrt()))
        };
        let still = case == "rest";
        let w = move |x: f64, _: f64| if still { (0.0, 0.0) } else { wave(x) };
        if case == "flat" {
            s.fill(|_, _| -depth, w)
        } else if case == "bar" {
            s.fill(bar, w)
        } else {
            s.fill(shoal, w)
        }
        let end = env::var("END").ok().map_or(210.0, |v| v.parse().unwrap());
        let y = 170.0;
        (
            s,
            end,
            vec![
                (1100.0, y),
                (1550.0, y),
                (1750.0, y),
                (1900.0, y),
                (2400.0, y),
            ],
        )
    };
    let v0 = sim.volume();
    let dt0 = 0.35 * sim.dx / ((G * (depth + 1.0)).sqrt() + 1.0);
    let steps = (end / dt0).ceil() as usize;
    let dt = end / steps as f64;
    let mut rows = Vec::with_capacity(steps + 1);
    let (mut share, mut iters) = (0.0, 0usize);
    let t0 = Instant::now();
    for n in 0..=steps {
        rows.push(
            probes
                .iter()
                .map(|p| sim.eta_at(p.0, p.1))
                .collect::<Vec<_>>(),
        );
        if n == steps {
            break;
        }
        iters += sim.step(dt);
        share += sim.share();
    }
    let secs = t0.elapsed().as_secs_f64();
    let mut f = std::io::BufWriter::new(fs::File::create(format!("{out}.csv")).unwrap());
    for (n, r) in rows.iter().enumerate() {
        write!(f, "{}", n as f64 * dt).unwrap();
        for v in r {
            write!(f, ",{v:.9e}").unwrap();
        }
        writeln!(f).unwrap();
    }
    let mut f = std::io::BufWriter::new(fs::File::create(format!("{out}.map")).unwrap());
    for c in 0..sim.nx * sim.ny {
        writeln!(f, "{:.6e},{}", sim.h[c] + sim.b[c], sim.on[c] as u8).unwrap();
    }
    println!(
        "{case} {} cells={} steps={steps} time_s={secs:.3} enriched_share={:.4} cg_per_solve={:.1} volume_drift={:.2e} max_speed={:.3e}",
        a[2],
        sim.nx * sim.ny,
        share / steps as f64,
        iters as f64 / (2 * steps) as f64,
        (sim.volume() - v0) / v0,
        sim.max_speed()
    );
}

fn run_flume(f: &flume::Flume, level: Level, opt: Opt, out: &str) {
    let dx = env::var("DX").ok().map_or(0.05, |v| v.parse().unwrap());
    let mut s = f.sim(dx, level, opt);
    let steps = (100.0 / (0.3 * dx / (G * f.depth).sqrt())).ceil() as usize;
    let dt = 100.0 / steps as f64;
    let mut o = std::io::BufWriter::new(fs::File::create(format!("{out}.csv")).unwrap());
    let (mut share, t0) = (0.0, Instant::now());
    for n in 0..=steps {
        write!(o, "{}", n as f64 * dt).unwrap();
        for x in f.gauges {
            write!(o, ",{:.9e}", s.eta_at(x - f.ends.0, 0.0)).unwrap();
        }
        writeln!(o).unwrap();
        if n < steps {
            s.step(dt);
            f.force(&mut s, (n + 1) as f64 * dt, dt);
            share += s.share();
        }
    }
    println!(
        "flume steps={steps} time_s={:.3} enriched_share={:.4}",
        t0.elapsed().as_secs_f64(),
        share / steps as f64
    );
}

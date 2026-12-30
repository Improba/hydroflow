//! CPU and resident CUDA comparison driver for the frozen D5-2 controls.

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use hydroflow_engine::solver2d::{self, BoundaryBalance};
use hydroflow_model::{
    hydraulic::{HydraulicStudy, Stop},
    study::Study,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

type Real = f64;

enum Backend {
    Cpu { requested: usize },
    Gpu,
}

impl Backend {
    fn new(mode: &str, key: &str) -> Result<Self, String> {
        match mode {
            "cpu" => Ok(Self::Cpu {
                requested: if matches!(key, "gorge" | "rougher") {
                    6
                } else {
                    1
                },
            }),
            "gpu" => Ok(Self::Gpu),
            _ => Err(format!("unknown mode {mode}")),
        }
    }
}

enum Sampling {
    All,
    Endpoints,
    Basin(Vec<Real>),
    Application(u32),
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let bytes = fs::read(path).map_err(|why| format!("{}: {why}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|why| format!("{}: {why}", path.display()))
}

fn load(key: &str, path: &Path) -> Result<(HydraulicStudy, Sampling), String> {
    if matches!(key, "bridge" | "reduced-inflow" | "gorge" | "rougher") {
        let study: Study = read_json(path)?;
        let hydraulic = study.hydraulic_study().map_err(|why| why.to_string())?;
        return Ok((hydraulic, Sampling::Application(study.period_s())));
    }
    let study: HydraulicStudy = read_json(path)?;
    study.validate().map_err(|why| why.to_string())?;
    let sampling = match key {
        "a02" | "a03" | "a09-x" | "a09-y" | "high-lake" => {
            if !matches!(study.stop, Stop::Steps(_)) {
                return Err("a full trace requires an accepted-step stop".into());
            }
            Sampling::All
        }
        "r02-x" | "r02-y" | "l01-stoker-x" | "l01-stoker-y" | "l01-ritter-x" | "l01-ritter-y" => {
            if !matches!(study.stop, Stop::Time(_)) {
                return Err("an endpoint trace requires a time stop".into());
            }
            Sampling::Endpoints
        }
        "l02-planar" | "l02-radial" => {
            let schedule = path.with_file_name(format!("{key}-times.json"));
            Sampling::Basin(basin_times(&study, &schedule)?)
        }
        _ => return Err(format!("unknown case {key}")),
    };
    Ok((study, sampling))
}

fn basin_times(study: &HydraulicStudy, path: &Path) -> Result<Vec<Real>, String> {
    let times: Vec<Real> = read_json(path)?;
    if times.len() != 101
        || times[0].to_bits() != 0
        || times.iter().any(|t| !t.is_finite())
        || times.windows(2).any(|pair| pair[0] >= pair[1])
        || study.stop != Stop::Time(times[1])
        || study.boundaries.is_some()
    {
        return Err(format!("invalid closed-basin schedule {}", path.display()));
    }
    Ok(times)
}

struct Trace {
    fields: BufWriter<File>,
    cells: usize,
    times: Vec<Real>,
    steps: u64,
    balance: BoundaryBalance,
    writing: Duration,
}

impl Trace {
    fn new(path: &Path, cells: usize) -> Result<Self, String> {
        let start = Instant::now();
        let file = File::create(path).map_err(|why| format!("{}: {why}", path.display()))?;
        Ok(Self {
            fields: BufWriter::new(file),
            cells,
            times: Vec::new(),
            steps: 0,
            balance: BoundaryBalance::default(),
            writing: start.elapsed(),
        })
    }

    fn save(&mut self, time: Real, fields: [&[Real]; 3]) -> Result<(), String> {
        if !time.is_finite()
            || self.times.last().is_some_and(|last| time <= *last)
            || fields.iter().any(|field| field.len() != self.cells)
        {
            return Err(format!("invalid snapshot at t={time} s"));
        }
        let start = Instant::now();
        for field in fields {
            #[cfg(target_endian = "little")]
            self.fields
                .write_all(bytemuck::cast_slice(field))
                .map_err(|why| format!("fields.bin at t={time} s: {why}"))?;
            #[cfg(target_endian = "big")]
            for value in field {
                self.fields
                    .write_all(&value.to_le_bytes())
                    .map_err(|why| format!("fields.bin at t={time} s: {why}"))?;
            }
        }
        self.writing += start.elapsed();
        self.times.push(time);
        Ok(())
    }

    fn finish(&mut self) -> Result<(), String> {
        let start = Instant::now();
        self.fields
            .flush()
            .map_err(|why| format!("fields.bin: {why}"))?;
        self.writing += start.elapsed();
        Ok(())
    }
}

fn stopped(stop: Stop, step: u64, time: Real) -> bool {
    match stop {
        Stop::Steps(count) => step == count,
        Stop::Time(target) => time == target,
    }
}

fn simulate_basin(
    backend: Backend,
    study: &mut HydraulicStudy,
    times: &[Real],
    trace: &mut Trace,
) -> Result<(Value, Option<usize>), String> {
    // The device borrows immutable geometry across all intervals.
    let device_study;
    let mut device = match backend {
        Backend::Cpu { .. } => None,
        Backend::Gpu => {
            device_study = study.clone();
            Some(hydroflow_gpu::Session::new_observed(
                &device_study,
                None,
                None,
            )?)
        }
    };
    let mut stats = Value::Null;
    for (index, pair) in times.windows(2).enumerate() {
        let duration = pair[1] - pair[0];
        let endpoint = |step, time| step > 0 && time == duration;
        let should_save = |step, time| (step == 0 && index == 0) || endpoint(step, time);
        let mut last_step = 0;
        let mut restart = None;
        let copy_endpoint = device.is_none() && index + 2 < times.len();
        let observe = |step, time, h: &[Real], qx: &[Real], qy: &[Real], _| {
            if step == 0 && index == 0 {
                trace.save(time, [h, qx, qy])?;
            }
            if endpoint(step, time) {
                trace.save(pair[1], [h, qx, qy])?;
                last_step = step;
                if copy_endpoint {
                    restart = Some([h.to_vec(), qx.to_vec(), qy.to_vec()]);
                }
            }
            Ok(true)
        };

        // Each closed-basin interval starts from the preceding endpoint and
        // uses a local clock. The CUDA session retains that endpoint on device.
        let result = if let Some(session) = &mut device {
            let ready = if index == 0 {
                Ok(())
            } else {
                session.continue_closed(duration)
            };
            ready
                .and_then(|()| session.run(should_save, observe))
                .map(|report| stats = report.stats)
        } else {
            study.stop = Stop::Time(duration);
            solver2d::integrate(study, None, None, observe)
        };
        result.map_err(|why| format!("interval {} ending at {} s: {why}", index + 1, pair[1]))?;
        if last_step == 0 {
            return Err(format!("missing endpoint for interval {}", index + 1));
        }
        trace.steps += last_step;
        if let Some([h, qx, qy]) = restart {
            study.h = h;
            study.qx = qx;
            study.qy = qy;
        }
    }
    if trace.times != times {
        return Err("closed-basin snapshots differ from the prescribed schedule".into());
    }
    Ok((stats, device.is_none().then_some(1)))
}

fn simulate(
    backend: Backend,
    study: &mut HydraulicStudy,
    sampling: Sampling,
    trace: &mut Trace,
) -> Result<(Value, Option<usize>), String> {
    let (period_s, save_all) = match sampling {
        Sampling::Basin(times) => return simulate_basin(backend, study, &times, trace),
        Sampling::Application(period) => (Some(period), false),
        Sampling::All => (None, true),
        Sampling::Endpoints => (None, false),
    };
    let should_save = |step, time| {
        step == 0
            || save_all
            || period_s.is_some_and(|period| time % Real::from(period) == 0.0)
            || stopped(study.stop, step, time)
    };
    let mut last_time = 0.0;
    let observe = |step, time, h: &[Real], qx: &[Real], qy: &[Real], balance| {
        if should_save(step, time) {
            trace.save(time, [h, qx, qy])?;
        }
        trace.steps = step;
        trace.balance = balance;
        last_time = time;
        Ok(true)
    };
    let stats = match backend {
        Backend::Cpu { requested: 1 } => {
            solver2d::integrate(study, None, period_s, observe)?;
            (Value::Null, Some(1))
        }
        Backend::Cpu { requested } => {
            let effective =
                solver2d::integrate_threaded(study, None, period_s, requested, observe)?;
            (Value::Null, Some(effective))
        }
        Backend::Gpu => {
            let report = hydroflow_gpu::Session::new_observed(study, None, period_s)?
                .run(should_save, observe)?;
            (report.stats, None)
        }
    };
    if trace.steps == 0 || !stopped(study.stop, trace.steps, last_time) {
        return Err(format!(
            "solver ended prematurely at step {}, t={last_time} s",
            trace.steps
        ));
    }
    let expected = match period_s {
        Some(period) => 1 + (last_time / Real::from(period)) as usize,
        None if save_all => 1 + trace.steps as usize,
        None => 2,
    };
    if trace.times.first() != Some(&0.0) || trace.times.len() != expected {
        return Err(format!(
            "expected {expected} snapshots from t=0, saved {}",
            trace.times.len()
        ));
    }
    Ok(stats)
}

fn balance_json(b: BoundaryBalance) -> Value {
    json!({
        "inflow_m3": b.inflow_m3,
        "outflow_m3": b.outflow_m3,
        "backflow_m3": b.backflow_m3,
        "first_backflow_s": b.first_backflow_s,
        "first_approximate_outflow_s": b.first_approximate_outflow_s,
    })
}

fn execute() -> Result<(), String> {
    let start = Instant::now();
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [mode, key, input, output] = args.as_slice() else {
        return Err("usage: compare cpu|gpu KEY INPUT_JSON OUTPUT_DIR".into());
    };
    let mode = mode.to_str().ok_or("mode must be UTF-8")?;
    let key = key.to_str().ok_or("case key must be UTF-8")?;
    let output = Path::new(output);
    if !output.is_dir() {
        return Err(format!(
            "output directory {} must already exist",
            output.display()
        ));
    }

    let backend = Backend::new(mode, key)?;
    let (mut study, sampling) = load(key, Path::new(input))?;
    let mut trace = Trace::new(&output.join("fields.bin"), study.nx * study.ny)?;
    let (stats, effective_threads) = simulate(backend, &mut study, sampling, &mut trace)
        .map_err(|why| format!("{key} ({mode}): {why}"))?;
    trace.finish()?;

    let balance = if study.boundaries.is_some() {
        balance_json(trace.balance)
    } else {
        Value::Null
    };
    let wall_s = start.elapsed().as_secs_f64();
    let mut summary = json!({
        "nx": study.nx,
        "ny": study.ny,
        "gravity": study.gravity,
        "dx": study.dx,
        "dry_depth": study.dry_depth,
        "times": trace.times,
        "steps": trace.steps,
        "balance": balance,
        "stats": stats,
        "wall_s": wall_s,
        "write_s": trace.writing.as_secs_f64(),
    });
    if let Some(threads) = effective_threads {
        summary["effective_threads"] = json!(threads);
    }
    let path = output.join("summary.json");
    let bytes = serde_json::to_vec_pretty(&summary).map_err(|why| why.to_string())?;
    fs::write(&path, bytes).map_err(|why| format!("{}: {why}", path.display()))
}

fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

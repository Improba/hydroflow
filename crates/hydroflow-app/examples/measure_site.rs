//! Local timing harness for the pinned coastal inputs verified by scripts/measure_site.py.

use std::{
    env,
    fs::{self, File},
    io::Write,
    path::Path,
    process::ExitCode,
    time::{Duration, Instant},
};

use hydroflow_engine::solver2d::{BoundaryBalance, integrate_threaded};
use hydroflow_model::hydraulic::{
    Boundaries, Boundary, HydraulicStudy, MAX_STEPS, Manning, Roughness, Stop,
};
use serde::Serialize;
use serde_json::{Value, json};

const NX: usize = 600;
const NY: usize = 1600;
const CELLS: usize = NX * NY;
const FRAME_BYTES: usize = CELLS * 24;
const PERIOD_S: u32 = 60;

#[derive(Clone, Copy)]
enum Mode {
    ClippedWrite,
    Clipped,
    Unclipped,
}

impl Mode {
    fn period(self) -> Option<u32> {
        match self {
            Self::ClippedWrite | Self::Clipped => Some(PERIOD_S),
            Self::Unclipped => None,
        }
    }
}

fn read_field(input: &Path, name: &str) -> Result<Vec<f64>, String> {
    let path = input.join(name);
    let bytes = fs::read(&path).map_err(|why| format!("{}: {why}", path.display()))?;
    if bytes.len() != CELLS * 4 {
        return Err(format!(
            "{name}: expected {} bytes, got {}",
            CELLS * 4,
            bytes.len()
        ));
    }
    Ok(bytes
        .chunks_exact(4)
        .map(|cell| f64::from(f32::from_le_bytes(cell.try_into().expect("four bytes"))))
        .collect())
}

fn study(input: &Path, duration_s: f64) -> Result<HydraulicStudy, String> {
    Ok(HydraulicStudy {
        schema_version: 1,
        nx: NX,
        ny: NY,
        dx: 10.0,
        dy: 10.0,
        gravity: 9.81,
        cfl: 0.5,
        dry_depth: 1e-6,
        bed: read_field(input, "z.f32")?,
        h: read_field(input, "h0.f32")?,
        qx: read_field(input, "hu0.f32")?,
        qy: read_field(input, "hv0.f32")?,
        scheme: None,
        boundaries: Some(Boundaries {
            west: Boundary::Wall,
            north: Boundary::Wall,
            east: Boundary::Outflow,
            south: Boundary::Outflow,
        }),
        manning: Some(Manning {
            default: Roughness {
                n: 0.035,
                source: "Pinned R0 coastal reference".into(),
            },
            zones: Vec::new(),
            zone_ids: Vec::new(),
        }),
        structures: vec![],
        division: None,
        stop: Stop::Time(duration_s),
    })
}

#[derive(Serialize)]
struct Sample {
    step: u64,
    time_s: f64,
    volume_m3: f64,
    wall_s: f64,
    observer_s: f64,
    archive_write_s: f64,
}

struct Measurements {
    started: Option<Instant>,
    times: Vec<f64>,
    samples: Vec<Sample>,
    snapshot: Vec<u8>,
    balance: BoundaryBalance,
    observer_time: Duration,
    archive_write_time: Duration,
    frames_written: usize,
}

impl Measurements {
    fn new() -> Self {
        Self {
            started: None,
            times: Vec::with_capacity(MAX_STEPS as usize + 1),
            samples: Vec::new(),
            snapshot: Vec::with_capacity(FRAME_BYTES),
            balance: BoundaryBalance::default(),
            observer_time: Duration::ZERO,
            archive_write_time: Duration::ZERO,
            frames_written: 0,
        }
    }

    fn observe(
        &mut self,
        clock: (u64, f64),
        state: [&[f64]; 3],
        balance: BoundaryBalance,
        sample: bool,
        archive: Option<&mut File>,
    ) -> Result<(), String> {
        let entered = Instant::now();
        let started = *self.started.get_or_insert(entered);
        let (step, time_s) = clock;
        self.times.push(time_s);
        self.balance = balance;
        if !sample {
            self.observer_time += entered.elapsed();
            return Ok(());
        }
        let volume_m3 = state[0].iter().sum::<f64>() * 100.0;
        if !volume_m3.is_finite()
            || state
                .iter()
                .flat_map(|field| field.iter())
                .any(|x| !x.is_finite())
        {
            self.observer_time += entered.elapsed();
            return Err(format!(
                "nonfinite observed state at step {step}, t={time_s}"
            ));
        }

        self.snapshot.clear();
        for field in state {
            for value in field {
                self.snapshot.extend_from_slice(&value.to_le_bytes());
            }
        }
        let mut result = Ok(());
        if let Some(file) = archive {
            let start_write = Instant::now();
            result = file.write_all(&self.snapshot);
            self.archive_write_time += start_write.elapsed();
            self.frames_written += usize::from(result.is_ok());
        }
        self.observer_time += entered.elapsed();
        self.samples.push(Sample {
            step,
            time_s,
            volume_m3,
            wall_s: started.elapsed().as_secs_f64(),
            observer_s: self.observer_time.as_secs_f64(),
            archive_write_s: self.archive_write_time.as_secs_f64(),
        });
        result.map_err(|why| format!("archive write failed at step {step}, t={time_s}: {why}"))
    }

    fn save(&self, output: &Path) -> Vec<String> {
        let mut errors = Vec::new();
        let times: Vec<_> = self
            .times
            .iter()
            .flat_map(|time| time.to_le_bytes())
            .collect();
        if let Err(why) = fs::write(output.join("clock.f64"), times) {
            errors.push(format!("cannot persist accepted clocks: {why}"));
        }
        if !self.snapshot.is_empty()
            && let Err(why) = fs::write(output.join("last_sample.f64"), &self.snapshot)
        {
            errors.push(format!("cannot persist last sampled fields: {why}"));
        }
        errors
    }
}

fn run(args: &[String], record: &mut Value) -> Result<(), String> {
    let [input, output, threads, duration, name] = args else {
        return Err("usage: measure_site INPUT OUTPUT THREADS DURATION_S MODE".into());
    };
    let threads: usize = threads.parse().map_err(|_| "invalid worker count")?;
    let duration: u32 = duration.parse().map_err(|_| "invalid duration")?;
    if duration == 0 || duration > 3600 || !duration.is_multiple_of(PERIOD_S) {
        return Err("duration must be a positive multiple of 60 seconds, at most 3600".into());
    }
    let mode = match name.as_str() {
        "clipped_write" => Mode::ClippedWrite,
        "clipped_no_write" => Mode::Clipped,
        "unclipped_no_write" => Mode::Unclipped,
        _ => return Err(format!("unknown mode {name:?}")),
    };
    let duration_s = f64::from(duration);
    record["mode"] = json!(name);
    record["requested_threads"] = json!(threads);
    record["target_s"] = json!(duration);
    record["output_period_s"] = json!(mode.period());

    let load = Instant::now();
    let study = study(Path::new(input), duration_s)?;
    record["input_load_s"] = json!(load.elapsed().as_secs_f64());
    let output = Path::new(output);
    let mut archive = if matches!(mode, Mode::ClippedWrite) {
        Some(
            File::create(output.join("frames.f64"))
                .map_err(|why| format!("open archive: {why}"))?,
        )
    } else {
        None
    };

    let mut measured = Measurements::new();
    let call = Instant::now();
    let result = integrate_threaded(
        &study,
        None,
        mode.period(),
        threads,
        |step, time, h, x, y, b| {
            let sample = step == 0
                || time == duration_s
                || mode
                    .period()
                    .is_some_and(|period| time % f64::from(period) == 0.0);
            measured.observe((step, time), [h, x, y], b, sample, archive.as_mut())?;
            Ok(true)
        },
    );
    let ended = Instant::now();
    let steps = measured.times.len().checked_sub(1);
    let time = measured.times.last().copied();
    record["engine_call_s"] = json!(ended.duration_since(call).as_secs_f64());
    record["integration_s"] = json!(
        measured
            .started
            .map(|s| ended.duration_since(s).as_secs_f64())
    );
    record["observer_s"] = json!(measured.observer_time.as_secs_f64());
    record["archive_write_s"] = json!(measured.archive_write_time.as_secs_f64());
    record["archive_frames_written"] = json!(measured.frames_written);
    record["accepted_updates"] = json!(steps);
    record["last_accepted_time_s"] = json!(time);
    record["sampled_states"] = json!(measured.samples);
    if time.is_some() {
        record["last_accepted_boundary_balance"] = json!({
            "inflow_m3": measured.balance.inflow_m3,
            "outflow_m3": measured.balance.outflow_m3,
            "backflow_m3": measured.balance.backflow_m3,
            "first_backflow_s": measured.balance.first_backflow_s,
            "first_approximate_outflow_s": measured.balance.first_approximate_outflow_s,
        });
    }
    let effective = result.as_ref().copied().ok();
    // Any observer call establishes that the engine started the requested pool.
    record["effective_threads"] = json!(effective.or(measured.started.map(|_| threads)));
    record["artifact_errors"] = json!(measured.save(output));
    result?;
    if effective != Some(threads) || time != Some(duration_s) {
        return Err(
            "engine returned before reaching the requested configuration and duration".into(),
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    let mut record = json!({
        "commit": env!("HYDROFLOW_COMMIT"),
        "compiler": env!("HYDROFLOW_COMPILER"),
        "nx": NX,
        "ny": NY,
        "step_limit": MAX_STEPS,
    });
    let args: Vec<_> = env::args().skip(1).collect();
    let result = run(&args, &mut record);
    record["status"] = json!(if result.is_ok() {
        "completed"
    } else {
        "failed"
    });
    record["error"] = json!(result.as_ref().err());
    println!("{record}");
    if result.is_ok()
        && record["artifact_errors"]
            .as_array()
            .is_some_and(Vec::is_empty)
    {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

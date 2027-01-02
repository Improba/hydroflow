//! Local timing harness for the dense solver, invoked by scripts/measure_threads.py.

use std::io::{self, BufWriter, Write};
use std::time::Instant;
use std::{env, error::Error};

use hydroflow_engine::solver2d::integrate_threaded;
use hydroflow_model::hydraulic::{HydraulicStudy, Stop};
use serde_json::json;

const SIDE: usize = 384;
const CELLS: usize = SIDE * SIDE;

fn dense_study(steps: u64) -> HydraulicStudy {
    let mut study = HydraulicStudy {
        schema_version: 1,
        nx: SIDE,
        ny: SIDE,
        dx: 1.0,
        dy: 1.0,
        gravity: 9.81,
        cfl: 0.45,
        dry_depth: 1e-6,
        bed: Vec::with_capacity(CELLS),
        h: Vec::with_capacity(CELLS),
        qx: Vec::with_capacity(CELLS),
        qy: Vec::with_capacity(CELLS),
        scheme: None,
        boundaries: None,
        manning: None,
        structures: vec![],
        division: None,
        stop: Stop::Steps(steps),
    };
    for i in 0..CELLS {
        let x = i % SIDE;
        let y = i / SIDE;
        // Each cell has a distinct bed value, so neither axis can reuse stencils.
        study.bed.push(i as f64 / 1_048_576.0);
        study.h.push(1.0 + ((11 * x + 17 * y) % 97) as f64 / 256.0);
        study
            .qx
            .push(((13 * x + 7 * y) % 41) as f64 / 256.0 - 0.125);
        study
            .qy
            .push(((5 * x + 19 * y) % 61) as f64 / 256.0 - 0.125);
    }
    study
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [threads, steps] = args.as_slice() else {
        return Err("usage: measure_threads THREADS STEPS".into());
    };
    let threads: usize = threads.parse()?;
    let steps: u64 = steps.parse()?;
    let study = dense_study(steps);
    study.validate()?;

    let mut start = None;
    let mut final_sample = None;
    let mut state = Vec::with_capacity(3 * CELLS);
    let effective = integrate_threaded(&study, None, None, threads, |step, time, h, qx, qy, _| {
        if step == 0 {
            start = Some(Instant::now());
        }
        if step == steps {
            let elapsed = start.ok_or("initial state missing")?.elapsed();
            for ((&h, &qx), &qy) in h.iter().zip(qx).zip(qy) {
                state.extend_from_slice(&[h, qx, qy]);
            }
            final_sample = Some((elapsed, time));
        }
        Ok(true)
    })?;
    let (elapsed, simulated_s) = final_sample.ok_or("final state missing")?;
    if state.len() != 3 * CELLS || state.iter().any(|value| !value.is_finite()) {
        return Err("invalid final state".into());
    }

    let mut stdout = BufWriter::new(io::stdout().lock());
    let metadata = json!({
        "commit": env!("HYDROFLOW_COMMIT"),
        "compiler": env!("HYDROFLOW_COMPILER"),
        "nx": study.nx,
        "ny": study.ny,
        "requested_threads": threads,
        "effective_threads": effective,
        "steps": steps,
        "integration_s": elapsed.as_secs_f64(),
        "simulated_s": simulated_s,
    });
    writeln!(stdout, "{metadata}")?;
    for value in state {
        stdout.write_all(&value.to_le_bytes())?;
    }
    stdout.flush()?;
    Ok(())
}

//! Private CUDA companion for a launcher from the same checkout.

use hydroflow_app::{HydraulicBackend, HydraulicObserver, execute_accelerated, runner_identity};
use hydroflow_engine::solver2d::{BoundaryBalance, Restart};
use hydroflow_gpu::Session;
use hydroflow_model::{
    hydraulic::{HydraulicStudy, Stop},
    manifest::{EngineProvenance, RunId},
    study::MAX_THREADS,
};
use std::{env, path::Path, process::ExitCode};

struct Cuda;

impl HydraulicBackend for Cuda {
    fn integrate(
        &mut self,
        study: &HydraulicStudy,
        restart: Option<&Restart>,
        period_s: Option<u32>,
        expected: &EngineProvenance,
        observer: &mut HydraulicObserver<'_>,
    ) -> Result<(), String> {
        let mut session = Session::new_observed(study, restart, period_s)?;
        let identity = runner_identity(expected.threads.get()).map_err(|e| e.to_string())?;
        if &session.provenance(identity)? != expected {
            return Err("CUDA device or build changed since preflight. Start a new run.".into());
        }

        // Every accepted state contributes to diagnostics and stop decisions.
        // The common observer alone decides when to publish a field frame.
        session.run(
            |_, _| true,
            |step, time, h, x, y, balance| observer(step, time, [h, x, y], balance),
        )?;
        Ok(())
    }
}

fn probe(threads: u32) -> Result<(), String> {
    if !(1..=MAX_THREADS).contains(&threads) {
        return Err("invalid host worker count".into());
    }
    let engine = runner_identity(threads).map_err(|e| e.to_string())?;
    // Exercise actual compilation, dispatch and readback before publishing
    // an identity. A driver banner cannot establish a working installation.
    let study = HydraulicStudy {
        schema_version: 1,
        nx: 4,
        ny: 4,
        dx: 1.0,
        dy: 1.0,
        gravity: 9.81,
        cfl: 0.5,
        dry_depth: 1e-6,
        bed: vec![0.0; 16],
        h: vec![1.0; 16],
        qx: vec![0.0; 16],
        qy: vec![0.0; 16],
        scheme: None,
        boundaries: None,
        manning: None,
        structures: vec![],
        division: None,
        stop: Stop::Steps(1),
    };
    let mut session = Session::new_observed(&study, None, None)?;
    let mut observed = false;
    let report = session.run(
        |step, _| step == 1,
        |_, _, h, x, y, _: BoundaryBalance| {
            observed = h == study.h && x == study.qx && y == study.qy;
            Ok(true)
        },
    )?;
    if !observed || !report.completed || report.stats["launch_count"] != 1 {
        return Err("CUDA preflight failed the one-step lake check".into());
    }
    let actual = session.provenance(engine)?;
    serde_json::to_writer(std::io::stdout().lock(), &actual).map_err(|e| e.to_string())
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [root, id] = args.as_slice() else {
        return Err("expected run root and ID or --probe THREADS".into());
    };
    let id = id.to_str().ok_or("expected a UTF-8 argument")?;
    if root == "--probe" {
        return probe(id.parse().map_err(|_| "invalid host worker count")?);
    }
    let id = RunId::new(id).map_err(|e| e.to_string())?;
    execute_accelerated(Path::new(root), &id, &mut Cuda).map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("CUDA runner failed: {message}");
            ExitCode::FAILURE
        }
    }
}

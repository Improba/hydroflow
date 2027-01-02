#![cfg(feature = "cuda")]

use hydroflow_engine::solver2d::{self, Restart};
use hydroflow_gpu::Session;
use hydroflow_model::{
    hydraulic::{Boundaries, Boundary, HydraulicStudy, Stop},
    manifest::{ExecutionTarget, FloatPrecision, RunManifest},
    study::Model,
};

fn grid() -> HydraulicStudy {
    let n = 19 * 11;
    HydraulicStudy {
        schema_version: 1,
        nx: 19,
        ny: 11,
        dx: 1.0,
        dy: 1.0,
        gravity: 9.81,
        cfl: 0.45,
        dry_depth: 1e-6,
        bed: vec![0.0; n],
        h: vec![0.0; n],
        qx: vec![0.0; n],
        qy: vec![0.0; n],
        manning: None,
        scheme: None,
        boundaries: None,
        structures: vec![],
        division: None,
        stop: Stop::Steps(12),
    }
}

#[test]
fn rejects_periodic_seams_before_dispatch() {
    let mut study = grid();
    let side = Boundary::Periodic { bed_offset_m: 0.0 };
    study.boundaries = Some(Boundaries {
        west: side.clone(),
        east: side,
        ..Default::default()
    });
    let error = Session::new(&study, None, None).err().unwrap();
    assert!(error.to_lowercase().contains("periodic"), "{error}");
}

#[test]
#[ignore = "requires an accessible CUDA device and NVRTC"]
fn dry_halo_updates_partial_blocks_and_keeps_inactive_films() {
    let mut study = grid();
    // The front must enter a dry neighbour across the 128-thread boundary.
    study.h[127] = 1.0;
    study.h[20] = 5e-7;
    study.qy[20] = 0.1;
    let mut reference = Vec::new();
    solver2d::solve(&study, |_, time, h, x, y| {
        reference.push((time, h.to_vec(), x.to_vec(), y.to_vec()));
        Ok(())
    })
    .unwrap();
    assert!(reference[1].1[128] > 0.0);
    let mut session = Session::new(&study, None, None).unwrap();
    let mut last = 0;
    let report = session
        .run(
            |_, _| true,
            |step, time, h, x, y, _| {
                let cpu = &reference[step as usize];
                assert_eq!(time, cpu.0);
                assert_eq!(h, cpu.1);
                assert_eq!(x, cpu.2);
                assert_eq!(y, cpu.3);
                last = step;
                Ok(true)
            },
        )
        .unwrap();
    assert!(report.completed);
    assert_eq!(last, 12);
    assert_eq!(report.steps, last);

    // Use a real device name on a test manifest. Do not publish this synthetic run.
    let mut example: RunManifest = serde_json::from_str(include_str!(
        "../../../crates/hydroflow-model/examples/manifest.json"
    ))
    .unwrap();
    example.model = Model::Swe2d;
    example.engine = session.provenance(example.engine).unwrap();
    example.validate().unwrap();
    let raw = serde_json::to_vec(&example).unwrap();
    let parsed: RunManifest = serde_json::from_slice(&raw).unwrap();
    assert_eq!(parsed.engine, example.engine);
    assert_eq!(parsed.engine.precision, FloatPrecision::F64);
    let ExecutionTarget::Cuda {
        device,
        build: Some(build),
    } = parsed.engine.execution
    else {
        panic!("expected CUDA")
    };
    assert!(build.prec_div && build.prec_sqrt && !build.fmad && !build.ftz);
    assert_eq!(
        build.nvrtc.as_str(),
        report.stats["compiler"]["version"].as_str().unwrap()
    );
    assert_eq!(
        device.as_str(),
        report.stats["adapter"]["name"].as_str().unwrap()
    );
}

#[test]
#[ignore = "requires an accessible CUDA device and NVRTC"]
fn restart_carries_clock_and_stops_before_new_observations() {
    let mut study = grid();
    study.h.fill(2.0);
    let mut saved = None;
    solver2d::integrate(&study, None, None, |step, time, h, x, y, balance| {
        if step == 5 {
            saved = Some(Restart {
                enriched: None,
                faces: None,
                openings: None,
                fine: None,
                step,
                time,
                h: h.to_vec(),
                qx: x.to_vec(),
                qy: y.to_vec(),
                balance,
            });
        }
        Ok(step < 5)
    })
    .unwrap();
    let state = saved.unwrap();
    let mut session = Session::new(&study, Some(&state), None).unwrap();
    let mut visits = Vec::new();
    let report = session
        .run(
            |step, _| step == 5 || step >= 8,
            |step, time, h, _, _, _| {
                visits.push(step);
                if step == 5 {
                    assert_eq!(time, state.time);
                }
                assert_eq!(h, state.h);
                Ok(step != 8)
            },
        )
        .unwrap();
    assert!(!report.completed);
    assert_eq!(visits, [5, 8]);
    assert!(session.continue_closed(1.0).is_err());
    assert!(
        session
            .run(|_, _| true, |_, _, _, _, _, _| Ok(true))
            .is_err()
    );
}

#[test]
#[ignore = "requires an accessible CUDA device and NVRTC"]
fn stationary_clock_needs_no_kernel() {
    let mut study = grid();
    study.stop = Stop::Time(2.5);
    let mut times = Vec::new();
    let result = hydroflow_gpu::integrate(
        &study,
        None,
        Some(1),
        |_, _| true,
        |_, time, h, _, _, _| {
            times.push(time);
            assert!(h.iter().all(|v| *v == 0.0));
            Ok(true)
        },
    )
    .unwrap();
    assert_eq!(times, [0.0, 1.0, 2.0, 2.5]);
    assert_eq!(result.stats["launch_count"], 0);
}

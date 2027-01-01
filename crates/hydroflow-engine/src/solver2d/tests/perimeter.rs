use hydroflow_model::hydraulic::{Boundaries, Boundary, Interpolation, Sample, Signal, Stop};

use super::basin;
use crate::solver2d::{BoundaryBalance, Restart, integrate, perimeter::Perimeter};

fn gather(perimeter: &Perimeter, rows: &[[f64; 4]]) -> Vec<[f64; 4]> {
    perimeter
        .indices()
        .iter()
        .map(|&i| rows[i as usize])
        .collect()
}

#[test]
fn partition_corner_gathers_inward_cells_and_keeps_each_face_separate() {
    let mut study = basin(5, 5);
    study.dy = 2.0;
    study.bed[0] = 0.5;
    study.qx[0] = -0.5;
    study.qy[0] = 0.25;
    study.qx[5] = 0.25;
    let partition = Boundary::Partition {
        outflow: vec![true, false, true, false, false],
    };
    study.boundaries = Some(Boundaries {
        west: partition.clone(),
        south: partition,
        ..Boundaries::default()
    });

    let mut perimeter = Perimeter::new(&study, None, None).unwrap();
    assert_eq!(
        perimeter.indices(),
        &[
            0, 1, 2, 3, 4, 5, 7, 9, 10, 11, 14, 15, 19, 20, 21, 22, 23, 24
        ]
    );
    assert_eq!(perimeter.bed()[0], [-0.5, -0.25, -0.5, -0.25]);
    let edges = gather(&perimeter, &perimeter.initial());
    let (dt, end, waves) = perimeter.prepare(0.0, [2.5, 2.25], &edges).unwrap();
    assert!(waves);
    assert_eq!(end, 0.75 / (2.0 * 2.25));

    let fluxes = perimeter.fluxes();
    // Both open faces see a bed rise of 1/2. Their normal pressures are
    // 2 + 2 from hydrostatics and slope, plus the squared normal velocity.
    assert_eq!(fluxes[0], [-0.5, 4.25, 4.25, -0.125]);
    assert_eq!(fluxes[10], [0.25, 4.0625, 4.0625, -0.125]);
    assert_eq!(fluxes[1][0], 0.0);
    assert_eq!(fluxes[1][3], 0.0);
    assert_eq!(fluxes[19], [0.0, 2.0, 2.0, 0.0]);
    assert_eq!(perimeter.balance(), BoundaryBalance::default());
    assert!(perimeter.accept(dt / 2.0).is_err());
    perimeter.accept(dt).unwrap();
    assert!(perimeter.accept(dt).is_err());
    assert_eq!(
        perimeter.balance(),
        BoundaryBalance {
            inflow_m3: 0.25 * dt,
            outflow_m3: dt,
            backflow_m3: 0.25 * dt,
            first_backflow_s: Some(0.0),
            first_approximate_outflow_s: Some(0.0),
            first_loose_level_s: None,
            ..Default::default()
        }
    );
    integrate(&study, None, None, |step, time, _, _, _, balance| {
        if step == 1 {
            assert_eq!(time.to_bits(), end.to_bits());
            assert_eq!(balance, perimeter.balance());
        }
        Ok(true)
    })
    .unwrap();
}

#[test]
fn prescribed_trace_supplies_cfl_speeds_and_breakpoints() {
    let mut study = basin(1, 1);
    study.stop = Stop::Time(2.0);
    study.boundaries = Some(Boundaries {
        west: Boundary::Level {
            stage_m: Signal::Constant(2.25),
            tangent_m_s: Signal::Series {
                interpolation: Interpolation::Hold,
                samples: vec![
                    Sample {
                        time_s: 0.0,
                        value: 4.0,
                    },
                    Sample {
                        time_s: 0.125,
                        value: 12.0,
                    },
                ],
            },
        },
        ..Boundaries::default()
    });
    let mut perimeter = Perimeter::new(&study, None, Some(1)).unwrap();
    let edges = perimeter.initial();
    // The west trace has h=9/4, un=-2, ut=4 and c=3. The cell
    // alone would produce dt=3/16, crossing the boundary signal knot.
    assert_eq!(
        perimeter.prepare(0.0, [2.0; 2], &edges).unwrap(),
        (0.0625, 0.0625, true)
    );

    if let Some(sides) = &mut study.boundaries
        && let Boundary::Level {
            tangent_m_s: Signal::Series { samples, .. },
            ..
        } = &mut sides.west
    {
        samples[1].time_s = 0.03125;
    }
    let mut perimeter = Perimeter::new(&study, None, Some(1)).unwrap();
    assert_eq!(
        perimeter.prepare(0.0, [2.0; 2], &edges).unwrap(),
        (0.03125, 0.03125, true)
    );
    assert_eq!(perimeter.fluxes()[0], [4.5, 19.125, 19.125, 18.0]);
    assert_eq!(perimeter.fluxes()[1], [0.0, 2.0, 2.0, 0.0]);
}

#[test]
fn restored_dry_state_clips_absolute_outputs_and_resets_only_closed_intervals() {
    let mut study = basin(1, 1);
    study.stop = Stop::Time(2.5);
    study.h[0] = 0.0;
    study.qx[0] = 1.0;
    study.qy[0] = -1.0;
    let saved = Restart {
        enriched: None,
        faces: None,
        openings: None,
        fine: None,
        step: 1,
        time: 1.0,
        h: vec![0.0],
        qx: vec![0.0],
        qy: vec![0.0],
        balance: BoundaryBalance::default(),
    };
    assert_eq!(
        Perimeter::new(&study, None, None).unwrap().initial(),
        vec![[0.0; 4]]
    );
    let mut perimeter = Perimeter::new(&study, Some(&saved), Some(1)).unwrap();
    assert_eq!(perimeter.initial(), vec![[0.0; 4]]);
    let edges = perimeter.initial();
    assert_eq!(
        perimeter.prepare(1.0, [0.0; 2], &edges).unwrap(),
        (1.0, 2.0, false)
    );
    perimeter.accept(1.0).unwrap();
    assert_eq!(
        perimeter.prepare(2.0, [0.0; 2], &edges).unwrap(),
        (0.5, 2.5, false)
    );
    perimeter.accept(0.5).unwrap();
    assert!(perimeter.prepare(2.5, [0.0; 2], &edges).is_err());
    assert!(perimeter.continue_closed(0.5).is_err());

    let mut perimeter = Perimeter::new(&study, None, None).unwrap();
    assert!(perimeter.continue_closed(0.5).is_err());
    assert_eq!(
        perimeter.prepare(0.0, [0.0; 2], &edges).unwrap(),
        (2.5, 2.5, false)
    );
    perimeter.accept(2.5).unwrap();
    assert!(perimeter.continue_closed(f64::INFINITY).is_err());
    perimeter.continue_closed(0.5).unwrap();
    assert_eq!(
        perimeter.prepare(0.0, [0.0; 2], &edges).unwrap(),
        (0.5, 0.5, false)
    );
    perimeter.accept(0.5).unwrap();
    assert_eq!(perimeter.balance(), BoundaryBalance::default());
}

#[test]
fn malformed_inputs_are_rejected_before_launch() {
    let mut study = basin(1, 1);
    let mut perimeter = Perimeter::new(&study, None, None).unwrap();
    let edges = perimeter.initial();
    assert!(perimeter.accept(1.0).is_err());
    assert!(perimeter.prepare(f64::MAX, [2.0; 2], &edges).is_err());
    assert!(perimeter.prepare(0.0, [f64::NAN, 2.0], &edges).is_err());
    assert!(perimeter.prepare(0.0, [2.0; 2], &[]).is_err());
    assert!(
        perimeter
            .prepare(0.0, [2.0; 2], &[[1.0, 0.0, f64::INFINITY, 0.0]])
            .is_err()
    );
    assert!(perimeter.prepare(0.0, [0.0; 2], &edges).is_err());
    assert!(Perimeter::new(&study, None, Some(0)).is_err());

    let periodic = Boundary::Periodic { bed_offset_m: 0.0 };
    study.boundaries = Some(Boundaries {
        west: periodic.clone(),
        east: periodic,
        ..Boundaries::default()
    });
    assert!(Perimeter::new(&study, None, None).is_err());
    study.nx = usize::MAX;
    assert!(Perimeter::new(&study, None, None).is_err());
}

#[test]
fn river_conditions_are_refused_by_the_external_solver() {
    let level = Boundary::RiverLevel {
        stage_m: Signal::Constant(1.0),
    };
    let segments = Boundary::Segments {
        parts: vec![level.clone()],
        faces: vec![0],
    };
    for east in [level, segments] {
        let mut study = basin(3, 1);
        study.boundaries = Some(Boundaries {
            east,
            ..Default::default()
        });
        let error = Perimeter::new(&study, None, None).err().unwrap();
        assert!(error.contains("does not support river"), "{error}");
    }
}

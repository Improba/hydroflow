use hydroflow_engine::{
    Real,
    solver2d::{BoundaryBalance, Restart, integrate, solve_with_balance},
};
use hydroflow_model::hydraulic::{
    Boundaries, Boundary, HydraulicStudy, Interpolation, MAX_STEPS, Manning, Roughness, Sample,
    Signal, Stop,
};

fn channel() -> HydraulicStudy {
    let (nx, ny) = (5, 3);
    let cells = nx * ny;
    HydraulicStudy {
        schema_version: 1,
        nx,
        ny,
        dx: 3.0,
        dy: 2.0,
        gravity: 4.0,
        cfl: 0.75,
        dry_depth: 1e-6,
        bed: vec![0.0; cells],
        h: vec![1.0; cells],
        qx: vec![0.75; cells],
        qy: vec![-0.0; cells],
        manning: Some(Manning {
            default: Roughness {
                n: 0.03,
                source: "Test assumption".into(),
            },
            zones: vec![],
            zone_ids: vec![],
        }),
        scheme: None,
        structures: vec![],
        division: None,
        boundaries: Some(Boundaries {
            west: Boundary::Outflow,
            east: Boundary::Level {
                stage_m: Signal::Series {
                    interpolation: Interpolation::Hold,
                    samples: vec![
                        Sample {
                            time_s: 0.0,
                            value: 1.0,
                        },
                        Sample {
                            time_s: 0.7,
                            value: 1.01,
                        },
                        Sample {
                            time_s: 2.0,
                            value: 1.0,
                        },
                        Sample {
                            time_s: 2.25,
                            value: 0.995,
                        },
                    ],
                },
                tangent_m_s: Signal::Constant(0.0),
            },
            ..Default::default()
        }),
        stop: Stop::Time(3.0),
    }
}

fn trajectory(
    study: &HydraulicStudy,
    saved: Option<&Restart>,
    period: Option<u32>,
    until: u64,
) -> Vec<Restart> {
    let mut states = Vec::new();
    integrate(study, saved, period, |step, time, h, qx, qy, balance| {
        states.push(Restart {
            enriched: None,
            faces: None,
            openings: None,
            fine: None,
            step,
            time,
            h: h.to_vec(),
            qx: qx.to_vec(),
            qy: qy.to_vec(),
            balance,
        });
        Ok(step < until)
    })
    .unwrap();
    states
}

fn bits(s: &Restart) -> Vec<u64> {
    let b = s.balance;
    let mut data = vec![
        s.step,
        s.time.to_bits(),
        b.inflow_m3.to_bits(),
        b.outflow_m3.to_bits(),
        b.backflow_m3.to_bits(),
    ];
    for warning in [b.first_backflow_s, b.first_approximate_outflow_s] {
        data.push(warning.map_or(u64::MAX, Real::to_bits));
    }
    data.extend(s.h.iter().chain(&s.qx).chain(&s.qy).map(|v| v.to_bits()));
    data
}

#[test]
fn every_interruption_reproduces_absolute_times_fields_and_boundary_history() {
    let study = channel();
    let all = trajectory(&study, None, Some(1), MAX_STEPS);
    let times: Vec<_> = all.iter().map(|s| s.time).collect();
    for target in [0.0, 0.7, 1.0, 2.0, 2.25, 3.0] {
        assert_eq!(times.iter().filter(|&&t| t == target).count(), 1);
    }
    let last = all.last().unwrap();
    assert!(last.balance.inflow_m3 > 0.0 && last.balance.outflow_m3 > 0.0);
    assert_eq!(last.balance.first_backflow_s, Some(0.0));
    assert_eq!(last.balance.first_approximate_outflow_s, Some(0.0));
    for split in 0..all.len() - 1 {
        let start = trajectory(&study, None, Some(1), split as u64);
        assert_eq!(start.len(), split + 1);
        let saved = start.last().unwrap();
        assert_eq!(bits(saved), bits(&all[split]));
        saved.validate(&study, Some(1)).unwrap();
        let resumed = trajectory(&study, Some(saved), Some(1), MAX_STEPS);
        assert_eq!(resumed.len(), all.len() - split);
        for (observed, expected) in resumed.iter().zip(&all[split..]) {
            assert_eq!(bits(observed), bits(expected));
        }
    }
}

#[test]
fn no_period_and_legacy_solve_match_including_last_balance() {
    let study = channel();
    let states = trajectory(&study, None, None, MAX_STEPS);
    let mut count = 0;
    let balance = solve_with_balance(&study, |step, time, h, x, y| {
        let expected = &states[count];
        assert_eq!(step, expected.step);
        assert_eq!(time.to_bits(), expected.time.to_bits());
        let fields = |v: &[Real]| v.iter().map(|e| e.to_bits()).collect::<Vec<_>>();
        assert_eq!(fields(h), fields(&expected.h));
        assert_eq!(fields(x), fields(&expected.qx));
        assert_eq!(fields(y), fields(&expected.qy));
        count += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!(count, states.len());
    assert_eq!(balance, states.last().unwrap().balance);
}

#[test]
fn stationary_updates_keep_the_clock_and_project_only_on_initialization() {
    let mut study = channel();
    study.boundaries = None;
    study.h.fill(0.0);
    study.stop = Stop::Time(7.5);
    let states = trajectory(&study, None, Some(3), MAX_STEPS);
    assert_eq!(
        states.iter().map(|s| s.time).collect::<Vec<_>>(),
        [0.0, 3.0, 6.0, 7.5]
    );
    assert!(
        states[0]
            .qx
            .iter()
            .chain(&states[0].qy)
            .all(|x| x.to_bits() == 0)
    );
    let resume = trajectory(&study, Some(&states[0]), Some(3), MAX_STEPS);
    assert_eq!(states, resume);
    study.stop = Stop::Steps(4);
    let subset = trajectory(&study, Some(&states[0]), Some(3), MAX_STEPS);
    assert_eq!(
        subset.iter().map(|s| s.time).collect::<Vec<_>>(),
        [0.0, 1.0, 2.0, 3.0, 4.0]
    );
    assert!(subset.last().unwrap().validate(&study, Some(3)).is_err());
}

#[test]
fn a_restore_cannot_reset_the_global_step_cap() {
    let study = channel();
    let mut saved = trajectory(&study, None, None, 1).pop().unwrap();
    saved.step = MAX_STEPS - 1;
    let mut indices = Vec::new();
    let err = integrate(&study, Some(&saved), None, |i, _, _, _, _, _| {
        indices.push(i);
        Ok(true)
    })
    .unwrap_err();
    assert_eq!(indices, [MAX_STEPS - 1, MAX_STEPS]);
    assert!(err.contains("stop time not reached"), "{err}");
}

#[test]
fn invalid_checkpoints_are_rejected_before_observation() {
    let study = channel();
    let states = trajectory(&study, None, Some(1), MAX_STEPS);
    let reject = |saved: &Restart| {
        assert!(saved.validate(&study, Some(1)).is_err());
        assert!(integrate(&study, Some(saved), Some(1), |_, _, _, _, _, _| panic!()).is_err());
    };
    reject(states.last().unwrap());
    assert!(integrate(&study, None, Some(0), |_, _, _, _, _, _| panic!()).is_err());
    for corrupt in 0..19 {
        let mut saved = states[1].clone();
        match corrupt {
            0 => saved.step = MAX_STEPS,
            1 => saved.time = 0.0,
            2 => saved.time = Real::NAN,
            3 => saved.time = 1.5,
            4 => saved.time = -0.5,
            5 => saved.step = 0,
            6 => saved.h.clear(),
            7 => saved.qx.push(0.0),
            8 => saved.qy.clear(),
            9 => saved.h[2] = -1.0,
            10 => saved.qx[3] = Real::INFINITY,
            11 => saved.qy[0] = Real::NAN,
            12 => saved.h[1] = study.dry_depth,
            13 => saved.balance.backflow_m3 = saved.balance.inflow_m3.next_up(),
            14 => saved.balance.first_backflow_s = None,
            15 => saved.balance.first_approximate_outflow_s = Some(saved.time),
            16 => saved.balance.inflow_m3 = Real::NAN,
            17 => saved.balance.outflow_m3 = -0.25,
            _ => saved.balance.first_backflow_s = Some(-1.0),
        }
        reject(&saved);
    }
    let mut initial = states[0].clone();
    initial.qy[0] = 0.0; // the original wet cell holds negative zero
    reject(&initial);
    initial = states[0].clone();
    initial.balance = BoundaryBalance {
        outflow_m3: 1.0,
        ..Default::default()
    };
    reject(&initial);
}

#[test]
fn stopping_at_a_knot_precedes_validation_of_the_following_step() {
    let mut study = channel();
    let Boundary::Level { stage_m, .. } = &mut study.boundaries.as_mut().unwrap().east else {
        unreachable!()
    };
    *stage_m = Signal::Series {
        interpolation: Interpolation::Hold,
        samples: vec![
            Sample {
                time_s: 0.0,
                value: 1.0,
            },
            Sample {
                time_s: 0.125,
                value: 0.0,
            },
        ],
    };
    let saved = trajectory(&study, None, Some(1), 1).pop().unwrap();
    assert_eq!(saved.time, 0.125);
    let mut calls = 0;
    let err = integrate(
        &study,
        Some(&saved),
        Some(1),
        |step, t, _, _, _, balance| {
            calls += 1;
            assert_eq!((step, t, balance), (saved.step, saved.time, saved.balance));
            Ok(true)
        },
    )
    .unwrap_err();
    assert_eq!(calls, 1);
    assert!(
        err.contains("step 2 at t=0.125") && err.contains("East"),
        "{err}"
    );
}

#[test]
fn a_knot_one_ulp_before_an_output_cannot_skip_the_output() {
    let mut study = channel();
    let Boundary::Level { stage_m, .. } = &mut study.boundaries.as_mut().unwrap().east else {
        unreachable!()
    };
    let knot = (1.0 as Real).next_down();
    *stage_m = Signal::Series {
        interpolation: Interpolation::Hold,
        samples: vec![
            Sample {
                time_s: 0.0,
                value: 1.0,
            },
            Sample {
                time_s: knot,
                value: 1.0,
            },
        ],
    };
    let all = trajectory(&study, None, Some(1), MAX_STEPS);
    let i = all.iter().position(|s| s.time == knot).unwrap();
    assert_eq!(all[i + 1].time, 1.0);
    let resumed = trajectory(&study, Some(&all[i]), Some(1), all[i + 1].step);
    assert_eq!(resumed.len(), 2);
    assert_eq!(bits(&resumed[1]), bits(&all[i + 1]));
}

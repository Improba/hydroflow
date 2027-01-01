use hydroflow_model::hydraulic::{
    Boundaries, Boundary, HydraulicStudy, Interpolation, Manning, Roughness, Sample, Signal,
    Signal::Constant, Stop,
};

use super::{Real, basin, solve};
use crate::solver2d::{BoundaryBalance, solve_with_balance};

fn discharge(q: Real) -> Boundary {
    Boundary::Discharge {
        inflow_m2_s: Constant(q),
        tangent_m_s: Constant(0.0),
    }
}

fn level(stage: Real) -> Boundary {
    Boundary::Level {
        stage_m: Constant(stage),
        tangent_m_s: Constant(0.0),
    }
}

fn full(h: Real, q: Real) -> Boundary {
    Boundary::SupercriticalInflow {
        depth_m: Constant(h),
        inflow_m2_s: Constant(q),
        tangent_m_s: Constant(0.0),
    }
}

fn periodic(offset: Real) -> Boundary {
    Boundary::Periodic {
        bed_offset_m: offset,
    }
}

fn series(interpolation: Interpolation, t: Real, a: Real, b: Real) -> Signal {
    Signal::Series {
        interpolation,
        samples: vec![
            Sample {
                time_s: 0.0,
                value: a,
            },
            Sample {
                time_s: t,
                value: b,
            },
        ],
    }
}

#[test]
fn prescribed_discharge_and_stage_preserve_uniform_manning_flow_to_the_ends() {
    // At unit depth and discharge the two slopes are both 1/16.
    let mut study = basin(3, 1);
    study.bed = vec![0.125, 0.0625, 0.0];
    study.qx.fill(1.0);
    study.stop = Stop::Time(0.125);
    study.manning = Some(Manning {
        default: Roughness {
            n: 0.25,
            source: "Uniform slope balance".into(),
        },
        zones: vec![],
        zone_ids: vec![],
    });
    study.boundaries = Some(Boundaries {
        west: discharge(1.0),
        east: level(1.0),
        ..Default::default()
    });
    let b = solve_with_balance(&study, |_, _, h, qx, qy| {
        assert_eq!(h, [1.0; 3]);
        assert_eq!(qx, [1.0; 3]);
        assert_eq!(qy, [0.0; 3]);
        Ok(())
    })
    .unwrap();
    assert_eq!(
        b,
        BoundaryBalance {
            inflow_m3: 0.125,
            outflow_m3: 0.125,
            ..Default::default()
        }
    );
}

#[test]
fn incoming_level_controls_both_cfl_directions_and_tangential_transport() {
    // J = 5, h_b = 9/4, c_b = 3, un_b = -1. The exterior tangent
    // determines ay, the incoming normal speed and celerity determine ax.
    let mut study = basin(1, 1);
    study.qx[0] = 1.0;
    study.bed[0] = 2.0;
    study.boundaries = Some(Boundaries {
        east: Boundary::Level {
            stage_m: Constant(4.25),
            tangent_m_s: Constant(4.0),
        },
        ..Default::default()
    });
    let dt = study.cfl / (4.0 + 7.0);
    let b = solve_with_balance(&study, |step, t, h, _, qy| {
        if step == 1 {
            assert_eq!(t, dt);
            assert_eq!(h, [1.0 + 2.25 * dt]);
            assert_eq!(qy, [9.0 * dt]);
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(b.inflow_m3, 2.25 * dt);
    assert_eq!(b.backflow_m3, 0.0);
}

#[test]
fn outward_stage_ignores_the_exterior_tangent() {
    let mut study = basin(1, 1);
    study.qy[0] = -1.0;
    study.boundaries = Some(Boundaries {
        south: Boundary::Level {
            stage_m: Constant(1.0),
            tangent_m_s: Constant(100.0),
        },
        ..Default::default()
    });
    solve(&study, |step, t, _, qx, _| {
        if step == 1 {
            assert_eq!(t, study.cfl / 5.0);
            assert_eq!(qx, [0.0]);
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn free_outlets_count_returns_and_losses_separately_at_corners() {
    let mut study = basin(1, 1);
    study.qx[0] = 1.0;
    study.qy[0] = -2.0;
    study.dx = 2.0;
    study.dy = 4.0;
    study.stop = Stop::Time(0.125);
    study.boundaries = Some(Boundaries {
        west: Boundary::Outflow,
        east: Boundary::Outflow,
        north: Boundary::Outflow,
        south: Boundary::Outflow,
    });
    let b = solve_with_balance(&study, |_, _, h, qx, qy| {
        assert_eq!((h[0], qx[0], qy[0]), (1.0, 1.0, -2.0));
        Ok(())
    })
    .unwrap();
    assert_eq!(
        b,
        BoundaryBalance {
            inflow_m3: 1.0,
            outflow_m3: 1.0,
            backflow_m3: 1.0,
            first_approximate_outflow_s: Some(0.0),
            first_loose_level_s: None,
            first_backflow_s: Some(0.0),
            ..Default::default()
        }
    );
}

#[test]
fn full_inlet_assigns_discharge_directly_and_uses_the_y_normal() {
    // 58/7 does not round-trip by multiplication.
    let mut study = basin(1, 1);
    study.qy[0] = 3.0;
    study.stop = Stop::Time(1.0 / 64.0);
    study.boundaries = Some(Boundaries {
        south: full(7.0, 58.0),
        north: Boundary::Outflow,
        ..Default::default()
    });
    let b = solve_with_balance(&study, |step, _, h, _, _| {
        if step == 1 {
            assert_eq!(h, [1.0 + 55.0 / 64.0]);
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(
        b,
        BoundaryBalance {
            inflow_m3: 58.0 / 64.0,
            outflow_m3: 3.0 / 64.0,
            ..Default::default()
        }
    );
}

#[test]
fn incompatible_interior_and_boundary_states_never_publish_an_update() {
    for (q, h, west, expected) in [
        (2.0, 1.0, level(1.0), "interior requires subcritical"),
        (0.0, 1.0, level(4.0), "requires subcritical"),
        (0.0, 1.0, level(0.0), "active depth"),
        (0.0, 0.0, discharge(1.0), "active depth"),
        (0.0, 1.0, discharge(16.0), "subcritical inflow bracket"),
        (1.0, 1.0, full(1.0, 3.0), "interior requires supercritical"),
        (-3.0, 1.0, full(1.0, 3.0), "interior requires supercritical"),
        (3.0, 1.0, full(1.0, 2.0), "requires supercritical"),
    ] {
        let mut study = basin(1, 1);
        study.h[0] = h;
        study.qx[0] = q;
        study.boundaries = Some(Boundaries {
            west,
            ..Default::default()
        });
        let err = solve(&study, |i, _, _, _, _| {
            assert_eq!(i, 0);
            Ok(())
        })
        .unwrap_err();
        for detail in ["step 1", "t=0", "West", "cell 0", expected] {
            assert!(err.contains(detail), "{err}");
        }
    }
}

#[test]
fn all_signal_knots_limit_steps_and_hold_changes_at_the_knot() {
    let mut study = basin(1, 1);
    study.stop = Stop::Time(1.0 / 16.0);
    study.qx[0] = 0.5;
    study.boundaries = Some(Boundaries {
        west: Boundary::Discharge {
            inflow_m2_s: series(Interpolation::Hold, 1.0 / 32.0, 0.5, 1.0),
            tangent_m_s: series(Interpolation::Linear, 1.0 / 64.0, 0.0, 1.0),
        },
        ..Default::default()
    });
    let mut times = Vec::new();
    let b = solve_with_balance(&study, |_, t, h, _, _| {
        times.push(t);
        assert_eq!(
            h,
            [1.0 + t.min(1.0 / 32.0) * 0.5 + (t - 1.0 / 32.0).max(0.0)]
        );
        Ok(())
    })
    .unwrap();
    assert_eq!(times, [0.0, 1.0 / 64.0, 1.0 / 32.0, 1.0 / 16.0]);
    assert_eq!(b.inflow_m3, 3.0 / 64.0);
}

#[test]
fn a_newly_incompatible_stage_stops_at_the_knot() {
    let mut study = basin(1, 1);
    study.stop = Stop::Steps(2);
    study.boundaries = Some(Boundaries {
        north: Boundary::Level {
            stage_m: series(Interpolation::Hold, 0.0625, 1.0, 0.0),
            tangent_m_s: Constant(0.0),
        },
        ..Default::default()
    });
    let mut times = Vec::new();
    let err = solve(&study, |_, t, _, _, _| {
        times.push(t);
        Ok(())
    })
    .unwrap_err();
    assert_eq!(times, [0.0, 0.0625]);
    assert!(
        err.contains("step 2 at t=0.0625") && err.contains("North"),
        "{err}"
    );
}

#[test]
fn shifted_seams_recover_the_same_slope_as_the_interior_on_both_axes() {
    for (nx, ny) in [(3, 2), (1, 3), (3, 1)] {
        let mut study = basin(nx, ny);
        study.stop = Stop::Time(0.125);
        for (i, z) in study.bed.iter_mut().enumerate() {
            *z = (i / nx) as Real * 0.125 - (i % nx) as Real * 0.25;
        }
        let x = nx as Real * 0.25;
        let y = ny as Real * 0.125;
        study.boundaries = Some(Boundaries {
            west: periodic(x),
            east: periodic(-x),
            south: periodic(-y),
            north: periodic(y),
        });
        let b = solve_with_balance(&study, |_, t, h, qx, qy| {
            assert!(h.iter().all(|&v| v == 1.0));
            assert!(qx.iter().all(|&v| v == t));
            assert!(qy.iter().all(|&v| v == -0.5 * t));
            Ok(())
        })
        .unwrap();
        assert_eq!(b, BoundaryBalance::default());
    }
}

#[test]
fn periodic_seam_matches_an_explicitly_repeated_uneven_bed() {
    fn run(study: &HydraulicStudy, offset: usize) -> Vec<Real> {
        let mut result = Vec::new();
        solve(study, |_, _, h, qx, qy| {
            for field in [h, qx, qy] {
                result.extend_from_slice(&field[offset..offset + 4]);
            }
            Ok(())
        })
        .unwrap();
        result
    }
    let mut tile = basin(4, 1);
    tile.bed = vec![0.0, 0.125, 0.5, -0.25];
    tile.h = vec![1.0, 0.0, 0.25, 0.5];
    tile.qx = vec![0.125, 0.0, -0.125, 0.5];
    tile.qy = vec![0.25, 0.0, 0.0, -0.25];
    tile.boundaries = Some(Boundaries {
        west: periodic(0.0),
        east: periodic(0.0),
        ..Default::default()
    });
    let mut long = basin(12, 1);
    long.h = tile.h.repeat(3);
    long.qx = tile.qx.repeat(3);
    long.qy = tile.qy.repeat(3);
    long.bed = tile.bed.repeat(3);
    assert_eq!(run(&tile, 0), run(&long, 4));
}

#[test]
fn invalid_solver_partitions_are_rejected_before_observation() {
    let mut study = basin(3, 2);
    for outflow in [
        vec![],
        vec![true],
        vec![false, false],
        vec![true, true],
        vec![true, false, false],
    ] {
        study.boundaries = Some(Boundaries {
            east: Boundary::Partition { outflow },
            ..Default::default()
        });
        let error = solve(&study, |_, _, _, _, _| panic!("invalid study accepted")).unwrap_err();
        assert!(error.contains("boundaries.east partition"), "{error}");
    }
}

#[test]
fn partition_faces_match_their_whole_side_fluxes_even_on_repeated_lines() {
    // One update has no cross-cell propagation of boundary effects. Compare
    // all three components, including wall pressure and tangential transport.
    use crate::solver2d::solve_threaded;

    for vertical in [true, false] {
        for high in [true, false] {
            let mut input = basin(17, 19);
            let len = if vertical { input.ny } else { input.nx };
            let (normal, tangent) = if vertical {
                (&mut input.qx, &mut input.qy)
            } else {
                (&mut input.qy, &mut input.qx)
            };
            normal.fill(0.5);
            if high {
                tangent.fill(0.25);
                // Exercise the one-sided slope correction at the high outlet.
                for (i, z) in input.bed.iter_mut().enumerate() {
                    let pos = if vertical { i % input.nx } else { i / input.nx };
                    *z = pos as Real / 32.0;
                }
            }
            let run = |side: Boundary, threads| {
                let mut study = input.clone();
                let mut sides = Boundaries::default();
                match (vertical, high) {
                    (true, false) => sides.west = side,
                    (true, true) => sides.east = side,
                    (false, false) => sides.south = side,
                    (false, true) => sides.north = side,
                }
                study.boundaries = Some(sides);
                let mut state = Vec::new();
                solve_threaded(&study, threads, |step, _, h, qx, qy| {
                    if step == 1 {
                        for i in 0..h.len() {
                            state.push([h[i], qx[i], qy[i]].map(Real::to_bits));
                        }
                    }
                    Ok(())
                })
                .unwrap();
                state
            };
            let mut outflow = vec![false; len];
            outflow[len - 1] = true;
            let split = Boundary::Partition { outflow };
            let mixed = run(split.clone(), 1);
            assert_eq!(mixed, run(split, 3));
            let closed = run(Boundary::Wall, 1);
            let free = run(Boundary::Outflow, 1);
            assert_ne!(closed, free);
            for (i, state) in mixed.iter().enumerate() {
                let along = if vertical { i / input.nx } else { i % input.nx };
                let expected = if along == len - 1 { &free } else { &closed };
                assert_eq!(
                    *state, expected[i],
                    "cell {i}, vertical={vertical}, high={high}"
                );
            }
        }
    }
}

#[test]
fn partitioned_corner_preserves_still_water_and_dry_states() {
    let mut study = basin(2, 2);
    study.stop = Stop::Steps(4);
    let outlet = Boundary::Partition {
        outflow: vec![true, false],
    };
    study.boundaries = Some(Boundaries {
        west: outlet.clone(),
        south: outlet,
        ..Default::default()
    });
    for depth in [1.0, 0.0] {
        study.h.fill(depth);
        let balance = solve_with_balance(&study, |_, _, h, qx, qy| {
            assert_eq!(h, study.h);
            assert_eq!(qx, study.qx);
            assert_eq!(qy, study.qy);
            Ok(())
        })
        .unwrap();
        assert_eq!(balance.inflow_m3, 0.0);
        assert_eq!(balance.outflow_m3, 0.0);
        assert_eq!(balance.first_backflow_s, None);
        assert_eq!(
            balance.first_approximate_outflow_s,
            (depth > 0.0).then_some(0.0)
        );
    }
}

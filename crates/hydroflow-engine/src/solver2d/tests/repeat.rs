use hydroflow_model::hydraulic::{
    Boundaries, Boundary, HydraulicStudy, Manning, Roughness, Signal, Stop,
};

use super::{Axis, Grid, Real, State, basin};
use crate::solver2d::run;

/// Compare every observation and warning, including signed zeros and time bits.
fn history<const REUSE: bool>(study: &HydraulicStudy) -> Vec<u64> {
    let mut bits = Vec::new();
    let balance = run::<REUSE>(study, |step, t, h, x, y| {
        bits.extend([step, t.to_bits()]);
        bits.extend(h.iter().chain(x).chain(y).map(|v| v.to_bits()));
        Ok(())
    })
    .unwrap();
    bits.extend([balance.inflow_m3, balance.outflow_m3, balance.backflow_m3].map(Real::to_bits));
    for warning in [
        balance.first_backflow_s,
        balance.first_approximate_outflow_s,
    ] {
        bits.push(warning.map_or(u64::MAX, Real::to_bits));
    }
    bits
}

fn verify(study: &HydraulicStudy, expected: Option<Axis>) {
    let n = study.resolved_manning().unwrap();
    let mut grid = Grid::new(study);
    grid.repeated = grid.find_repetition(&State::initial(study), n.as_deref());
    assert_eq!(grid.repeated, expected);
    if let Some(axis) = expected {
        let lines = if axis == Axis::X { grid.ny } else { grid.nx };
        assert_eq!(grid.representative_blocks().flatten().count(), lines);
        assert_eq!(grid.face_cells(axis).count(), 2 * lines);
    }
    assert_eq!(history::<true>(study), history::<false>(study));
}

fn strip(axis: Axis, count: usize, len: usize) -> HydraulicStudy {
    let mut study = match axis {
        Axis::X => basin(count, len),
        Axis::Y => basin(len, count),
    };
    study.dx = 0.75;
    study.dy = 1.125;
    study.stop = Stop::Steps(9);
    let roughness = |n| Roughness {
        n,
        source: "Repeated strip unit test".into(),
    };
    let mut zone_ids = Vec::new();
    for i in 0..count * len {
        let j = if axis == Axis::X { i / count } else { i % len };
        study.h[i] = ((j * 31 + 5) % 17) as Real / 16.0;
        study.bed[i] = ((j * 13 + 3) % 19) as Real / 64.0;
        let q = study.h[i] * ((j % 11) as Real - 5.0) / 8.0;
        let zero = if j % 2 == 0 { -0.0 } else { 0.0 };
        (study.qx[i], study.qy[i]) = if axis == Axis::X {
            (zero, q)
        } else {
            (q, zero)
        };
        zone_ids.push(j % 2);
    }
    study.manning = Some(Manning {
        default: roughness(0.0),
        zones: vec![roughness(0.035)],
        zone_ids,
    });
    study
}

#[test]
fn repeated_uneven_strips_match_every_state_in_both_orientations() {
    for axis in [Axis::X, Axis::Y] {
        for (copies, len) in [(2, 11), (7, 47), (263, 3), (3, 263)] {
            let mut s = strip(axis, copies, len);
            verify(&s, Some(axis));
            s.boundaries = Some(match axis {
                Axis::X => Boundaries {
                    south: Boundary::Outflow,
                    north: Boundary::Outflow,
                    ..Default::default()
                },
                Axis::Y => Boundaries {
                    west: Boundary::Outflow,
                    east: Boundary::Outflow,
                    ..Default::default()
                },
            });
            verify(&s, Some(axis));
            let periodic = |bed_offset_m| Boundary::Periodic { bed_offset_m };
            s.boundaries = Some(match axis {
                Axis::X => Boundaries {
                    south: periodic(0.125),
                    north: periodic(-0.125),
                    ..Default::default()
                },
                Axis::Y => Boundaries {
                    west: periodic(0.125),
                    east: periodic(-0.125),
                    ..Default::default()
                },
            });
            verify(&s, Some(axis));
        }
    }
}

#[test]
fn one_changed_bit_or_zone_disables_reuse() {
    let s = strip(Axis::Y, 5, 11);
    for field in 0..5 {
        let mut changed = s.clone();
        let i = changed.nx;
        match field {
            0 => changed.bed[i] = changed.bed[i].next_up(),
            1 => changed.h[i] = changed.h[i].next_up(),
            2 => changed.qx[i] = changed.qx[i].next_up(),
            3 => changed.qy[i] = 0.0, // differs only by sign
            _ => changed.manning.as_mut().unwrap().zone_ids[i] = 1,
        }
        verify(&changed, None);
    }
}

#[test]
fn transverse_flow_breaks_symmetry_before_friction_and_next_cfl() {
    for axis in [Axis::X, Axis::Y] {
        let mut s = strip(axis, 4, 9);
        match axis {
            Axis::X => s.qx.fill(-0.2),
            Axis::Y => s.qy.fill(0.2),
        }
        verify(&s, Some(axis));
        run::<true>(&s, |step, _, h, _, _| {
            if step == 1 {
                let other = if axis == Axis::X {
                    s.nx - 1
                } else {
                    s.nx * (s.ny - 1)
                };
                assert_ne!(h[0], h[other]);
            }
            Ok(())
        })
        .unwrap();
    }
}

#[test]
fn prescribed_tangent_can_end_reuse_after_the_first_step() {
    let mut s = basin(6, 5);
    s.qx.fill(0.5);
    s.stop = Stop::Steps(5);
    s.boundaries = Some(Boundaries {
        west: Boundary::Discharge {
            inflow_m2_s: Signal::Constant(0.5),
            tangent_m_s: Signal::Constant(0.5),
        },
        east: Boundary::Outflow,
        ..Default::default()
    });
    verify(&s, Some(Axis::Y));
}

#[test]
fn matching_walls_share_updates_and_a_signed_zero_restores_all_budgets() {
    use crate::solver2d::sweep::{Sweep, prepare_update};

    for axis in [Axis::X, Axis::Y] {
        let mut study = strip(axis, 9, 37);
        study.bed.fill(0.0);
        for sign in [0.0, -0.0 as Real] {
            let transverse = match axis {
                Axis::X => &mut study.qx,
                Axis::Y => &mut study.qy,
            };
            transverse.fill(sign);
            let mut grid = Grid::new(&study);
            let state = State::initial(&study);
            let coefficients = study.resolved_manning().unwrap();
            grid.repeated = grid.find_repetition(&state, coefficients.as_deref());
            assert_eq!(grid.repeated, Some(axis));
            assert_eq!(
                axis.positive_zero_normals(&grid, &state),
                sign.to_bits() == 0
            );
            let mut x = Sweep::new(&grid, Axis::X).unwrap();
            let mut y = Sweep::new(&grid, Axis::Y).unwrap();
            for sweep in [&mut x, &mut y] {
                sweep
                    .evaluate(&grid, &state, study.gravity, study.dry_depth)
                    .unwrap();
            }
            let fallback = prepare_update(&mut grid, &mut x, &mut y);
            // The interior HLLC mass flux carries -0 for two negative
            // zeros, but each wall sees opposite signs and yields +0.
            if sign.is_sign_negative() {
                assert_eq!(fallback, Some(axis));
                assert_eq!(
                    grid.representative_blocks().flatten().count(),
                    study.h.len()
                );
            } else {
                assert_eq!(fallback, None);
                assert_eq!(grid.representative_blocks().flatten().count(), 37);
            }
            verify(&study, Some(axis));
        }
    }
}

#[test]
fn a_different_wall_flux_forces_the_budget_check_at_that_cell() {
    use crate::solver2d::{
        flux::Flux,
        step::advance,
        sweep::{Sweep, prepare_update},
    };

    for axis in [Axis::X, Axis::Y] {
        let study = basin(7, 5);
        let state = State::initial(&study);
        for high in [false, true] {
            let mut grid = Grid::new(&study);
            grid.repeated = Some(axis);
            let mut x = Sweep::new(&grid, Axis::X).unwrap();
            let mut y = Sweep::new(&grid, Axis::Y).unwrap();
            for sweep in [&mut x, &mut y] {
                sweep
                    .evaluate(&grid, &state, study.gravity, study.dry_depth)
                    .unwrap();
            }
            // Inject an unphysical outward flux at just one end of the last line.
            // If either wall is ignored, the high-side error can escape detection.
            let (_, len, stride) = grid.line(0, axis);
            let last = study.h.len() - 1;
            let cell = if high {
                last
            } else {
                last - (len - 1) * stride
            };
            let face = grid.faces(cell, axis)[high as usize];
            let wall = match axis {
                Axis::X => &mut x,
                Axis::Y => &mut y,
            };
            wall.store(
                face,
                Flux {
                    mass: if high { 16.0 } else { -16.0 },
                    normal_left: 2.0,
                    normal_right: 2.0,
                    tangent: 0.0,
                },
            );
            assert_eq!(prepare_update(&mut grid, &mut x, &mut y), Some(axis));
            let err = advance(
                &grid,
                &state,
                &mut state.clone(),
                &x,
                &y,
                0.125,
                study.dry_depth,
            )
            .unwrap_err();
            assert!(
                err.contains(&format!("cell {cell}:")) && err.contains("outflow depth=2"),
                "{err}"
            );
        }
    }
}

#[test]
fn positive_zero_faces_agree_in_every_component_across_the_binary64_range() {
    use super::{BedStep, Cell, Face, flux};

    // Evaluate the three original Riemann problems independently. Include
    // both normal corrections and compare errors as well as result bits.
    let check = |gravity: Real, dry_depth: Real, h: Real, tangent: Real| {
        let face = Face {
            gravity,
            dry_depth,
            bed: BedStep::default(),
        };
        for axis in [Axis::X, Axis::Y] {
            let (qx, qy) = match axis {
                Axis::X => (0.0, tangent),
                Axis::Y => (tangent, 0.0),
            };
            let here = Cell { h, qx, qy };
            let wall = here.mirror(axis);
            let bits = |l, r| {
                flux::<true>(face, l, r, axis)
                    .map(|f| [f.mass, f.normal_left, f.normal_right, f.tangent].map(Real::to_bits))
            };
            assert_eq!(bits(wall, here), bits(here, here), "{here:?}, {face:?}");
            assert_eq!(bits(here, wall), bits(here, here), "{here:?}, {face:?}");
        }
    };
    let dry: Real = 1e-6;
    let tiny = Real::from_bits(1);
    for gravity in [tiny, 0.25, 9.81, Real::MAX] {
        for h in [
            -0.0,
            0.0,
            tiny,
            dry.next_down(),
            dry,
            dry.next_up(),
            1.0,
            1e130,
            Real::MAX,
        ] {
            for tangent in [Real::MIN, -tiny, -0.0, 0.0, tiny, Real::MAX] {
                check(gravity, dry, h, tangent);
            }
        }
    }
    let mut seed = 0x9dac_4197_8198_204a_u64;
    let mut sample = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        Real::from_bits(seed)
    };
    for _ in 0..8192 {
        let g = sample().abs();
        let h = sample().abs();
        let tangent = sample();
        if g > 0.0 && g.is_finite() && h.is_finite() && tangent.is_finite() {
            check(g, tiny, h, tangent);
        }
    }
}

#[test]
fn repeated_zero_normals_match_the_full_sweep_for_dry_fronts_and_flux_failures() {
    for axis in [Axis::X, Axis::Y] {
        let mut study = strip(axis, 7, 43);
        match axis {
            Axis::X => study.qx.fill(0.0),
            Axis::Y => study.qy.fill(0.0),
        }
        verify(&study, Some(axis));
        // Large but finite depths pass the CFL scan, then overflow
        // the momentum flux. Preserve the failing cell and wall context.
        let mut study = match axis {
            Axis::X => basin(7, 1),
            Axis::Y => basin(1, 7),
        };
        study.h.fill(1e130);
        if axis == Axis::Y {
            // Physical fluxes stay finite and allow the Y sweep to run.
            study.boundaries = Some(Boundaries {
                west: Boundary::Outflow,
                east: Boundary::Outflow,
                ..Default::default()
            });
        }
        let no_update = |i, _, _: &[Real], _: &[Real], _: &[Real]| {
            assert_eq!(i, 0);
            Ok(())
        };
        let expected = run::<false>(&study, no_update).unwrap_err();
        assert!(
            expected.contains(&format!(
                "nonfinite numerical flux at {axis:?} wall, cell 0"
            )),
            "{expected}"
        );
        assert_eq!(run::<true>(&study, no_update).unwrap_err(), expected);
    }
}

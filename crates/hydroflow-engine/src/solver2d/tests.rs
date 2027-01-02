use hydroflow_model::hydraulic::{HydraulicStudy, Stop};

use super::{
    flux::{Face, flux},
    reconstruction::{BedStep, BedSteps},
    solve,
    state::{Axis, Cell, Grid, State},
    step::{cfl_limit, top_speeds},
};
use crate::Real;

mod active;
mod boundary;
mod films;
mod friction;
mod perimeter;
mod repeat;

use films::plain;

const FLAT: Face = Face {
    gravity: 4.0,
    dry_depth: 1e-6,
    bed: plain(0.0, 0.0),
};

fn unit_depth(qx: Real, qy: Real) -> Cell {
    Cell { h: 1.0, qx, qy }
}

#[test]
fn hllc_preserves_a_stationary_shear_that_hll_diffuses() {
    let l = unit_depth(0.0, 1.0);
    let r = unit_depth(0.0, -1.0);
    let contact = flux::<true>(FLAT, l, r, Axis::X).unwrap();
    let control = flux::<false>(FLAT, l, r, Axis::X).unwrap();
    assert_eq!(contact.mass, 0.0);
    assert_eq!([contact.normal_left, contact.normal_right], [2.0; 2]); // hydrostatic
    assert_eq!(contact.tangent, 0.0);
    assert_eq!(control.tangent, 2.0); // -c/2 times the jump in qy
    assert_eq!(contact.mass, control.mass);
    assert_eq!(contact.normal_left, control.normal_left);
}

#[test]
fn moving_contact_carries_upwind_velocity_in_both_directions() {
    for speed in [-1.0, 1.0] {
        let l = unit_depth(4.0, speed);
        let r = unit_depth(8.0, speed);
        let f = flux::<true>(FLAT, l, r, Axis::Y).unwrap();
        assert_eq!(f.mass, speed);
        assert_eq!(f.normal_left, 3.0);
        assert_eq!(f.tangent, speed * if speed > 0.0 { l.qx } else { r.qx });
    }
}

#[test]
fn supersonic_flow_uses_only_the_upstream_flux() {
    let f = flux::<true>(FLAT, unit_depth(3.0, -1.0), unit_depth(5.0, 2.0), Axis::X).unwrap();
    assert_eq!((f.mass, f.normal_left, f.tangent), (3.0, 11.0, -3.0));
}

#[test]
fn mirror_wall_stops_mass_and_tangential_transport() {
    let l = unit_depth(1.0, 2.0);
    for axis in [Axis::X, Axis::Y] {
        let f = flux::<true>(FLAT, l, l.mirror(axis), axis).unwrap();
        assert_eq!(f.mass, 0.0);
        assert_eq!(f.tangent, 0.0);
    }
}

#[test]
fn a_plane_exerts_the_full_slope_force_in_both_directions() {
    let state = unit_depth(1.0, 0.0);
    for dz in [-2.0, 2.0] {
        let face = Face {
            bed: plain(dz, 0.0),
            ..FLAT
        };
        let f = flux::<true>(face, state, state, Axis::X).unwrap();
        assert_eq!(f.mass, state.qx);
        assert_eq!(f.normal_left - f.normal_right, face.gravity * state.h * dz);
    }
}

#[test]
fn lake_face_recovers_hydrostatic_pressure_on_each_side() {
    let left = unit_depth(0.0, 0.0);
    let right = Cell { h: 0.25, ..left };
    let face = Face {
        bed: plain(0.75, 0.75),
        ..FLAT
    };
    let f = flux::<true>(face, left, right, Axis::X).unwrap();
    assert_eq!(f.mass, 0.0);
    assert_eq!(f.normal_left, 2.0);
    assert_eq!(f.normal_right, 0.125);
}

pub(super) fn basin(nx: usize, ny: usize) -> HydraulicStudy {
    HydraulicStudy {
        schema_version: 1,
        nx,
        ny,
        dx: 1.0,
        dy: 1.0,
        gravity: 4.0,
        cfl: 0.75,
        dry_depth: 1e-6,
        manning: None,
        scheme: None,
        boundaries: None,
        bed: vec![0.0; nx * ny],
        h: vec![1.0; nx * ny],
        qx: vec![0.0; nx * ny],
        qy: vec![0.0; nx * ny],
        structures: vec![],
        division: None,
        stop: Stop::Steps(1),
    }
}

#[test]
fn bed_limiter_uses_only_differences_in_the_same_row() {
    let mut study = basin(4, 2);
    study.bed = vec![0.0, 1.0, 4.0, 2.0, 0.0, 1.0, 4.0, 2.0];
    for z in &mut study.bed[4..] {
        *z += 4_503_599_627_370_496.0; // 2^52, unit differences are representable
    }
    let grid = Grid::new(&study);
    let steps = BedSteps::new(&grid, Axis::X).unwrap();
    for row in [0, 4] {
        assert_eq!(steps.get(row).db, 0.0);
        assert_eq!(steps.get(row + 1).db, 2.5);
        assert_eq!(steps.get(row + 2).db, -1.0);
        assert_eq!(steps.get(row + 3).dz, 0.0);
    }
}

#[test]
fn cfl_takes_separate_directional_maxima_including_the_last_partial_block() {
    let mut study = basin(257, 1);
    study.dx = 2.0;
    study.dy = 4.0;
    study.qx[0] = 2.0;
    study.qy[256] = 6.0;
    let mut grid = Grid::new(&study);
    let state = State::initial(&study);
    assert_eq!(grid.blocks().collect::<Vec<_>>(), [0..256, 256..257]);
    let speeds = top_speeds(&mut grid, &state, [0.0; 2]).unwrap();
    let dt = cfl_limit(&grid, study.cfl, speeds).unwrap().unwrap();
    assert_eq!(dt, study.cfl / (4.0 / study.dx + 8.0 / study.dy));
}

#[test]
fn one_cell_has_four_walls_and_one_unsplit_update() {
    let mut study = basin(1, 1);
    study.qx[0] = 1.0;
    study.qy[0] = 1.0;
    let mut count = 0;
    solve(&study, |i, t, h, qx, qy| {
        assert_eq!(i, count);
        assert_eq!(h, [1.0]);
        // Mirror momentum flux is 3 +/- 3 on either axis for u=v=1, c=2.
        assert_eq!(t, if i == 0 { 0.0 } else { 0.125 });
        assert_eq!(qx, [1.0 - t * 6.0]);
        assert_eq!(qy, qx);
        count += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!(count, 2);
}

#[test]
fn exact_stop_time_shortens_the_last_step_and_reuses_state_buffers() {
    let mut study = basin(2, 2);
    study.stop = Stop::Time(0.4);
    let mut times = Vec::new();
    let mut pointers = Vec::new();
    solve(&study, |_, t, h, qx, qy| {
        times.push(t);
        pointers.push((h.as_ptr(), qx.as_ptr(), qy.as_ptr()));
        Ok(())
    })
    .unwrap();
    assert_eq!(times, [0.0, 0.1875, 0.375, 0.4]);
    assert_eq!(pointers[0], pointers[2]);
    assert_eq!(pointers[1], pointers[3]);
}

#[test]
fn invalid_study_and_unrepresentable_bed_fail_before_observation() {
    let mut study = basin(2, 1);
    study.qx[0] = Real::NAN;
    assert!(solve(&study, |_, _, _, _, _| panic!()).is_err());
    study.qx[0] = 0.0;
    study.bed = vec![Real::MIN, Real::MAX];
    assert!(solve(&study, |_, _, _, _, _| panic!()).is_err());
}

#[test]
fn crossing_below_cutoff_preserves_mass_and_clears_both_discharges() {
    let mut study = basin(2, 1);
    study.dry_depth = 0.9375;
    study.qx.fill(1.0);
    study.qy.fill(-1.0);
    solve(&study, |i, t, h, qx, qy| {
        if i == 1 {
            assert_eq!(h, [1.0 - t, 1.0 + t]);
            assert!(h[0] < study.dry_depth);
            assert_eq!(qx[0].to_bits(), 0);
            assert_eq!(qy[0].to_bits(), 0);
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn observer_failure_ends_the_run_immediately() {
    let mut study = basin(1, 2);
    study.stop = Stop::Steps(5);
    let error = solve(&study, |i, _, _, _, _| match i {
        0 => Ok(()),
        1 => Err("trace failure".to_owned()),
        _ => panic!(),
    })
    .unwrap_err();
    assert_eq!(error, "trace failure");
}

#[test]
fn cutoff_uses_the_study_value_before_initial_observation_and_in_cfl() {
    for s in [0.25 as Real, 1e-8] {
        for h in [s.next_down(), s, s.next_up()] {
            let mut study = basin(1, 1);
            study.dry_depth = s;
            study.h[0] = h;
            study.qx[0] = -2.0 * h;
            study.qy[0] = 4.0 * h;
            solve(&study, |i, t, depth, qx, qy| {
                assert_eq!(depth, [h]);
                if h <= s {
                    assert_eq!(qx[0].to_bits(), 0);
                    assert_eq!(qy[0].to_bits(), 0);
                } else if i == 0 {
                    assert_eq!(qx, study.qx);
                    assert_eq!(qy, study.qy);
                }
                if i == 1 {
                    let c = (study.gravity * h).sqrt();
                    let speeds = if h > s { (2.0 + c) + (4.0 + c) } else { c + c };
                    assert_eq!(t, study.cfl / speeds);
                }
                Ok(())
            })
            .unwrap();
            assert_ne!(study.qx[0], 0.0);
        }
    }
}

#[test]
fn zero_speed_grid_is_stationary_for_both_stop_modes() {
    let mut study = basin(3, 1);
    study.h.fill(0.0);
    study.bed = vec![2.0, -1.0, 3.0];
    study.qx.fill(-1.0);
    study.qy.fill(Real::MAX);
    for stop in [Stop::Steps(3), Stop::Time(2.75)] {
        study.stop = stop;
        let mut times = Vec::new();
        solve(&study, |_, t, h, qx, qy| {
            times.push(t);
            assert!(h.iter().chain(qx).chain(qy).all(|x| x.to_bits() == 0));
            Ok(())
        })
        .unwrap();
        match stop {
            Stop::Steps(_) => assert_eq!(times, [0.0, 1.0, 2.0, 3.0]),
            Stop::Time(_) => assert_eq!(times, [0.0, 2.75]),
        }
    }
}

#[test]
fn emergent_steps_stop_water_as_walls_do_in_either_direction() {
    let water = unit_depth(3.0, -4.0);
    let dry = Cell { h: 0.0, ..water };
    // Only the lower step is within reach of the head.
    for (dz, hit_l, hit_r, left) in [(1.0, 2.0, 2.0, 2.0), (1e30, 26.0, 42.0, 0.007_812_5)] {
        let up = Face {
            bed: plain(dz, 0.0),
            ..FLAT
        };
        let down = Face {
            bed: plain(-dz, 0.0),
            ..FLAT
        };
        let l = flux::<true>(up, water, dry, Axis::X).unwrap();
        let r = flux::<true>(down, dry, water, Axis::Y).unwrap();
        assert_eq!(
            (l.mass, l.tangent, l.normal_left, l.normal_right),
            (0.0, 0.0, hit_l, 0.0)
        );
        assert_eq!(
            (r.mass, r.tangent, r.normal_left, r.normal_right),
            (0.0, 0.0, 0.0, hit_r)
        );
        // Water that leaves a wall at 3/2 of its celerity keeps 1/4^4 of its pressure.
        let away = flux::<true>(up, unit_depth(-3.0, 4.0), dry, Axis::X).unwrap();
        assert_eq!((away.mass, away.normal_left), (0.0, left));
    }
}

#[test]
fn bed_force_uses_the_opposite_center_and_retains_positive_inactive_layers() {
    let deep = unit_depth(0.0, 0.0);
    let thin = Cell { h: 0.25, ..deep };
    // Two equal traces at depth 1/4. The inactive neighbor caps the
    // effective step at the deep cell's depth instead of the full 2 m.
    for cutoff in [thin.h.next_down(), thin.h, thin.h.next_up()] {
        let up = Face {
            dry_depth: cutoff,
            bed: plain(2.0, 0.0),
            ..FLAT
        };
        let down = Face {
            bed: plain(-2.0, 0.0),
            ..up
        };
        let a = flux::<true>(up, deep, thin, Axis::X).unwrap();
        let b = flux::<true>(down, thin, deep, Axis::X).unwrap();
        // Half of the 1 m that hides the thin cell pushes, since it is a quarter as deep.
        let correction = if thin.h <= cutoff { 2.5 } else { 3.75 };
        assert_eq!(a.normal_right, 0.125);
        assert_eq!(b.normal_left, 0.125);
        assert_eq!(a.normal_left, 0.125 + correction);
        assert_eq!(b.normal_right, a.normal_left);
    }
}

#[test]
fn only_zero_reconstructed_depth_discards_an_active_center_velocity() {
    let deep = unit_depth(4.0, 3.0);
    let thin = Cell { h: 0.25, ..deep };
    let face = Face {
        dry_depth: 0.5,
        bed: plain(0.75, 0.75),
        ..FLAT
    };
    // Both traces have depth 1/4. Only the deep center supplies velocity.
    let f = flux::<true>(face, deep, thin, Axis::X).unwrap();
    assert_eq!(f.mass, 5.0 / 6.0);
    assert_eq!(f.tangent, 3.0 * f.mass);
    let step = Face {
        bed: plain(1.0, 1.0),
        ..face
    };
    let dry_trace = flux::<true>(step, deep, thin, Axis::X).unwrap();
    assert_eq!(dry_trace.mass, -0.125);
    assert_eq!(dry_trace.tangent, 0.0);
}

#[test]
fn outflow_budget_rejects_an_oversized_update_with_cell_and_flux_details() {
    use super::{step::advance, sweep::Sweep};
    let mut study = basin(3, 1);
    study.h = vec![0.0, 1.0, 0.0];
    let rejected = |study: &HydraulicStudy, dt| {
        let grid = Grid::new(study);
        let state = State::initial(study);
        let mut next = state.clone();
        let mut x = Sweep::new(&grid, Axis::X).unwrap();
        let mut y = Sweep::new(&grid, Axis::Y).unwrap();
        for sweep in [&mut x, &mut y] {
            sweep.evaluate(&grid, &state).unwrap();
        }
        advance(&grid, &state, &mut next, &x, &y, dt, None).unwrap_err()
    };
    let error = rejected(&study, 1.0);
    for term in ["cell 1", "fluxes", "outflow depth=2", "dt=1", "h=-1"] {
        assert!(error.contains(term), "{error}");
    }

    // A larger incoming flux leaves a *positive* depth in cell 1, but the
    // outflow alone exceeds its initial mass. The budget must still fail.
    study.h = vec![16.0, 1.0, 1.0];
    study.qx = vec![0.0, 8.0, 8.0];
    let error = rejected(&study, 0.1875);
    for term in ["cell 1", "outflow depth=1.5"] {
        assert!(error.contains(term), "{error}");
    }
}

#[test]
fn nonfinite_flux_stops_before_step_publication() {
    let mut study = basin(1, 1);
    study.qx[0] = 1e110;
    let error = solve(&study, |i, _, _, _, _| {
        assert_eq!(i, 0);
        Ok(())
    })
    .unwrap_err();
    for term in ["step 1", "t=0", "flux", "cell 0"] {
        assert!(error.contains(term), "{error}");
    }
}

#[test]
fn random_wet_dry_fields_remain_nonnegative_at_every_step() {
    // Reproducible xorshift samples. Exercise both strips and full 2D
    // grids, disconnected puddles, moving water and inactive layers.
    let mut seed = 0x72a1_930b_u32;
    let mut sample = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        Real::from(seed) / 4_294_967_296.0
    };
    for (nx, ny) in [(31, 1), (1, 29), (19, 17), (8, 11)] {
        for trial in 0..8 {
            let mut study = basin(nx, ny);
            study.dx = 0.5 + sample();
            study.dy = 0.5 + sample();
            study.cfl = 0.1 + 0.9 * sample();
            study.dry_depth = [1e-8, 1e-4, 0.125][trial % 3];
            study.stop = Stop::Steps(32);
            for i in 0..nx * ny {
                study.bed[i] = if trial % 2 == 0 {
                    0.0
                } else {
                    2.0 * sample() - 1.0
                };
                let h = match (8.0 * sample()) as u32 {
                    0..=2 => 0.0,
                    3 => study.dry_depth * sample(),
                    4 => study.dry_depth,
                    _ => sample() * 2.0,
                };
                study.h[i] = h;
                study.qx[i] = (sample() - 0.5) * 4.0 * h;
                study.qy[i] = (sample() - 0.5) * 4.0 * h;
            }
            let mut count = 0;
            solve(&study, |step, _, h, qx, qy| {
                assert_eq!(step, count);
                for i in 0..h.len() {
                    assert!(h[i].is_finite() && h[i] >= 0.0, "step {step} cell {i}");
                    assert!(qx[i].is_finite() && qy[i].is_finite());
                    if h[i] <= study.dry_depth {
                        assert_eq!(qx[i].to_bits(), 0);
                        assert_eq!(qy[i].to_bits(), 0);
                    }
                }
                count += 1;
                Ok(())
            })
            .unwrap_or_else(|e| panic!("{nx}x{ny} trial {trial}: {e}"));
            assert_eq!(count, 33);
        }
    }
}

#[test]
fn positive_depth_with_underflowed_celerity_is_not_an_empty_basin() {
    let mut study = basin(1, 1);
    study.h[0] = Real::from_bits(1);
    study.gravity = 0.25;
    study.stop = Stop::Time(2.0);
    let error = solve(&study, |i, _, h, _, _| {
        assert_eq!(i, 0);
        assert_eq!(h[0].to_bits(), 1);
        Ok(())
    })
    .unwrap_err();
    for term in ["step 1", "t=0", "CFL", "cell 0"] {
        assert!(error.contains(term), "{error}");
    }
}

#[test]
fn a_positive_inactive_layer_can_wet_an_empty_neighbor() {
    let mut study = basin(2, 1);
    study.dry_depth = 0.25;
    study.h = vec![study.dry_depth, 0.0];
    study.qx.fill(-1.0);
    study.qy.fill(1.0);
    solve(&study, |step, _, h, qx, qy| {
        if step == 1 {
            assert!(h[1] > 0.0);
            assert_eq!(h[0] + h[1], study.dry_depth);
        }
        assert!(qx.iter().chain(qy).all(|x| x.to_bits() == 0));
        Ok(())
    })
    .unwrap();
}

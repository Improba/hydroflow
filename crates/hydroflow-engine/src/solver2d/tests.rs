use hydroflow_model::hydraulic::{HydraulicStudy, Stop};

use super::{
    flux::{Face, flux},
    reconstruction::{BedStep, BedSteps},
    solve,
    state::{Axis, Cell, Grid, State},
    step::cfl_step,
};
use crate::Real;

const FLAT: Face = Face {
    gravity: 4.0,
    bed: BedStep { dz: 0.0, db: 0.0 },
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
    assert_eq!(contact.normal_left, 2.0); // hydrostatic pressure
    assert_eq!(contact.normal_right, 2.0);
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
            bed: BedStep { dz, db: 0.0 },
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
        bed: BedStep { dz: 0.75, db: 0.75 },
        ..FLAT
    };
    let f = flux::<true>(face, left, right, Axis::X).unwrap();
    assert_eq!(f.mass, 0.0);
    assert_eq!(f.normal_left, 2.0);
    assert_eq!(f.normal_right, 0.125);
}

fn basin(nx: usize, ny: usize) -> HydraulicStudy {
    let n = nx * ny;
    HydraulicStudy {
        schema_version: 1,
        nx,
        ny,
        dx: 1.0,
        dy: 1.0,
        gravity: 4.0,
        cfl: 0.75,
        dry_depth: 1e-6,
        bed: vec![0.0; n],
        h: vec![1.0; n],
        qx: vec![0.0; n],
        qy: vec![0.0; n],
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
    let grid = Grid::new(&study);
    let state = State::initial(&study);
    assert_eq!(grid.blocks().collect::<Vec<_>>(), [0..256, 256..257]);
    let dt = cfl_step(&grid, &state, study.gravity, study.cfl).unwrap();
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
fn leaving_wet_scope_rejects_the_step_without_publishing_it() {
    let mut study = basin(2, 1);
    study.dry_depth = 0.9375;
    study.qx.fill(1.0);
    let error = solve(&study, |i, _, _, _, _| {
        assert_eq!(i, 0);
        Ok(())
    })
    .unwrap_err();
    for term in ["step 1", "t=0", "cell 0", "fluxes", "dry_depth"] {
        assert!(error.contains(term), "{error}");
    }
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

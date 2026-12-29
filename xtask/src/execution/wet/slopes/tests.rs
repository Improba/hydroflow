use super::*;
use hydroflow_model::hydraulic::{Boundaries, Boundary, Signal, Stop};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

#[test]
fn thin_sheet_uses_all_grids_and_both_open_orientations() {
    let case = inputs::registered(L03).unwrap();
    let setup = inputs::setup(&case).unwrap();
    let plane = Plane::new(&setup, "inflow_depth_m").unwrap();
    let grids = inputs::thin_grids(&setup).unwrap();
    let profiles = references::bernoulli(root(), &case, &grids).unwrap();
    let sizes = [50, 100, 200, 400, 800];
    assert_eq!(grids.iter().map(|&(n, _)| n).collect::<Vec<_>>(), sizes);
    for ((along, dx), profile) in grids.into_iter().zip(profiles) {
        assert_eq!(profile.len(), along);
        assert_eq!(along as f64 * dx, 3.0);
        assert!(profile.windows(2).all(|pair| pair[0] > pair[1]));
        for axis in Axis::BOTH {
            let grid = plane.grid(along, dx, axis);
            let run = plane.thin_study(grid, 0.002);
            let study = run.study;
            study.validate().unwrap();
            let inlet = Boundary::SupercriticalInflow {
                depth_m: Signal::Constant(0.004),
                inflow_m2_s: Signal::Constant(0.002),
                tangent_m_s: Signal::Constant(0.0),
            };
            let (shape, first, last, longitudinal, transverse, boundaries) = match axis {
                Axis::X => (
                    (along, 4),
                    3 * along,
                    4 * along - 1,
                    &study.qx,
                    &study.qy,
                    Boundaries {
                        west: inlet,
                        east: Boundary::Outflow,
                        ..Boundaries::default()
                    },
                ),
                Axis::Y => (
                    (4, along),
                    3,
                    4 * along - 1,
                    &study.qy,
                    &study.qx,
                    Boundaries {
                        south: inlet,
                        north: Boundary::Outflow,
                        ..Boundaries::default()
                    },
                ),
            };
            assert_eq!((study.nx, study.ny), shape);
            assert_eq!(study.boundaries, Some(boundaries));
            assert_eq!(study.stop, Stop::Time(10.0));
            assert!(study.manning.is_none());
            assert_eq!(study.bed[first], -0.21 * dx / 2.0);
            assert_eq!(study.bed[last], -0.21 * ((along as f64 - 0.5) * dx));
            assert!(study.h.iter().all(|&h| h == 0.004));
            assert!(longitudinal.iter().all(|&q| q == 0.002));
            assert!(transverse.iter().all(|&q| q == 0.0));
        }
    }
}

#[test]
fn references_reject_wrong_order_digest_and_grid() {
    let mut case = inputs::registered(L03).unwrap();
    let mut grids = inputs::thin_grids(&inputs::setup(&case).unwrap()).unwrap();
    case.reference.files.swap(4, 5);
    assert!(
        references::bernoulli(root(), &case, &grids)
            .unwrap_err()
            .contains("expected locked reference path")
    );
    case.reference.files.swap(4, 5);
    let mut wrong_hash = case.clone();
    wrong_hash.reference.files[5].sha256 = Some("0".repeat(64));
    assert!(
        references::bernoulli(root(), &wrong_hash, &grids)
            .unwrap_err()
            .contains("digest mismatch")
    );
    grids[4].1 *= 2.0;
    assert!(
        references::bernoulli(root(), &case, &grids)
            .unwrap_err()
            .contains("incorrect Bernoulli grid center")
    );

    case.setup
        .as_mut()
        .unwrap()
        .insert("rows_across".into(), toml::Value::Integer(3));
    assert!(inputs::setup(&case).is_err());
}

#[test]
fn uniform_slope_wraps_the_bed_at_each_ratio_in_both_orientations() {
    let case = inputs::registered(L04).unwrap();
    references::check_uniform_flow(root(), &case).unwrap();
    let setup = inputs::setup(&case).unwrap();
    let plane = Plane::new(&setup, "normal_depth_m").unwrap();
    let grids = inputs::uniform_grids(&setup).unwrap();
    assert_eq!(
        grids.iter().map(|&(r, _, _)| r).collect::<Vec<_>>(),
        [0.05, 0.2, 0.5, 1.0, 2.0, 4.0, 10.0, 20.0]
    );
    for (ratio, along, dx) in grids {
        assert_eq!(along, 32);
        assert!((0.02 * dx / 0.01 - ratio).abs() <= 2.0 * f64::EPSILON * ratio);
        for axis in Axis::BOTH {
            let grid = plane.grid(along, dx, axis);
            let s = plane.periodic_study(grid, ratio, 0.033).study;
            s.validate().unwrap();
            assert_eq!(s.stop, Stop::Time(100.0));
            assert!(s.h.iter().all(|&h| h == 0.01));
            assert!(s.qx.iter().chain(&s.qy).all(|&q| q == 0.0));
            assert_eq!(s.manning.unwrap().default.n, 0.033);
            let boundaries = s.boundaries.unwrap();
            let (upstream, downstream, walls) = match axis {
                Axis::X => (
                    boundaries.west,
                    boundaries.east,
                    [boundaries.south, boundaries.north],
                ),
                Axis::Y => (
                    boundaries.south,
                    boundaries.north,
                    [boundaries.west, boundaries.east],
                ),
            };
            assert_eq!(walls, [Boundary::Wall, Boundary::Wall]);
            let Boundary::Periodic { bed_offset_m: up } = upstream else {
                panic!("expected periodic upstream boundary");
            };
            let Boundary::Periodic { bed_offset_m: down } = downstream else {
                panic!("expected periodic downstream boundary");
            };
            assert_eq!(up, -down);
            for row in 0..4 {
                let first = s.bed[grid.index(row, 0)];
                let last = s.bed[grid.index(row, along - 1)];
                let step = -0.02 * dx;
                let tolerance = 4.0 * f64::EPSILON * up;
                assert!((first - (last + up) - step).abs() <= tolerance);
                assert!(((first + down) - last - step).abs() <= tolerance);
            }
        }
    }
}

fn constant_fields(cells: usize, depth: f64, velocity: f64, axis: Axis) -> Frame {
    let (qx, qy) = match axis {
        Axis::X => (depth * velocity, 0.0),
        Axis::Y => (0.0, depth * velocity),
    };
    Frame {
        h: vec![depth; cells],
        qx: vec![qx; cells],
        qy: vec![qy; cells],
    }
}

#[test]
fn final_reductions_use_the_worst_row_of_each_orientation() {
    for axis in Axis::BOTH {
        let grid = Grid {
            axis,
            along: 3,
            across: 4,
            dx: 0.25,
        };
        let mut frame = constant_fields(12, 1.0, 2.0, axis);
        let last = match axis {
            Axis::X => [9, 10, 11],
            Axis::Y => [3, 7, 11],
        };
        frame.h[last[1]] = 1.5;
        assert_eq!(depth_error(grid, &frame, &[1.0; 3]).unwrap(), 0.125);
        let q = match axis {
            Axis::X => &mut frame.qx,
            Axis::Y => &mut frame.qy,
        };
        q[last[0]] = 3.0;
        q[last[1]] = 4.5;
        q[last[2]] = 3.0;
        assert_eq!(velocity_error(grid, &frame, 2.0).unwrap(), 0.5);
    }
}

#[test]
fn recurrence_checks_cells_on_every_update_and_uses_logged_increments() {
    let case = inputs::registered(L04).unwrap();
    let plane = Plane::new(&inputs::setup(&case).unwrap(), "normal_depth_m").unwrap();
    let n: f64 = 0.033;
    for axis in Axis::BOTH {
        let mut reference = Recurrence::new(plane, n);
        let mut speed = 0.0;
        let mut time = 0.0;
        for dt in [0.125, 0.5, 0.0625] {
            // Bracket the positive root using the physical force balance.
            let force = plane.gravity * plane.slope * dt;
            let drag = plane.gravity * n.powi(2) / plane.depth.powf(4.0 / 3.0) * dt;
            let rhs = speed + force;
            let (mut low, mut high) = (0.0, rhs);
            for _ in 0..64 {
                let mid = (low + high) / 2.0;
                if mid + drag * mid * mid < rhs {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            speed = (low + high) / 2.0;
            time += dt;
            let mut frame = constant_fields(128, plane.depth, speed, axis);
            if dt == 0.5 {
                let transverse = match axis {
                    Axis::X => &mut frame.qy,
                    Axis::Y => &mut frame.qx,
                };
                transverse[63] = plane.depth * reference.normal * 0.125;
            }
            reference.observe(axis, time, &frame).unwrap();
            assert!((reference.speed - speed).abs() < 1e-15);
        }
        assert!((reference.max_error - 0.125).abs() < 1e-15);
    }
}

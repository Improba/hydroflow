use std::{cell::Cell, rc::Rc, thread};

use hydroflow_engine::{
    Real,
    solver2d::{
        BoundaryBalance, Restart, integrate, integrate_on_worker, integrate_threaded,
        solve_threaded, solve_with_balance,
    },
};
use hydroflow_model::hydraulic::{Boundaries, Boundary, HydraulicStudy, Manning, Roughness, Stop};

fn uneven(nx: usize, ny: usize) -> HydraulicStudy {
    let count = nx * ny;
    let mut study = HydraulicStudy {
        schema_version: 1,
        nx,
        ny,
        dx: 1.75,
        dy: 2.5,
        gravity: 9.81,
        cfl: 0.72,
        dry_depth: 1e-6,
        h: vec![0.0; count],
        qx: vec![0.0; count],
        qy: vec![0.0; count],
        bed: vec![0.0; count],
        boundaries: None,
        manning: Some(Manning {
            default: Roughness {
                n: 0.0,
                source: "Smooth strip".into(),
            },
            zones: vec![Roughness {
                n: 0.032,
                source: "Rough strip".into(),
            }],
            zone_ids: (0..count).map(|i| (i % 7) % 2).collect(),
        }),
        stop: Stop::Steps(8),
    };
    let mut seed = 0x5ca7_8b0d_u32;
    let mut sample = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        Real::from(seed) / 4294967296.0
    };
    for i in 0..count {
        study.bed[i] = 0.1 * sample();
        let h = match i % 13 {
            0 | 1 => 0.0,
            2 => study.dry_depth,
            _ => sample() + 0.1,
        };
        study.h[i] = h;
        study.qx[i] = h * (sample() - 0.5);
        study.qy[i] = if i % 3 == 0 {
            -0.0
        } else {
            h * (sample() - 0.5)
        };
    }
    study
}

fn bits(step: u64, t: Real, h: &[Real], x: &[Real], y: &[Real], b: BoundaryBalance) -> Vec<u64> {
    let mut fields = vec![
        step,
        t.to_bits(),
        b.inflow_m3.to_bits(),
        b.outflow_m3.to_bits(),
        b.backflow_m3.to_bits(),
    ];
    for warning in [b.first_backflow_s, b.first_approximate_outflow_s] {
        fields.push(warning.map_or(u64::MAX, Real::to_bits));
    }
    fields.extend(h.iter().chain(x).chain(y).map(|v| v.to_bits()));
    fields
}

fn assert_same(study: &HydraulicStudy) {
    let mut reference = Vec::new();
    integrate(study, None, None, |step, t, h, x, y, b| {
        reference.push(bits(step, t, h, x, y, b));
        Ok(true)
    })
    .unwrap();
    for workers in [1, 2, 8] {
        let caller = thread::current().id();
        // Keep a non-Send handle to exercise the observer contract.
        let calls = Rc::new(Cell::new(0));
        let actual = integrate_threaded(study, None, None, workers, |step, t, h, x, y, b| {
            assert_eq!(thread::current().id(), caller);
            assert_eq!(bits(step, t, h, x, y, b), reference[calls.get()]);
            calls.set(calls.get() + 1);
            Ok(true)
        })
        .unwrap();
        assert_eq!(calls.get(), reference.len());
        assert_eq!(actual, workers);

        let mut count = 0;
        let mut owner = None;
        let actual =
            integrate_on_worker(study, None, None, workers, |step, t, [h, x, y], b, pool| {
                let current = thread::current().id();
                assert_eq!(current == caller, workers == 1);
                assert_eq!(*owner.get_or_insert(current), current);
                assert_eq!(pool.count(), workers);
                assert_eq!(bits(step, t, h, x, y, b), reference[count]);
                count += 1;
                Ok(true)
            })
            .unwrap();
        assert_eq!(count, reference.len());
        assert_eq!(actual, workers);
    }
}

#[test]
fn staggered_faces_match_across_blocks_and_partial_rows() {
    for (nx, ny) in [(1, 271), (269, 1), (255, 3), (256, 3), (257, 5), (47, 35)] {
        let mut study = uneven(nx, ny);
        assert_same(&study);
        let periodic = |bed_offset_m| Boundary::Periodic { bed_offset_m };
        study.boundaries = Some(Boundaries {
            west: periodic(0.03125),
            east: periodic(-0.03125),
            south: periodic(-0.0625),
            north: periodic(0.0625),
        });
        assert_same(&study);
        study.boundaries = Some(Boundaries {
            west: Boundary::Outflow,
            east: Boundary::Wall,
            south: Boundary::Wall,
            north: Boundary::Outflow,
        });
        assert_same(&study);
    }
}

#[test]
fn independent_sweeps_also_match_when_repeated_strips_lose_symmetry() {
    let mut study = uneven(33, 13);
    study.manning = None;
    for field in [&mut study.h, &mut study.qx, &mut study.qy, &mut study.bed] {
        let (first, rest) = field.split_at_mut(study.nx);
        for row in rest.chunks_exact_mut(study.nx) {
            row.copy_from_slice(first);
        }
    }
    study.qy.fill(0.0);
    assert_same(&study);
    study.qy.fill(-0.25);
    assert_same(&study);
}

#[test]
fn interruptions_can_change_worker_count_without_changing_the_trajectory() {
    let mut study = uneven(39, 23);
    study.stop = Stop::Time(2.0);
    study.boundaries = Some(Boundaries {
        west: Boundary::Outflow,
        east: Boundary::Outflow,
        ..Default::default()
    });
    let mut serial = Vec::new();
    integrate(&study, None, Some(1), |step, t, h, x, y, b| {
        serial.push(bits(step, t, h, x, y, b));
        Ok(true)
    })
    .unwrap();
    let mut saved = None;
    let actual = integrate_threaded(
        &study,
        None,
        Some(1),
        2,
        |step, time, h, qx, qy, balance| {
            if step == 3 {
                saved = Some(Restart {
                    step,
                    time,
                    h: h.to_vec(),
                    qx: qx.to_vec(),
                    qy: qy.to_vec(),
                    balance,
                });
                return Ok(false);
            }
            Ok(true)
        },
    )
    .unwrap();
    assert_eq!(actual, 2);
    let mut expected = serial[3..].iter();
    let actual = integrate_threaded(&study, saved.as_ref(), Some(1), 8, |step, t, h, x, y, b| {
        assert_eq!(&bits(step, t, h, x, y, b), expected.next().unwrap());
        Ok(true)
    })
    .unwrap();
    assert_eq!(actual, 8);
    assert!(expected.next().is_none());
}

#[test]
fn errors_identify_the_first_serial_cell_even_with_multiple_failures() {
    let mut study = uneven(277, 9);
    // A flat bed and dry upstream neighbor give a zero low-face flux
    // for the positive supersonic discharge in cell 3. Its high face
    // is the first to multiply the large wave speed by its momentum.
    study.bed.fill(0.0);
    study.h[2] = 0.0;
    for overflow in [true, false] {
        for i in [3, 275, 991, 1025] {
            study.h[i] = 0.25;
            study.qx[i] = if overflow { Real::MAX } else { 1e110 };
            study.qy[i] = study.qx[i];
        }
        let no_update = |i, _, _: &[Real], _: &[Real], _: &[Real]| {
            assert_eq!(i, 0);
            Ok(())
        };
        let expected = solve_with_balance(&study, no_update).unwrap_err();
        assert!(
            expected.contains(if overflow {
                "CFL speed at cell 3"
            } else {
                "high X face, cell 3"
            }),
            "{expected}"
        );
        for n in [2, 8] {
            assert_eq!(solve_threaded(&study, n, no_update).unwrap_err(), expected);
        }
    }
}

#[test]
fn invalid_counts_and_observer_failure_are_reported_without_more_output() {
    let study = uneven(5, 3);
    for n in [0, 65, usize::MAX] {
        let err = solve_threaded(&study, n, |_, _, _, _, _| panic!()).unwrap_err();
        assert!(err.contains("threads"), "{err}");
    }
    let mut calls = 0;
    let err = solve_threaded(&study, 2, |step, _, _, _, _| {
        calls += 1;
        if step == 1 {
            Err("stop consuming".into())
        } else {
            Ok(())
        }
    })
    .unwrap_err();
    assert_eq!(err, "stop consuming");
    assert_eq!(calls, 2);
}

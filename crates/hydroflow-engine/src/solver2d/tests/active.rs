use hydroflow_model::hydraulic::{Boundaries, Boundary, HydraulicStudy, Manning, Roughness, Stop};
use rayon::{ThreadPool, ThreadPoolBuilder};

use super::{Axis, Grid, Real, State, basin, cfl_step};
use crate::solver2d::{active::Active, evolve, step::advance, sweep::Sweep};

fn pool() -> ThreadPool {
    ThreadPoolBuilder::new().num_threads(3).build().unwrap()
}

/// Compare every accepted step against the full serial stencil, without
/// repeated-line reuse. Include time, signed zeros and open-face warnings.
fn compare(study: &HydraulicStudy, pool: &ThreadPool) -> Result<(), String> {
    let history = |workers| {
        let mut bits = Vec::new();
        let result = evolve::<false>(study, None, Some(1), workers, |step, t, [h, x, y], b, _| {
            assert!(h.iter().all(|&depth| depth >= 0.0));
            bits.extend([step, t.to_bits()]);
            bits.extend(h.iter().chain(x).chain(y).map(|v| v.to_bits()));
            bits.extend([b.inflow_m3, b.outflow_m3, b.backflow_m3].map(Real::to_bits));
            for warning in [b.first_backflow_s, b.first_approximate_outflow_s] {
                bits.push(warning.map_or(u64::MAX, Real::to_bits));
            }
            Ok(true)
        });
        (bits, result)
    };
    let (expected, result) = history(None);
    let (actual, parallel) = history(Some(pool));
    assert_eq!(parallel, result);
    assert_eq!(expected.len(), actual.len());
    for (i, (&a, &b)) in expected.iter().zip(&actual).enumerate() {
        assert_eq!(a, b, "{}x{}, observation word {i}", study.nx, study.ny);
    }
    parallel.map(|_| ())
}

#[test]
fn isolated_fronts_cross_word_row_and_block_edges_on_both_axes() {
    let pool = pool();
    for (nx, ny) in [(1, 257), (257, 1), (64, 13), (65, 17), (127, 9), (400, 7)] {
        let mut study = basin(nx, ny);
        study.h.fill(0.0);
        study.stop = Stop::Steps(9);
        let roughness = |n| Roughness {
            n,
            source: "front test".into(),
        };
        study.manning = Some(Manning {
            default: roughness(0.0),
            zones: vec![roughness(0.04)],
            zone_ids: (0..nx * ny).map(|i| i % 2).collect(),
        });
        for i in [0, 63, 128, 255, nx * ny - 1] {
            study.h[i] = 1.0;
            study.qx[i] = -0.5;
            study.qy[i] = 0.25;
        }
        study.h[77] = -0.0;
        compare(&study, &pool).unwrap();
        let periodic = Boundary::Periodic { bed_offset_m: 0.0 };
        study.boundaries = Some(Boundaries {
            west: periodic.clone(),
            east: periodic.clone(),
            south: periodic.clone(),
            north: periodic,
        });
        compare(&study, &pool).unwrap();
    }
}

#[test]
fn thin_films_and_partitioned_edges_match_dense_transport() {
    let mut study = basin(129, 9);
    study.h.fill(0.0);
    study.stop = Stop::Steps(7);
    study.boundaries = Some(Boundaries {
        west: Boundary::Partition {
            outflow: (0..study.ny).map(|i| i % 2 == 0).collect(),
        },
        north: Boundary::Outflow,
        ..Default::default()
    });
    let front = 4 * study.nx + 63;
    study.h[front] = study.dry_depth / 2.0;
    study.h[0] = 1.0;
    study.qx[0] = 0.5;
    study.h[study.nx * study.ny - 1] = 0.5;
    study.bed[study.nx] = 2.0;
    compare(&study, &pool()).unwrap();
    super::solve(&study, |step, _, h, _, _| {
        if step == 2 {
            assert!(h[front + 2] > 0.0 && h[front + 2] < study.dry_depth);
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn underflow_and_flux_failures_report_the_first_serial_error() {
    let pool = pool();
    let mut study = basin(65, 11);
    study.h.fill(0.0);
    study.gravity = 0.25;
    for (depth, reason) in [(Real::from_bits(1), "CFL"), (1e130, "flux")] {
        study.h[256] = depth;
        study.h[512] = depth;
        let err = compare(&study, &pool).unwrap_err();
        assert!(err.contains(reason), "{err}");
        if reason == "CFL" {
            assert!(err.contains("cell 256"), "{err}");
        }
    }
}

#[test]
fn retired_flux_and_alternate_state_are_cleared_before_skipping() {
    let mut study = basin(131, 7);
    study.h.fill(0.0);
    let source = 3 * study.nx + 64;
    study.h[source] = 1.0;
    let mut grid = Grid::new(&study);
    grid.active = Some(Active::new(study.h.len()));
    let mut state = State::initial(&study);
    let mut next = state.clone();
    let mut x = Sweep::new(&grid, Axis::X).unwrap();
    let mut y = Sweep::new(&grid, Axis::Y).unwrap();

    pool().install(|| {
        for step in 0..3 {
            cfl_step(&mut grid, &state, study.cfl, [0.0; 2]).unwrap();
            let active = grid.active.as_ref().unwrap();
            assert_eq!(active.cells(3, &grid).any(|j| j == 64), step < 2);
            for sweep in [&mut x, &mut y] {
                sweep.evaluate(&grid, &state).unwrap();
            }
            let update = |dt, next: &mut State| advance(&grid, &state, next, &x, &y, dt, None);
            if step == 0 {
                // Deliberately overspend the water in the isolated cell.
                let err = update(1.0, &mut next).unwrap_err();
                assert!(err.contains(&format!("cell {source}:")), "{err}");
                assert!(err.contains("outflow depth=4"), "{err}");
                // Force the entire puddle to disappear between sweeps.
                // Keep its old state in the alternate buffer.
                next = state.clone();
                state.h[source] = 0.0;
                state.h[0] = 1.0;
            } else {
                update(0.125, &mut next).unwrap();
                for i in [
                    source,
                    source - 1,
                    source + 1,
                    source - study.nx,
                    source + study.nx,
                ] {
                    assert_eq!(next.h[i].to_bits(), 0);
                    assert_eq!(next.qx[i].to_bits(), 0);
                    assert_eq!(next.qy[i].to_bits(), 0);
                }
            }
        }
    });
}

#[test]
fn the_dry_side_of_a_front_still_checks_unscaled_outflow() {
    use crate::solver2d::flux::Flux;

    let mut study = basin(129, 5);
    study.h.fill(0.0);
    let dry = 2 * study.nx + 63;
    study.h[dry + 1] = 1.0;
    let mut grid = Grid::new(&study);
    grid.active = Some(Active::new(study.h.len()));
    let state = State::initial(&study);
    let mut x = Sweep::new(&grid, Axis::X).unwrap();
    let mut y = Sweep::new(&grid, Axis::Y).unwrap();
    pool().install(|| {
        // Refresh twice to leave the full-grid startup mask.
        for _ in 0..2 {
            cfl_step(&mut grid, &state, study.cfl, [0.0; 2]).unwrap();
        }
        x.evaluate(&grid, &state).unwrap();
        y.evaluate(&grid, &state).unwrap();
        // Inject an outward flux so small that scaling rounds it to zero.
        x.store(
            grid.faces(dry, Axis::X)[1],
            Flux {
                mass: Real::from_bits(1),
                normal_left: 0.0,
                normal_right: 0.0,
                tangent: 0.0,
            },
        );
        let err = advance(&grid, &state, &mut state.clone(), &x, &y, 0.125, None).unwrap_err();
        for detail in [
            format!("cell {dry}:"),
            "outflow depth=0".into(),
            "dry outflow=true".into(),
        ] {
            assert!(err.contains(&detail), "{err}");
        }
    });
}

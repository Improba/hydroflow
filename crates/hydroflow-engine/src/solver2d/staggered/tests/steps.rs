//! Steps that what the sides bring must shorten, though the water inside asks for nothing.

use super::fine::divide;
use super::*;

/// Ten dry cells of 1 m with this condition at the west and walls elsewhere, and the same with the
/// two first cells divided.
fn dry(west: Boundary) -> [HydraulicStudy; 2] {
    let mut s = study(10, 1, 1.0, Stop::Time(10.0));
    s.boundaries = Some(Boundaries {
        west,
        ..Boundaries::default()
    });
    let levels = (0..10).map(|c| u32::from(c < 2)).collect();
    let fine = divide(s.clone(), levels, |_, _| 0.0);
    [s, fine]
}

fn entered(s: &HydraulicStudy, period_s: Option<u32>) -> Real {
    run(s, None, period_s, 1).pop().unwrap().balance.inflow_m3
}

#[test]
fn no_step_jumps_over_a_level_that_rises() {
    // From the bed, and from far below it.
    for start in [0.0, -10.0] {
        let stage = series(Interpolation::Linear, &[(0.0, start), (10.0, 1.0)]);
        for s in dry(level(stage)) {
            let [once, read] = [None, Some(1)].map(|period| entered(&s, period));
            assert!(
                read > 0.0 && (once / read - 1.0).abs() < 0.1,
                "{once} {read}"
            );
        }
    }
}

/// The mean discharge of a step brings its integral, though the rise makes the first steps start again.
#[test]
fn a_discharge_that_rises_over_dry_ground_brings_its_exact_volume() {
    let inflow = series(Interpolation::Linear, &[(0.0, 1e-12), (10.0, 1.0)]);
    for s in dry(discharge(inflow)) {
        // The largest discharge of the step first tried, 1 m2/s after 10 s, sets the next trial.
        assert!(run(&s, None, None, 1)[1].time <= 0.4501 / (9.81 as Real).cbrt());
        for period in [None, Some(1)] {
            let volume = entered(&s, period);
            assert!((volume / (5.0 + 5e-12) - 1.0).abs() <= 1e-12, "{volume}");
        }
    }
}

/// One dry cell of 100 m takes 400 m3 from a ramp between 1 and 3 m2/s in 2 s, wherever the steps
/// end. So do two cells, the first one divided. Irregular ends are runs that stop there and resume.
#[test]
fn the_volume_of_a_ramp_does_not_depend_on_output_times() {
    let ramps = [[1.0, 3.0], [3.0, 1.0]].map(|[a, b]| [(0.0, a), (2.0, b)]);
    for (ramp, cells) in ramps.iter().flat_map(|ramp| [(ramp, 1), (ramp, 2)]) {
        let mut s = study(cells, 1, 100.0, Stop::Time(2.0));
        s.boundaries = Some(Boundaries {
            west: discharge(series(Interpolation::Linear, ramp)),
            ..Boundaries::default()
        });
        if cells == 2 {
            s = divide(s, vec![1, 0], |_, _| 0.0);
        }
        let mut volumes = [None, Some(1)].map(|period| entered(&s, period)).to_vec();
        let mut saved: Option<Restart> = None;
        for stop in [0.3, 0.7, 1.9, 2.0] {
            s.stop = Stop::Time(stop);
            saved = run(&s, saved.as_ref(), None, 1).pop();
        }
        volumes.push(saved.unwrap().balance.inflow_m3);
        let exact = |volume: &Real| (volume / 400.0 - 1.0).abs() <= 1e-12;
        assert!(volumes.iter().all(exact), "{ramp:?}: {volumes:?}");
    }
}

/// Nothing but the slope after the side moves this water.
#[test]
fn a_normal_depth_bounds_the_step_of_a_single_cell() {
    let mut s = study(1, 1, 1.0, Stop::Steps(1));
    s.h = vec![1.0];
    s.manning = Some(Manning {
        default: Roughness {
            n: 0.03,
            source: "Test".into(),
        },
        zones: vec![],
        zone_ids: vec![0],
    });
    s.boundaries = Some(Boundaries {
        east: Boundary::NormalDepth { slope: 0.01 },
        ..Boundaries::default()
    });
    let end = run(&s, None, None, 1).pop().unwrap();
    assert!(end.time < 1.0 && end.balance.outflow_m3 > 0.0);
    assert!((end.h[0] + end.balance.outflow_m3 - 1.0).abs() < 1e-14);
}

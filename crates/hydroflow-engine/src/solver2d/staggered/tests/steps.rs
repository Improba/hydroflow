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

#[test]
fn no_step_jumps_over_a_discharge_that_rises() {
    let inflow = series(Interpolation::Linear, &[(0.0, 1e-12), (10.0, 1.0)]);
    for s in dry(discharge(inflow)) {
        // A step keeps the discharge of its start, so a rising one brings a little less.
        let once = entered(&s, None);
        assert!((4.5..5.0).contains(&once), "{once}");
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

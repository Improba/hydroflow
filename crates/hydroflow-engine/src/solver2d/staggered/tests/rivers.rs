//! Rivers of a study: uniform flow, volumes that vary, and what the run records.

use super::fine::divide;
use super::*;
use crate::solver2d::river_entries;

const SLOPE: Real = 0.01;
const N: Real = 0.05;

fn river(discharge_m3_s: Signal, slope: Option<Real>) -> Boundary {
    Boundary::RiverInflow {
        discharge_m3_s,
        slope,
    }
}

/// A channel with a flat bank of 0.3 m on two of its four rows, and walls along it. The river
/// enters by three rows of the west. Its bed falls from row to row by `SLOPE`.
fn channel(discharge: Signal, slope: Option<Real>, stop: Stop) -> HydraulicStudy {
    let (nx, ny, dx) = (10, 4, 2.0);
    let mut s = study(nx, ny, dx, stop);
    for c in 0..nx * ny {
        let bank = [0.3, 0.0, 0.3, 9.0][c / nx];
        s.bed[c] = bank - SLOPE * dx * (c % nx) as Real;
    }
    let default = Roughness {
        n: N,
        source: "Test".into(),
    };
    s.manning = Some(Manning {
        default,
        zones: vec![],
        zone_ids: vec![0; nx * ny],
    });
    s.boundaries = Some(Boundaries {
        west: Boundary::Segments {
            parts: vec![Boundary::Wall, river(discharge, slope)],
            faces: vec![1, 1, 1, 0],
        },
        east: Boundary::NormalDepth { slope: SLOPE },
        ..Boundaries::default()
    });
    s
}

/// The same with fine cells beside both sides.
fn divided(s: &HydraulicStudy) -> HydraulicStudy {
    let (nx, dx) = (s.nx, s.dx);
    let levels = (0..s.nx * s.ny).map(|c| u32::from(!(2..8).contains(&(c % nx))));
    let middle = move |x: Real| (x / dx).floor() * dx + 0.5 * dx;
    divide(s.clone(), levels.collect(), move |x, _| {
        -SLOPE * (x - middle(x))
    })
}

#[test]
fn a_river_reaches_its_uniform_depths_from_dry_ground() {
    let carried = |depth: Real| SLOPE.sqrt() / N * depth.powf(5.0 / 3.0);
    let total = 2.0 * (carried(0.8) + 2.0 * carried(0.5));
    let whole = channel(Signal::Constant(total), Some(SLOPE), Stop::Time(400.0));
    for s in [divided(&whole), whole] {
        let end = run(&s, None, None, 1).pop().unwrap();
        for (c, h) in end.h.iter().enumerate() {
            let expected = [0.5, 0.8, 0.5, 0.0][c / s.nx];
            assert!((h - expected).abs() < 1e-6, "cell {c}: {h}");
        }
        // Dry ground was below the critical depth at first only.
        let [first, last] = end.balance.torrential_inflow_s.unwrap();
        assert!(first == 0.0 && last < 100.0, "{last}");
    }
}

#[test]
fn a_river_that_varies_brings_its_exact_volume_and_keeps_its_bits() {
    let samples = [(0.0, 0.0), (20.0, 4.0), (30.0, 1.0), (40.0, 1.0)];
    for slope in [None, Some(SLOPE)] {
        let flood = series(Interpolation::Linear, &samples);
        let whole = channel(flood, slope, Stop::Time(50.0));
        for (s, threads) in [(divided(&whole), 1), (whole, 3)] {
            let states = run(&s, None, Some(7), 1);
            assert_eq!(states, run(&s, None, Some(7), threads));
            let end = states.last().unwrap();
            let brought = end.balance.inflow_m3;
            assert!((brought / 85.0 - 1.0).abs() <= 1e-12, "{brought}");
            let times: Vec<Real> = states.iter().map(|state| state.time).collect();
            assert!([20.0, 30.0, 40.0].iter().all(|knot| times.contains(knot)));
            for from in [1, states.len() / 2, states.len() - 2] {
                let saved = &states[from];
                saved.validate(&s, Some(7)).unwrap();
                assert_eq!(states[from..], run(&s, Some(saved), Some(7), 1));
            }
            let mut wrong = end.clone();
            wrong.balance.torrential_inflow_s = Some([3.0, 2.0]);
            assert!(wrong.validate(&s, Some(7)).is_err());
        }
    }
}

#[test]
fn a_study_tells_which_rivers_lack_a_slope_or_are_torrents() {
    let of = |slope, discharge| {
        let whole = channel(Signal::Constant(discharge), slope, Stop::Steps(1));
        let [whole, fine] = [divided(&whole), whole].map(|s| river_entries(&s).unwrap());
        assert_eq!(whole, fine);
        assert_eq!((whole.len(), whole[0].side, whole[0].part), (1, 0, Some(1)));
        (whole[0].sloped, whole[0].torrent)
    };
    assert_eq!(of(None, 3.0), (false, false));
    assert_eq!(of(Some(0.001), 3.0), (true, false));
    assert_eq!(of(Some(0.1), 3.0), (true, true));
    assert_eq!(of(Some(0.1), 0.0), (true, false));
}

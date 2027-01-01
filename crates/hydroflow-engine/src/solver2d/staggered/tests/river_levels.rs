//! Levels of a river and torrents given at the sides of a study.

use super::super::evolve;
use super::fine::divide;
use super::*;
use crate::solver2d::Enriched;

const N: Real = 0.03;

/// A channel of three rows and a high bank, which falls by `slope`, and the same with fine cells
/// beside both sides. Water crosses the three rows of both ends.
fn channels(slope: Real, [west, east]: [Boundary; 2], stop: Stop) -> [HydraulicStudy; 2] {
    let (nx, ny, dx) = (10, 4, 2.0);
    let mut s = study(nx, ny, dx, stop);
    for c in 0..nx * ny {
        let bank = if c < 3 * nx { 0.0 } else { 9.0 };
        s.bed[c] = bank - slope * dx * ((c % nx) as Real + 0.5);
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
    let part = |side| Boundary::Segments {
        parts: vec![Boundary::Wall, side],
        faces: vec![1, 1, 1, 0],
    };
    s.boundaries = Some(Boundaries {
        west: part(west),
        east: part(east),
        ..Boundaries::default()
    });
    let levels = (0..nx * ny).map(|c| u32::from(!(2..8).contains(&(c % nx))));
    let middle = move |x: Real| (x / dx).floor() * dx + 0.5 * dx;
    let fine = divide(s.clone(), levels.collect(), move |x, _| {
        -slope * (x - middle(x))
    });
    [s, fine]
}

fn torrent(depth_m: Signal, inflow_m2_s: Signal) -> Boundary {
    Boundary::SupercriticalInflow {
        depth_m,
        inflow_m2_s,
        tangent_m_s: Signal::Constant(0.0),
    }
}

/// Start with this depth on the three rows.
fn fill(s: &mut HydraulicStudy, depth: Real) {
    s.h[..30].fill(depth);
    if let Some(division) = &mut s.division {
        for (h, bed) in division.h.iter_mut().zip(&division.bed) {
            *h = if *bed < 5.0 { depth } else { 0.0 };
        }
    }
}

/// Resume at several steps with the same bits, and give the end.
fn resumed(s: &HydraulicStudy) -> Restart {
    let states = run(s, None, Some(3), 1);
    for from in [1, states.len() / 2, states.len() - 2] {
        let saved = &states[from];
        saved.validate(s, Some(3)).unwrap();
        assert_eq!(states[from..], run(s, Some(saved), Some(3), 1));
    }
    states.into_iter().next_back().unwrap()
}

#[test]
fn a_torrent_brings_its_exact_volume_at_its_own_depth() {
    let depth = series(Interpolation::Hold, &[(0.0, 0.2), (7.0, 0.25)]);
    let inflow = series(Interpolation::Linear, &[(0.0, 1.0), (5.0, 1.0), (9.0, 1.4)]);
    let ends = [
        torrent(depth, inflow),
        Boundary::NormalDepth { slope: 0.05 },
    ];
    for s in channels(0.05, ends, Stop::Time(12.0)) {
        let times: Vec<Real> = (run(&s, None, Some(3), 1).iter())
            .map(|state| state.time)
            .collect();
        assert!([5.0, 7.0, 9.0].iter().all(|knot| times.contains(knot)));
        let end = resumed(&s);
        // Steps take the discharge of their start, below the mean while it grows.
        let brought = end.balance.inflow_m3 / 6.0;
        assert!((13.9..14.0).contains(&brought), "{brought}");
        assert_eq!(end.balance.torrential_inflow_s, None);
    }
    let constant = |value| Signal::Constant(value);
    let depth = (1.2 * N / 0.05_f64.sqrt()).powf(0.6);
    let ends = [
        torrent(constant(depth), constant(1.2)),
        Boundary::NormalDepth { slope: 0.05 },
    ];
    for s in channels(0.05, ends, Stop::Time(60.0)) {
        let end = run(&s, None, None, 1).pop().unwrap();
        let brought = end.balance.inflow_m3 / (1.2 * 6.0 * 60.0);
        assert!((brought - 1.0).abs() < 1e-12, "{brought}");
        for (c, h) in end.h.iter().enumerate() {
            let expected = if c < 30 { depth } else { 0.0 };
            assert!((h - expected).abs() < 1e-6, "cell {c}: {h}");
        }
    }
}

#[test]
fn a_drowned_torrent_tells_where_when_and_how_deep() {
    let ends = [
        torrent(Signal::Constant(0.2), Signal::Constant(1.0)),
        Boundary::Wall,
    ];
    for s in channels(0.0, ends, Stop::Time(1e4)) {
        let mut last = (0, 0.0, Vec::new());
        let observer = |step, time, [h, ..]: [&[Real]; 3], _, _: Enriched<'_>| {
            last = (step, time, h.to_vec());
            Ok(true)
        };
        let why = evolve(&s, None, None, None, observer).unwrap_err();
        let (step, time, h) = last;
        // The state shown last is the one that the next step refused.
        let start = format!(
            "step {} at t={time}: Drowned inlet, west side, cell ",
            step + 1
        );
        assert!(why.starts_with(&start), "{why}");
        let conjugate = 0.1 * ((1.0 + 8.0 / (9.81 * 0.008_f64)).sqrt() - 1.0);
        assert!(why.contains(&format!("conjugate depth {conjugate:.4} m")));
        assert!(h.iter().step_by(s.nx).any(|h| *h > 0.99 * conjugate));
        let cause = why.rsplit(": ").next().unwrap();
        assert!(cause.starts_with("Drowned inlet") && cause.len() <= 160);
    }
}

#[test]
fn the_level_of_a_river_follows_its_signal_and_tells_when_water_enters_fast() {
    // On steep dry ground, then over slow water.
    for (slope, start) in [(0.05, 0.0), (0.0005, 0.3)] {
        let samples = [(0.0, start - 0.01), (8.0, 0.4), (30.0, 0.3)];
        let stage = series(Interpolation::Linear, &samples);
        let ends = [
            Boundary::RiverLevel { stage_m: stage },
            Boundary::NormalDepth { slope },
        ];
        for mut s in channels(slope, ends, Stop::Time(40.0)) {
            fill(&mut s, start);
            let states = run(&s, None, Some(3), 1);
            assert!(states.iter().any(|state| state.time == 8.0));
            let end = resumed(&s);
            let first = end.balance.first_torrential_level_s;
            assert_eq!(first.is_some(), start == 0.0, "{first:?}");
            assert!(first.is_none_or(|first| first > 0.0));
            assert!(end.balance.inflow_m3 > 0.0);
            let mut wrong = end.clone();
            wrong.balance.first_torrential_level_s = Some(1e3);
            assert!(wrong.validate(&s, Some(3)).is_err());
        }
    }
}

/// A lake whose level lies below the sill of one side and above the ground of the other.
#[test]
fn a_lake_rests_under_the_level_of_a_river() {
    let river = Boundary::RiverLevel {
        stage_m: Signal::Constant(0.7),
    };
    for mut s in channels(0.0, [river.clone(), river], Stop::Time(100.0)) {
        fill(&mut s, 0.7);
        let end = run(&s, None, None, 1).pop().unwrap();
        assert!(end.h[..30].iter().all(|h| (h - 0.7).abs() < 1e-12));
        assert!(end.qx.iter().chain(&end.qy).all(|q| q.abs() < 1e-12));
    }
}

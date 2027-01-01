//! Several conditions on one side of a study, on whole and divided grids.

use super::fine::{bumps, divide, patch};
use super::*;
use crate::solver2d::Meeting;

/// The side with its faces shared between equal copies of its condition.
fn cut(side: &Boundary, faces: usize) -> Boundary {
    Boundary::Segments {
        parts: vec![side.clone(); 3],
        faces: (0..faces as u32).map(|k| (k / 3) % 3).collect(),
    }
}

fn divided(s: HydraulicStudy) -> HydraulicStudy {
    let levels = patch(s.nx, s.ny);
    divide(s, levels, bumps)
}

/// A flood whose four sides each hold several conditions.
fn mixed_flood() -> HydraulicStudy {
    let mut s = flood();
    let flood = [(0.0, 0.2), (1.7, 1.5), (4.3, 0.4)];
    let stage = [(0.0, 2.5), (2.6, 0.2), (5.1, 1.9)];
    let parts = vec![
        discharge(series(Interpolation::Linear, &flood)),
        Boundary::Wall,
        level(series(Interpolation::Hold, &stage)),
        Boundary::Outflow,
    ];
    let side = |count: usize, first: usize| Boundary::Segments {
        parts: parts.clone(),
        faces: (0..count).map(|k| ((k / 3 + first) % 4) as u32).collect(),
    };
    s.boundaries = Some(Boundaries {
        west: side(s.ny, 0),
        east: side(s.ny, 3),
        south: side(s.nx, 1),
        north: Boundary::Partition {
            outflow: (0..s.nx).map(|k| k % 5 < 2).collect(),
        },
    });
    s
}

#[test]
fn equal_portions_give_the_bits_of_the_whole_side() {
    let whole = flood();
    let mut parts = whole.clone();
    let sides = parts.boundaries.as_mut().unwrap();
    for (side, faces) in [
        (&mut sides.west, whole.ny),
        (&mut sides.east, whole.ny),
        (&mut sides.south, whole.nx),
        (&mut sides.north, whole.nx),
    ] {
        *side = cut(side, faces);
    }
    // Only the places where water meets differ: a whole side has no portions to name.
    let bare = |s: &HydraulicStudy, threads: usize| {
        let mut states = run(s, None, Some(2), threads);
        for state in &mut states {
            state.balance.first_meetings = [None; 4];
        }
        states
    };
    assert_eq!(bare(&whole, 2), bare(&parts, 2));
    let [whole, parts] = [whole, parts].map(divided);
    assert_eq!(bare(&whole, 1), bare(&parts, 1));
}

#[test]
fn mixed_sides_keep_the_water_the_bits_and_the_signal_samples() {
    for (s, threads) in [(mixed_flood(), 3), (divided(mixed_flood()), 1)] {
        let states = run(&s, None, Some(2), 1);
        assert_eq!(states, run(&s, None, Some(2), threads));
        let volume = |state: &Restart| s.dx * s.dy * state.h.iter().sum::<Real>();
        for state in &states {
            let b = state.balance;
            let gap = volume(state) - volume(&states[0]) - (b.inflow_m3 - b.outflow_m3);
            assert!(gap.abs() <= 1e-12 * (volume(&states[0]) + b.inflow_m3));
            assert!(state.h.iter().all(|&h| h >= 0.0));
        }
        let times: Vec<Real> = states.iter().map(|state| state.time).collect();
        for wanted in [1.7, 2.6, 4.3, 5.1] {
            assert!(times.contains(&wanted), "{wanted}");
        }
        for from in [1, 40, states.len() - 2] {
            let saved = &states[from];
            saved.validate(&s, Some(2)).unwrap();
            assert_eq!(states[from..], run(&s, Some(saved), Some(2), 1));
        }
        // Only the free faces can tell that water left them slower than its waves.
        let b = states.last().unwrap().balance;
        assert!(b.first_approximate_outflow_s.is_some());
    }
}

/// A portion brings its discharge times its length, and the walls around it nothing.
#[test]
fn a_discharge_on_a_portion_brings_its_exact_volume() {
    let (nx, ny, inflow) = (12, 9, 0.5);
    let mut s = study(nx, ny, 2.0, Stop::Time(5.0));
    s.h.fill(1.0);
    s.boundaries = Some(Boundaries {
        west: Boundary::Segments {
            parts: vec![Boundary::Wall, discharge(Signal::Constant(inflow))],
            faces: (0..ny).map(|j| u32::from((3..7).contains(&j))).collect(),
        },
        ..Boundaries::default()
    });
    let fine = (0..nx * ny)
        .map(|c| u32::from(c % nx < 4 && c / nx > 4))
        .collect();
    for s in [s.clone(), divide(s, fine, |_, _| 0.0)] {
        let states = run(&s, None, None, 1);
        let volume = |state: &Restart| state.h.iter().sum::<Real>() * s.dx * s.dy;
        let end = states.last().unwrap();
        let exact = inflow * 4.0 * s.dx * 5.0;
        for brought in [end.balance.inflow_m3, volume(end) - volume(&states[0])] {
            assert!((brought / exact - 1.0).abs() <= 1e-12, "{brought}");
        }
        assert_eq!(end.balance.outflow_m3, 0.0);
    }
}

#[test]
fn a_lake_stays_at_rest_beside_mixed_portions() {
    let (nx, ny) = (16, 12);
    let mut s = study(nx, ny, 1.0, Stop::Steps(100));
    for c in 0..nx * ny {
        s.bed[c] = 0.03 * ((c * 7 % 40) as Real);
        s.h[c] = (1.0 - s.bed[c]).max(0.0);
    }
    let side = |count: usize, first: usize| Boundary::Segments {
        parts: vec![
            level(Signal::Constant(1.0)),
            Boundary::Wall,
            Boundary::Outflow,
        ],
        faces: (0..count).map(|k| ((k / 2 + first) % 3) as u32).collect(),
    };
    s.boundaries = Some(Boundaries {
        west: side(ny, 0),
        east: side(ny, 1),
        south: side(nx, 2),
        north: side(nx, 0),
    });
    for s in [s.clone(), divide(s, patch(nx, ny), |_, _| 0.0)] {
        for state in run(&s, None, None, 1) {
            let [u, v] = state.faces.unwrap_or_default();
            let fine = state.fine.map_or(vec![], |fine| fine.speeds);
            let fastest = u
                .iter()
                .chain(&v)
                .chain(&fine)
                .fold(0.0, |m: Real, u| m.max(u.abs()));
            assert!(fastest <= 1e-12, "{fastest}");
        }
    }
}

/// Still water 1 m deep, except that the cells of the western column move at these speeds.
fn moving(speeds: &[Real], west: Boundary) -> HydraulicStudy {
    let (nx, ny) = (6, speeds.len());
    let mut s = study(nx, ny, 2.0, Stop::Steps(2));
    s.h.fill(1.0);
    for (j, u) in speeds.iter().enumerate() {
        s.qx[j * nx] = *u;
    }
    s.boundaries = Some(Boundaries {
        west,
        ..Boundaries::default()
    });
    s
}

fn segments(parts: Vec<Boundary>, faces: &[u32]) -> Boundary {
    let faces = faces.to_vec();
    Boundary::Segments { parts, faces }
}

/// First meeting on the western side, the same on the whole grid and with fine cells beside it.
fn meeting(s: &HydraulicStudy) -> Option<Option<[u32; 2]>> {
    let levels = (0..s.nx * s.ny).map(|c| u32::from(c % s.nx < 2));
    let fine = divide(s.clone(), levels.collect(), |_, _| 0.0);
    let [whole, fine] = [s, &fine].map(|s| {
        let states = run(s, None, None, 1);
        states[1].validate(s, None).unwrap();
        states[1].balance.first_meetings[0]
    });
    let place = |meeting: Meeting| (meeting.time_s, meeting.parts);
    assert_eq!(whole.map(place), fine.map(place));
    whole.map(|meeting| {
        assert_eq!(meeting.time_s, 0.0);
        meeting.parts
    })
}

/// What the run sees decides, not what the study declares nor its values.
#[test]
fn inflow_beside_outflow_is_observed_whatever_the_conditions() {
    let at = |stage: Real| level(Signal::Constant(stage));
    let inlet = || discharge(Signal::Constant(0.5));
    let speeds = [1.0, 1.0, -1.0, -1.0];
    assert_eq!(meeting(&moving(&speeds, at(1.0))), Some(None));
    let equal = segments(vec![at(1.0), at(1.0)], &[0, 0, 1, 1]);
    assert_eq!(meeting(&moving(&speeds, equal)), Some(Some([0, 1])));
    let inside = segments(vec![at(1.0), Boundary::Wall], &[0, 0, 0, 1]);
    assert_eq!(meeting(&moving(&speeds, inside)), Some(Some([0, 0])));
    let out = [-1.0; 4];
    let beside = segments(vec![Boundary::Outflow, inlet()], &[0, 0, 1, 1]);
    assert_eq!(meeting(&moving(&out, beside)), Some(Some([1, 0])));
    let apart = vec![Boundary::Outflow, Boundary::Wall, inlet()];
    assert_eq!(meeting(&moving(&out, segments(apart, &[0, 0, 1, 2]))), None);
    // A level below the ground lets nothing in.
    let dry = segments(vec![at(-1.0), Boundary::Outflow], &[0, 0, 1, 1]);
    assert_eq!(meeting(&moving(&out, dry)), None);
}

/// On a side of two faces the meeting holds all that crossed in the first step.
#[test]
fn a_meeting_gives_the_volumes_that_met() {
    let inlet = discharge(Signal::Constant(0.5));
    let s = moving(
        &[-1.0; 2],
        segments(vec![Boundary::Outflow, inlet], &[0, 1]),
    );
    for s in [divide(s.clone(), vec![0; 12], |_, _| 0.0), s] {
        let mut state = run(&s, None, None, 1).swap_remove(1);
        let [entered, left] = state.balance.first_meetings[0].unwrap().volumes_m3;
        assert!(entered > 0.0 && left > entered);
        let all = [state.balance.inflow_m3, state.balance.outflow_m3];
        assert_eq!([entered, left], all);
        state.validate(&s, None).unwrap();
        let meeting = state.balance.first_meetings[0].as_mut().unwrap();
        meeting.volumes_m3[0] = 2.0 * entered;
        assert!(state.validate(&s, None).is_err());
    }
}

/// Water starts slower than its waves and passes them within the first step.
#[test]
fn a_first_slow_outflow_is_seen_at_the_start_of_its_step() {
    let mut s = study(6, 2, 12.0, Stop::Time(1.0));
    s.h.fill(1.0);
    (s.qx[4], s.qx[5]) = (-3.0, 3.0);
    s.boundaries = Some(Boundaries {
        east: segments(vec![Boundary::Outflow, Boundary::Wall], &[0, 1]),
        ..Boundaries::default()
    });
    let fine = divide(
        s.clone(),
        (0..12).map(|c| u32::from(c == 5)).collect(),
        |_, _| 0.0,
    );
    for s in [s, fine] {
        let last = run(&s, None, None, 1).pop().unwrap();
        assert_eq!(last.balance.first_approximate_outflow_s, Some(0.0));
    }
}

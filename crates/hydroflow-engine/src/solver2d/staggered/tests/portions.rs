//! Several conditions on one side of a study, on whole and divided grids.

use super::fine::{bumps, divide, patch};
use super::*;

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
    assert_eq!(run(&whole, None, Some(2), 2), run(&parts, None, Some(2), 2));
    let [whole, parts] = [whole, parts].map(divided);
    assert_eq!(run(&whole, None, Some(2), 1), run(&parts, None, Some(2), 1));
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

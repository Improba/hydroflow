//! Short checks of the openings. The verification cases live elsewhere.

use super::tests::{Noise, WALLS, setup};
use super::{Base, Opening, SPEEDS, Side, slot};

const G: f64 = 9.81;

fn full(axis: usize, cell: [usize; 2]) -> Opening {
    let mut direction = [0.0; 2];
    direction[axis] = 1.0;
    Opening {
        axis,
        cell,
        bottom: -1e3,
        top: f64::INFINITY,
        coefficient: 1.0,
        direction,
    }
}

const SKEW: [f64; 2] = [0.8, 0.6];

/// A mixed set on a 9 x 7 grid: a skew weir, a deck with water above and below, a gate.
fn mixed() -> Vec<Opening> {
    let mut list: Vec<Opening> = (0..7)
        .map(|j| Opening {
            bottom: 0.3,
            direction: SKEW,
            ..full(0, [3, j])
        })
        .collect();
    for j in 0..7 {
        let below = Opening {
            top: 0.9,
            coefficient: 0.8,
            ..full(0, [6, j])
        };
        list.extend([
            below,
            Opening {
                bottom: 1.0,
                ..full(0, [6, j])
            },
        ]);
    }
    list.extend((0..9).map(|i| Opening {
        top: 0.7,
        direction: [-0.6, -0.8],
        ..full(1, [i, 4])
    }));
    list
}

fn largest(values: &[f64]) -> f64 {
    values.iter().fold(0.0, |m, v| m.max(v.abs()))
}

#[test]
fn a_lake_stays_at_rest_around_openings() {
    let bed = Noise(3).list(63, 0.0, 1.5);
    let h: Vec<f64> = bed.iter().map(|b| (0.8 - b).max(0.0)).collect();
    let setup = setup(9, 7, 1.0, bed, 0.0, WALLS);
    let mut base = Base::with_openings(setup, h.clone(), None, None, mixed(), None).unwrap();
    base.advance(50.0).unwrap();
    for speeds in [base.u(), base.v(), base.opening_speeds()] {
        assert!(largest(speeds) < 1e-12);
    }
    assert!(base.h().iter().zip(&h).all(|(a, b)| (a - b).abs() < 1e-12));
}

/// Full openings let a uniform current pass, subcritical or not, alone or in a row.
#[test]
fn a_uniform_current_crosses_full_openings() {
    for froude in [0.3, 3.0] {
        let speed = froude * G.sqrt();
        let mut sides = WALLS;
        sides[0] = Side::Discharge {
            q: speed,
            speed: Some(speed),
            rate: 0.0,
        };
        sides[1] = Side::Free;
        let n = 60;
        let list: Vec<Opening> = [20, 30, 31, 32].iter().map(|i| full(0, [*i, 0])).collect();
        let mut base = Base::with_openings(
            setup(n, 1, 1.0, vec![0.0; n], 0.0, sides),
            vec![1.0; n],
            Some(vec![speed; n + 1]),
            None,
            list,
            Some(vec![speed; 4]),
        )
        .unwrap();
        for _ in 0..3 {
            base.step(1.0).unwrap();
        }
        assert!(base.h()[10..45].iter().all(|h| (h - 1.0).abs() < 1e-12));
        let steady = |u: &f64| (u / speed - 1.0).abs() < 1e-12;
        assert!(base.opening_speeds().iter().all(steady));
        assert!(base.opening_flows().iter().all(steady));
        assert!(base.fluxes().0[10..45].iter().all(steady));
        assert!(base.u()[21..30].iter().all(steady));
        assert_eq!(base.u()[20], 0.0);
    }
}

/// The jet of a sheet of 1e-10 m at Froude 40000 keeps the speed of the sheet.
#[test]
fn a_thin_torrent_keeps_its_speed() {
    let speed = 4e4 * (G * 1e-10_f64).sqrt();
    let mut base = Base::with_openings(
        setup(4, 1, 1.0, vec![0.0; 4], 0.0, WALLS),
        vec![1e-10; 4],
        Some(vec![0.0, speed, speed, speed, 0.0]),
        None,
        vec![full(0, [2, 0])],
        Some(vec![speed]),
    )
    .unwrap();
    base.step(1e-3).unwrap();
    // `second` still holds the start, whose face carries the jet.
    let start = &base.states[1].u;
    let jet = start[slot(base.frame.w, SPEEDS, 0, base.frame.cell(1, 0))];
    assert!((jet / speed - 1.0).abs() < 1e-12, "{}", jet / speed);
}

#[test]
fn mirrors_and_transposition_agree_around_openings() {
    let (nx, ny) = (9, 7);
    let mut noise = Noise(5);
    let bed = noise.list(nx * ny, 0.0, 0.8);
    let h = noise.list(nx * ny, 0.0, 1.6);
    let sides = [
        Side::Discharge {
            q: 0.8,
            speed: None,
            rate: 0.0,
        },
        Side::Level {
            eta: 1.2,
            speed: 0.4,
            rate: 0.0,
        },
        Side::Wall,
        Side::Free,
    ];
    let run = |nx, ny, bed, h, sides, list| {
        let setup = setup(nx, ny, 0.5, bed, 0.03, sides);
        let mut base = Base::with_openings(setup, h, None, None, list, None).unwrap();
        base.advance(3.0).unwrap();
        base
    };
    let same = |a: &[f64], b: &[f64]| {
        assert_eq!(a.len(), b.len());
        assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-12));
    };
    let base = run(nx, ny, bed.clone(), h.clone(), sides, mixed());
    assert!(largest(base.opening_speeds()) > 0.1);

    let mirror = |a: &[f64]| -> Vec<f64> {
        a.chunks(nx)
            .flat_map(|row| row.iter().rev().copied())
            .collect()
    };
    let list: Vec<Opening> = mixed()
        .into_iter()
        .map(|mut o| {
            o.cell[0] = nx - 1 + usize::from(o.axis == 0) - o.cell[0];
            o.direction[0] = -o.direction[0];
            o
        })
        .collect();
    let signs: Vec<f64> = (list.iter().zip(base.opening_speeds()))
        .map(|(o, u)| if o.axis == 0 { -u } else { *u })
        .collect();
    let turned = [sides[1], sides[0], sides[2], sides[3]];
    let image = run(nx, ny, mirror(&bed), mirror(&h), turned, list);
    same(image.h(), &mirror(base.h()));
    same(image.v(), &mirror(base.v()));
    same(image.opening_speeds(), &signs);

    let transpose = |a: &[f64], width: usize| -> Vec<f64> {
        (0..width)
            .flat_map(|i| a.iter().skip(i).step_by(width).copied())
            .collect()
    };
    let list = mixed()
        .into_iter()
        .map(|mut o| {
            o.axis = 1 - o.axis;
            o.cell.reverse();
            o.direction.reverse();
            o
        })
        .collect();
    let turned = [sides[2], sides[3], sides[0], sides[1]];
    let image = run(ny, nx, transpose(&bed, nx), transpose(&h, nx), turned, list);
    same(image.h(), &transpose(base.h(), nx));
    same(image.v(), &transpose(base.u(), nx + 1));
    same(image.opening_speeds(), base.opening_speeds());
}

/// Water entering a dry cell shortens the step: it must start again from the same opening.
#[test]
fn a_step_taken_again_equals_a_direct_one() {
    let start = || {
        let setup = setup(2, 1, 1.0, vec![0.0; 2], 0.0, WALLS);
        let list = vec![full(0, [1, 0])];
        Base::with_openings(setup, vec![1.0, 0.0], None, None, list, Some(vec![0.05])).unwrap()
    };
    let (mut first, mut second) = (start(), start());
    let info = first.step(1e3).unwrap();
    assert!(info.redone > 0);
    assert_eq!(second.step(info.dt).unwrap().redone, 0);
    assert_eq!(first.h(), second.h());
    assert_eq!(first.opening_speeds(), second.opening_speeds());
    assert_eq!(first.opening_flows(), second.opening_flows());
    assert!(first.h()[1] > 0.0);
}

#[test]
fn water_is_conserved_through_openings_whatever_the_threads() {
    let mut noise = Noise(11);
    for _ in 0..12 {
        let bed = noise.list(63, 0.0, 1.0);
        let h: Vec<f64> = (noise.list(63, -1.0, 2.0).iter())
            .map(|h| h.max(0.0))
            .collect();
        let water: f64 = h.iter().sum();
        let run = |threads| {
            let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build();
            let setup = setup(9, 7, 1.0, bed.clone(), 0.03, WALLS);
            let mut base =
                Base::with_openings(setup, h.clone(), None, None, mixed(), None).unwrap();
            pool.unwrap().install(|| base.advance(20.0)).unwrap();
            base
        };
        let base = run(1);
        assert!((base.h().iter().sum::<f64>() - water).abs() < 1e-11 * water);
        assert!(base.h().iter().all(|h| *h >= 0.0));
        let other = run(5);
        assert_eq!(
            (base.h(), base.u(), base.v(), base.opening_speeds()),
            (other.h(), other.u(), other.v(), other.opening_speeds())
        );
    }
}

#[test]
fn invalid_openings_are_refused() {
    let refused = |list: Vec<Opening>, speeds, reason: &str| {
        let setup = setup(4, 3, 1.0, vec![0.0; 12], 0.0, WALLS);
        let base = Base::with_openings(setup, vec![1.0; 12], None, None, list, speeds);
        let error = base.err().expect(reason);
        assert!(error.contains(reason), "{error}");
    };
    let one = full(0, [1, 1]);
    refused(vec![full(0, [0, 1])], None, "between two cells");
    refused(vec![full(0, [4, 1])], None, "between two cells");
    refused(vec![full(1, [1, 0])], None, "between two cells");
    refused(vec![Opening { axis: 2, ..one }], None, "axis");
    for direction in [[1.0, 0.1], [0.0, 0.0], [f64::NAN, 0.0]] {
        refused(vec![Opening { direction, ..one }], None, "unit vector");
    }
    for coefficient in [0.0, -1.0, 1.6, f64::NAN] {
        refused(vec![Opening { coefficient, ..one }], None, "coefficient");
    }
    for bottom in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        refused(vec![Opening { bottom, ..one }], None, "bottom");
    }
    refused(
        vec![Opening {
            top: f64::NAN,
            ..one
        }],
        None,
        "top",
    );
    refused(vec![one, one], None, "overlap");
    let strong = |cell| Opening {
        coefficient: 1.2,
        ..full(0, cell)
    };
    refused(vec![strong([2, 1]), strong([1, 1])], None, "successive");
    refused(vec![one], Some(vec![f64::NAN]), "finite speed");
    refused(vec![one], Some(vec![]), "finite speed");
}

/// Without an opening nothing passes, whatever the heights that leave it closed.
#[test]
fn closed_openings_are_walls() {
    for (top, direction) in [(0.0, [1.0, 0.0]), (2.0, [0.0, 1.0])] {
        let list = vec![Opening {
            bottom: -1.0,
            top,
            direction,
            ..full(0, [1, 0])
        }];
        let setup = setup(2, 1, 1.0, vec![0.0; 2], 0.0, WALLS);
        let speeds = Some(vec![1.0]);
        let mut base =
            Base::with_openings(setup, vec![1.0, 0.2], None, None, list, speeds).unwrap();
        base.step(0.1).unwrap();
        assert_eq!(
            (base.h(), base.opening_speeds()),
            (&[1.0, 0.2][..], &[0.0][..])
        );
    }
}

/// A sill that spills by less than the rounding of its altitude still spills.
#[test]
fn altitude_changes_nothing() {
    let film = 1e-14;
    // Water just above a sill of 1 m, then a uniform sheet over the bed itself.
    for (offset, h) in [(1.0, [1.0 + film, 0.0, 0.0]), (0.0, [film; 3])] {
        let run = |altitude: f64| {
            let list = [1, 2].map(|i| Opening {
                bottom: altitude + offset,
                ..full(0, [i, 0])
            });
            let setup = setup(3, 1, 1.0, vec![altitude; 3], 0.0, WALLS);
            let speeds = Some(vec![1.0; 2]);
            let list = list.to_vec();
            let mut base =
                Base::with_openings(setup, h.to_vec(), None, None, list, speeds).unwrap();
            for _ in 0..5 {
                base.step(0.1).unwrap();
            }
            base
        };
        let (low, high) = (run(0.0), run(1000.0));
        assert!(low.h()[1] != h[1]);
        assert_eq!(low.h(), high.h());
        assert_eq!(low.opening_speeds(), high.opening_speeds());
        assert_eq!(low.opening_flows(), high.opening_flows());
    }
}

/// The discharge along the jet may overflow where its share through the face does not.
#[test]
fn published_flows_are_finite_or_the_step_is_refused() {
    let start = |direction, u| {
        let list = vec![Opening {
            direction,
            ..full(0, [1, 0])
        }];
        let setup = setup(2, 1, 1.0, vec![0.0; 2], 0.0, WALLS);
        Base::with_openings(setup, vec![1.0; 2], None, None, list, Some(vec![u])).unwrap()
    };
    let mut base = start([1e-310, 1.0], 4e307);
    base.step(1e-310).unwrap();
    let (flow, flux) = (base.opening_flows()[0], base.fluxes().0[1]);
    assert!(flow > 0.0 && (flow / flux - 1.0).abs() < 1e-12, "{flow}");

    // Here the mean discharge of the face itself overflows.
    let mut base = start([1.0, 0.0], 4e307);
    assert!(base.step(1e-310).is_err());
    assert_eq!(
        (base.h(), base.opening_speeds()),
        (&[1.0; 2][..], &[4e307][..])
    );
    assert_eq!(
        (base.opening_flows(), base.fluxes().0),
        (&[0.0][..], &[0.0; 3][..])
    );
}

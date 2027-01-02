//! Still water, jets and changing conditions at the sides of rivers.

use hydroflow_engine::solver2d::BoundaryBalance;
use hydroflow_model::hydraulic::{
    Boundary, HydraulicStudy, Interpolation, Manning, Roughness, Sample, Scheme, Signal, Stop,
};

use super::support::*;

struct Random(u64);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() * n as f64) as usize
    }
}

/// A lake at 1 m over random ground up to `tall`, with a ripple of 1e-9 m. Its
/// west and east sides mix levels at 1 m, idle rivers and walls.
fn lake(seed: u64, tall: f64) -> HydraulicStudy {
    let mut r = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let (nx, ny) = (4 + r.below(8), 1 + r.below(6));
    let ground: Vec<_> = (0..nx * ny).map(|_| tall * r.next()).collect();
    let size = [1.0, 10.0][r.below(2)];
    let mut s = dry((nx, ny), [size, size], |i, j| ground[j * nx + i], 1.0);
    for (h, &z) in s.h.iter_mut().zip(&ground) {
        let ripple = 1e-9 * (r.next() - 0.5);
        *h = if z < 1.0 {
            (1.0 - z + ripple).max(0.0)
        } else {
            0.0
        };
    }
    let mut side = || {
        let one = r.below(ny + 1);
        let two = one + r.below(ny + 1 - one);
        let idle = river(Signal::Constant(0.0));
        let mut parts = vec![(one, level(1.0)), (two, idle), (ny, Boundary::Wall)];
        let mut last = 0;
        parts.retain(|(end, _)| std::mem::replace(&mut last, *end) < *end);
        split(&parts)
    };
    let (west, east) = (side(), side());
    sides(&mut s, west, east);
    s
}

fn stays(s: &HydraulicStudy, seed: u64) {
    let last = end(s);
    for (c, &z) in s.bed.iter().enumerate() {
        if z < 1.0 {
            let moved = (last.h[c] + z - 1.0).abs();
            let flow = last.qx[c].abs().max(last.qy[c].abs());
            assert!(
                moved.max(flow) < 1e-7,
                "seed {seed} cell {c}: {moved} {flow}"
            );
        }
    }
}

#[test]
fn a_rippled_lake_stays_at_rest_beside_every_condition() {
    // The later lakes once grew from their ripple, at either order.
    for seed in (1..12).chain([24, 43, 99, 100, 134, 154]) {
        for scheme in [first(), second(), enriched()] {
            let mut s = lake(seed, 0.6);
            s.stop = Stop::Steps(3000);
            s.scheme = scheme.clone();
            stays(&s, seed);
            // Islands, dry banks and films. The first order moves such lakes
            // between plain walls already.
            if scheme.is_some() {
                let mut s = lake(seed, 1.3);
                s.stop = Stop::Steps(3000);
                s.scheme = scheme;
                stays(&s, seed);
            }
        }
    }
}

#[test]
fn an_idle_river_is_a_wall_and_a_low_level_drains_only_its_bank() {
    for scheme in [first(), second()] {
        // The film on the bank falls outside. The lake behind the crest stays.
        let bed = |i, _| [0.0, 0.2, 1.5, 1.2][i];
        let mut s = dry((4, 1), [5.0, 5.0], bed, 2000.0);
        s.scheme = scheme;
        s.h = vec![1.0, 0.8, 0.0, 0.05];
        sides(&mut s, river(Signal::Constant(0.0)), level(0.5));
        let last = end(&s);
        assert!((last.h[0] - 1.0).abs() < 1e-9 && (last.h[1] - 0.8).abs() < 1e-9);
        assert!(last.h[3] < 1e-3, "{}", last.h[3]);
        assert_eq!(last.balance.inflow_m3, 0.0);
        assert_eq!(last.balance.first_loose_level_s, Some(0.0));

        // With no river and no level the same water sees a wall, bit for bit.
        s.stop = Stop::Steps(200);
        s.scheme = None;
        s.qx = vec![0.3, -0.1, 0.0, 0.0];
        sides(
            &mut s,
            river(Signal::Constant(0.0)),
            river(Signal::Constant(0.0)),
        );
        let idle = run(&s, None, 1);
        s.boundaries = None;
        assert_eq!(idle, run(&s, None, 1));
    }
}

/// A jet from the west crosses a pool towards a prescribed level.
fn jet(outlet: Boundary, scheme: Option<Scheme>) -> HydraulicStudy {
    let (nx, ny) = (30, 15);
    let mut s = dry((nx, ny), [2.0, 2.0], |_, _| 0.0, 300.0);
    s.h = vec![0.5; nx * ny];
    s.manning = rough(0.01);
    s.scheme = scheme;
    let burst = [(0.0, 0.0), (5.0, 90.0), (30.0, 90.0), (35.0, 0.0)];
    let west = split(&[
        (5, Boundary::Wall),
        (10, river(series(&burst))),
        (15, Boundary::Wall),
    ]);
    sides(&mut s, west, outlet);
    s
}

#[test]
fn a_jet_crosses_a_level_side_and_the_balance_tells_when() {
    let strict = Boundary::Level {
        stage_m: Signal::Constant(0.5),
        tangent_m_s: Signal::Constant(0.0),
    };
    let refused = try_run(&jet(strict, second())).unwrap_err();
    assert!(refused.contains("requires subcritical flow"), "{refused}");
    assert!(refused.contains("Use river_level"), "{refused}");
    for scheme in [second(), enriched()] {
        let s = jet(level(0.5), scheme);
        let states = run(&s, None, 1);
        // The jet runs out supercritical somewhere along the side.
        let fast = |state: &hydroflow_engine::solver2d::Restart| {
            (0..15).any(|j| {
                let c = j * 30 + 29;
                state.qx[c] > state.h[c] * (G * state.h[c]).sqrt()
            })
        };
        let first = states.iter().position(fast).unwrap();
        let time = states.last().unwrap().balance.first_loose_level_s.unwrap();
        // The balance also sees a level drowned by critical outflow just before.
        assert!(time <= states[first].time && time > 1.0, "{time}");
        let BoundaryBalance {
            inflow_m3,
            outflow_m3,
            ..
        } = states.last().unwrap().balance;
        // The river alone brings 30 s times 90 m³/s.
        assert!(inflow_m3 >= 2700.0 * (1.0 - 1e-12), "{inflow_m3}");
        let last = states.last().unwrap();
        let gap = volume(&s, last) - volume(&s, &states[0]) - inflow_m3 + outflow_m3;
        assert!(gap.abs() < 1e-12 * inflow_m3, "{gap}");
        // The pool still sloshes over its quarter wave of 108 s, with little
        // friction to stop it. Its side obeys the level again.
        for j in 0..15 {
            let h = last.h[j * 30 + 29];
            assert!((h - 0.5).abs() < 0.05, "{h}");
        }
    }
}

#[test]
fn a_river_let_in_by_its_level_keeps_uniform_flow() {
    // Manning flow of 1 m on a slope of 1/1000 with n = 0.03.
    let (slope, n) = (0.001_f64, 0.03);
    let q = slope.sqrt() / n;
    for scheme in [first(), second()] {
        let bed = |i, _| 0.01 * (30 - i) as f64;
        let mut s = dry((30, 1), [10.0, 1.0], bed, 3000.0);
        s.h.fill(1.0);
        s.qx.fill(q);
        s.manning = rough(n);
        s.scheme = scheme;
        sides(&mut s, level(1.3), normal(slope));
        let last = end(&s);
        for (h, qx) in last.h.iter().zip(&last.qx) {
            assert!(
                (h - 1.0).abs() < 1e-9 && (qx / q - 1.0).abs() < 1e-9,
                "{h} {qx}"
            );
        }
    }
}

#[test]
fn disturbed_uniform_flow_returns_to_its_depth_beside_each_outlet() {
    for [h, slope, n, d] in [[0.02, 0.005, 0.03, 40.0], [1.0, 0.002, 0.03, 5.0]] {
        let q = f64::powf(h, 5.0 / 3.0) * f64::sqrt(slope) / n;
        for (scheme, east) in [
            (first(), true),
            (first(), false),
            (second(), true),
            (second(), false),
        ] {
            for free in [true, false] {
                let bed = |i, _| slope * d * if east { 23 - i } else { i } as f64;
                let mut s = dry((24, 1), [d, 1.0], bed, 8000.0);
                for i in 0..24 {
                    s.h[i] = h * (1.0 + 0.1 * (1.7 * i as f64).sin());
                    s.qx[i] = if east { q } else { -q };
                }
                s.manning = rough(n);
                s.scheme = scheme.clone();
                let inlet = river(Signal::Constant(q));
                let outlet = if free { normal(slope) } else { level(h) };
                if east {
                    sides(&mut s, inlet, outlet);
                } else {
                    sides(&mut s, outlet, inlet);
                }
                for depth in end(&s).h {
                    let error = (depth / h - 1.0).abs();
                    assert!(error < 1e-6, "{error} for {h} {scheme:?} {east} {free}");
                }
            }
        }
    }
}

/// A damp slope above a shallow river. The first order once drew a lasting current of
/// 1.8 m/s and 6,780 m3 from it.
#[test]
fn a_damp_slope_draws_no_water_from_a_river() {
    let mut s = dry((6, 1), [10.0, 10.0], |i, _| 0.5 * (5 - i) as f64, 2e4);
    s.h = vec![1e-4; 6];
    s.h[5] = 0.1;
    let stage_m = Signal::Constant(0.1);
    sides(&mut s, Boundary::Wall, Boundary::RiverLevel { stage_m });
    s.manning = Some(Manning {
        default: Roughness {
            n: 0.01,
            source: "Smooth channel".into(),
        },
        zones: vec![],
        zone_ids: vec![],
    });
    for scheme in [first(), second()] {
        s.scheme = scheme;
        let states = run(&s, None, 1);
        assert!(states.last().unwrap().balance.inflow_m3 < 0.1);
        for state in &states {
            assert!((0..6).all(|i| state.qx[i].abs() <= 0.1 * state.h[i]));
        }
    }
}

/// Rivers that rise for a few minutes once set off waves that steep banks and long
/// steps kept alive. They drew in 4,800 and 30,000 m3. A bank of 20 cm that only stopped
/// the water that comes drew in 12,900 m3.
#[test]
fn waves_below_a_steep_bank_die_out() {
    let high = [5.2, 4.2, 3.2, 2.2, 1.2, 0.2, 0.0];
    for (bed, width, film, level, up, time) in [
        (&high[..], 10.0, 0.0, 0.75, 0.8, 300.0),
        (&high[..], 10.0, 1e-4, 0.75, 0.8, 300.0),
        (&[1.0, 0.05, 0.0][..], 40.0, 1e-4, 0.5, 0.525, 150.0),
        (
            &[0.7, 0.2, 0.1, 0.02, 0.0][..],
            10.0,
            1e-3,
            0.5,
            0.505,
            150.0,
        ),
    ] {
        let mut s = dry((bed.len(), 1), [10.0, width], |i, _| bed[i], 2e4);
        s.h = bed.iter().map(|z| (level - z).max(film)).collect();
        let samples = [(0.0, level), (time, up), (2.0 * time, level)]
            .map(|(time_s, value)| Sample { time_s, value })
            .to_vec();
        let stage_m = Signal::Series {
            interpolation: Interpolation::Linear,
            samples,
        };
        sides(&mut s, Boundary::Wall, Boundary::RiverLevel { stage_m });
        s.manning = Some(Manning {
            default: Roughness {
                n: 0.01,
                source: "Smooth channel".into(),
            },
            zones: vec![],
            zone_ids: vec![],
        });
        s.scheme = first();
        let balance = run(&s, None, 1).last().unwrap().balance;
        assert!(balance.inflow_m3 < 30.0, "{}", balance.inflow_m3);
    }
}

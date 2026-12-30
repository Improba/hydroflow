use hydroflow_model::hydraulic::{HydraulicStudy, Manning, Roughness, Stop};

use super::{Cell, Real, basin, solve, unit_depth};
use crate::solver2d::friction::damp;

#[test]
fn both_components_satisfy_the_implicit_momentum_balance() {
    // Work backwards from the integer triple (3,-4,5). With h = 8,
    // dt g n² = 128 gives a = 1 and the input vector is six times larger.
    let before = Cell {
        h: 8.0,
        qx: 18.0,
        qy: -24.0,
    };
    let (x, y) = damp(before, 4.0, 8.0, 2.0);
    assert_eq!((x, y), (3.0, -4.0));
    let norm = (x * x + y * y).sqrt();
    assert_eq!(x + norm * x - before.qx, 0.0);
    assert_eq!(y + norm * y - before.qy, 0.0);
}

#[test]
fn thin_sheet_slows_without_reversing_in_either_direction() {
    for (qx, qy) in [(3e-6, -4e-6), (-4e-6, 3e-6)] {
        let mut cell = Cell {
            h: (1e-6 as Real).next_up(),
            qx,
            qy,
        };
        for _ in 0..64 {
            let (x, y) = damp(cell, 1.0, 9.81, 0.04);
            assert!(x.abs() < cell.qx.abs() && y.abs() < cell.qy.abs());
            assert!(x * qx > 0.0 && y * qy > 0.0);
            cell.qx = x;
            cell.qy = y;
        }
    }
}

#[test]
fn extreme_depths_retain_a_representable_implicit_root() {
    // q° = h, n = h^(2/3), dt g = 2. Then q + 2 q²/h = h,
    // so q = h/2 even when h^(7/3) is outside the binary64 range.
    for power in [-200, 200] {
        let h = libm::scalbn(1.0, 3 * power);
        let n = libm::scalbn(1.0, 2 * power);
        let cell = Cell { h, qx: 0.0, qy: -h };
        assert_eq!(damp(cell, 2.0, 1.0, n), (0.0, -h / 2.0));
    }
}

#[test]
fn an_unrepresentable_factor_or_norm_does_not_erase_the_discharge() {
    // With q° = n = 2^800 and a = 2^1600, the rounded root is 2^-400.
    // The leading correction is smaller than 1/a.
    let n = libm::scalbn(1.0, 800);
    let (x, _) = damp(unit_depth(n, 0.0), 1.0, 1.0, n);
    assert_eq!(x, libm::scalbn(1.0, -400));
    let (x, y) = damp(unit_depth(Real::MAX, Real::MIN), 1.0, 1.0, 1.0);
    assert!(x.is_finite() && x > 0.0);
    assert_eq!(x, -y);
}

fn roughness(n: Real) -> Roughness {
    Roughness {
        n,
        source: "Analytical engine test".into(),
    }
}

#[test]
fn uniform_friction_balances_the_slope_in_the_interior() {
    // At depth 1 with n = 1/4 and unit discharge, the equilibrium
    // downslope gradient is 1/16. Only the end cells see the walls.
    let mut study = basin(3, 1);
    study.bed = vec![0.0625, 0.0, -0.0625];
    study.qx.fill(1.0);
    study.stop = Stop::Time(0.125);
    study.manning = Some(Manning {
        default: roughness(0.25),
        zones: vec![],
        zone_ids: vec![],
    });
    solve(&study, |_, _, h, qx, qy| {
        assert_eq!((h[1], qx[1], qy[1]), (1.0, 1.0, 0.0));
        Ok(())
    })
    .unwrap();
}

#[test]
fn zones_use_the_newly_wetted_depth_and_obey_the_dry_cutoff() {
    // Two identical rows. At the wet front the mass and normal momentum
    // fluxes both equal 1, versus 0 and 2 at the upstream wall.
    let mut study = basin(3, 2);
    let dt: Real = 0.125;
    study.stop = Stop::Time(dt);
    study.h = vec![1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    study.manning = Some(Manning {
        default: roughness(0.5),
        zones: vec![roughness(0.0), roughness(1.5)],
        zone_ids: vec![1, 0, 2, 2, 1, 0],
    });
    for cutoff in [dt.next_down(), dt, dt.next_up()] {
        study.dry_depth = cutoff;
        solve(&study, |step, t, h, qx, qy| {
            if step == 1 {
                assert_eq!(t, dt);
                assert_eq!(h, [1.0 - dt, dt, 0.0, 1.0 - dt, dt, 0.0]);
                assert_eq!(qy, [0.0; 6]);
                assert_eq!(qx[0], dt);
                assert!(qx[3] > 0.0 && qx[3] < dt);
                assert_eq!((qx[2], qx[5]), (0.0, 0.0));
                if cutoff < dt {
                    // h = 1/8 and n = 1/2 give q + 16 q² = 1/8.
                    assert_eq!(qx[1], 1.0 / 16.0);
                    assert_eq!(qx[4], dt);
                } else {
                    assert_eq!((qx[1].to_bits(), qx[4].to_bits()), (0, 0));
                }
            }
            Ok(())
        })
        .unwrap();
    }
}

#[test]
fn explicit_zero_and_absent_friction_match_bit_for_bit() {
    let mut study = basin(3, 1);
    study.stop = Stop::Steps(8);
    study.h = vec![0.0, 0.25, 1.0];
    study.qx[1] = -0.5;
    study.qy[2] = 0.75;
    let trace = |study: &HydraulicStudy| {
        let mut bits = Vec::new();
        solve(study, |_, t, h, qx, qy| {
            bits.push(t.to_bits());
            bits.extend(h.iter().chain(qx).chain(qy).map(|v| v.to_bits()));
            Ok(())
        })
        .unwrap();
        bits
    };
    let expected = trace(&study);
    study.manning = Some(Manning {
        default: roughness(0.0),
        zones: vec![],
        zone_ids: vec![],
    });
    assert_eq!(trace(&study), expected);
}

#[test]
fn parallel_damping_matches_scaled_reference_across_exponents() {
    use crate::solver2d::friction::{parallel_update, update};

    let check = |cell: Cell, dt, g, n| {
        let bits = |(x, y): (Real, Real)| [x.to_bits(), y.to_bits()];
        assert_eq!(
            bits(parallel_update(cell, dt, g, n)),
            bits(update(cell, dt, g, n)),
            "{cell:?} dt={dt} g={g} n={n}"
        );
    };
    let lo = libm::scalbn(1.0, -96);
    let hi = libm::scalbn(1.0, 96);
    let tiny = Real::from_bits(1);
    // Include both proof limits and the first out-of-range values. A
    // secondary component can still be subnormal or signed zero anywhere.
    for a in [
        tiny,
        lo.next_down(),
        lo,
        lo.next_up(),
        hi.next_down(),
        hi,
        Real::MAX,
    ] {
        for h in [lo, 1.0, hi.next_down()] {
            for q in [-0.0, 0.0, -tiny, 3.0 * tiny, Real::MIN_POSITIVE, -a] {
                check(Cell { h, qx: a, qy: q }, a, a, a);
                check(Cell { h, qx: q, qy: -a }, h, a, h);
                check(
                    Cell {
                        h: a,
                        qx: q,
                        qy: -h,
                    },
                    0.25,
                    9.81,
                    a,
                );
            }
        }
        check(
            Cell {
                h: a,
                qx: -0.0,
                qy: 0.0,
            },
            1.0,
            1.0,
            0.25,
        );
        check(
            Cell {
                h: a,
                qx: -0.0,
                qy: a,
            },
            1.0,
            1.0,
            0.0,
        );
    }
    // Vary all significands independently. Exercise normal and extreme
    // secondary discharges and both signs of the reference scale exponent.
    let mut seed = 0xbd71_5eff_9da9_473b_u64;
    let mut sample = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let exponent = (seed >> 52) % 192 + 1023 - 96;
        Real::from_bits((exponent << 52) | (seed & ((1 << 52) - 1)))
    };
    for _ in 0..32768 {
        let cell = Cell {
            h: sample(),
            qx: sample(),
            qy: -sample(),
        };
        check(cell, sample(), sample(), sample());
    }
}

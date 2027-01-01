//! Passages whose results come from `reference.rs`, an independent program of
//! the specification, and from hand calculation; never from the engine's own
//! discharges. Every limit below was fixed before the first run.

use hydroflow_engine::base::Side;

use crate::law;
use crate::reference::Reference;
use crate::scene::{G, Gate, Run, Scene, worst};

/// Engine against reference over at most ten steps: both do the same few sums
/// on values of order one, so only rounding may differ.
const FEW_STEPS: f64 = 1e-12;
/// Over hundreds of steps across thresholds: the image limit of O9 and O17.
const MANY_STEPS: f64 = 1e-10;

/// Largest gap on h, u, v, U and the opening discharges.
pub fn gap(run: &Run, reference: &Reference) -> f64 {
    let s = &reference.state;
    let pairs: [(&[f64], &[f64]); 5] = [
        (run.base.h(), &s.h),
        (run.base.u(), &s.w[0]),
        (run.base.v(), &s.w[1]),
        (run.base.opening_speeds(), &s.speeds),
        (run.base.opening_flows(), &reference.flows),
    ];
    let mut out = 0.0;
    for (a, b) in pairs {
        assert_eq!(a.len(), b.len(), "field sizes differ");
        for (x, y) in a.iter().zip(b) {
            out = worst(out, (x - y).abs());
        }
    }
    out
}

/// Both programs take `steps` steps of `dt`; `watch` sees the reference after each.
pub fn follow(
    run: &mut Run,
    reference: &mut Reference,
    dt: f64,
    steps: usize,
    limit: f64,
    mut watch: impl FnMut(&Reference),
) -> f64 {
    let mut largest = 0.0;
    for step in 1..=steps {
        let info = run.step(dt);
        assert!(
            info.dt == dt && info.redone == 0,
            "{} step {step}: dt {dt} not taken as asked",
            run.name
        );
        reference.step(dt);
        let off = gap(run, reference);
        assert!(
            off <= limit,
            "{} step {step}: {off:e} from the reference",
            run.name
        );
        largest = worst(largest, off);
        watch(reference);
    }
    largest
}

/// Under a deck water goes east, over it water goes west. At rest around, the
/// jets are the speeds themselves, 1 and 0.5 m/s, for discharges of 1 and
/// 0.5 m2/s: the face carries (1 x 1 - 0.5 x 0.5) / 1.5 = 0.5 m/s.
#[test]
fn passage_opposite_jets() {
    let mut scene = Scene::channel(1.0, vec![0.0; 4], vec![1.0; 4]);
    let low = Gate {
        top: 0.3,
        ..Gate::new(0, 2, 0, 0.0)
    };
    scene.gate(low, 1.0);
    scene.gate(Gate::new(0, 2, 0, 0.6), -0.5);
    let rest = |h: f64| law::Side {
        h,
        eta: h,
        approach: 0.0,
    };
    let w = [
        law::jet(0.0, 0.3, 1.0, rest(1.0), rest(1.0), 1.0),
        law::jet(0.6, f64::INFINITY, 1.0, rest(1.0), rest(1.0), -0.5),
    ];
    let jet = (1.0 * w[0] - 0.5 * w[1]) / 1.5;
    assert!((jet - 0.5).abs() < 1e-15, "hand value of the jet: {jet}");
    let mut run = scene.start("opposite jets");
    let mut reference = Reference::new(&scene, None);
    let off = follow(&mut run, &mut reference, 0.02, 10, FEW_STEPS, |_| {});
    let flows = run.base.opening_flows();
    println!(
        "opposite jets: flows {:.6}, {:.6} m2/s, gap {off:.2e}",
        flows[0], flows[1]
    );
    assert!(
        flows[0] > 0.0 && flows[1] < 0.0,
        "the jets are not opposite"
    );
}

/// Part 5: an opening with no projection on its face is left out and keeps
/// U = 0, whatever speed it was given; the one above it acts as if alone.
#[test]
fn passage_zero_projection() {
    let mut alone = Scene::channel(1.0, vec![0.0; 4], vec![1.2, 1.1, 0.9, 0.8]);
    let mut both = alone.clone();
    let across = Gate {
        top: 0.3,
        dir: [0.0, 1.0],
        ..Gate::new(0, 2, 0, 0.0)
    };
    let upper = Gate::new(0, 2, 0, 0.5);
    both.gate(across, 0.7);
    both.gate(upper, 0.5);
    alone.gate(upper, 0.5);
    let mut two = both.start("zero projection");
    let mut one = alone.start("zero projection, alone");
    let mut off = 0.0;
    for _ in 0..10 {
        two.step(0.02);
        one.step(0.02);
        let (speeds, flows) = (two.base.opening_speeds(), two.base.opening_flows());
        assert!(
            speeds[0] == 0.0 && flows[0] == 0.0,
            "it moves: U {}",
            speeds[0]
        );
        let pairs = [
            (two.base.h(), one.base.h()),
            (two.base.u(), one.base.u()),
            (&speeds[1..], one.base.opening_speeds()),
            (&flows[1..], one.base.opening_flows()),
        ];
        for (a, b) in pairs {
            for (x, y) in a.iter().zip(b) {
                off = worst(off, (x - y).abs());
            }
        }
    }
    let mut reference = Reference::new(&alone, None);
    let mut again = alone.start("zero projection, against the reference");
    let from = follow(&mut again, &mut reference, 0.02, 10, FEW_STEPS, |_| {});
    println!("zero projection: gap to the opening alone {off:.2e}, to the reference {from:.2e}");
    assert!(
        off <= FEW_STEPS,
        "zero projection changes the other by {off:e}"
    );
}

/// Part 2: behind an entry the approach is q / h = 2 m/s bounded by the given
/// 1.5 m/s, not by (g q)^(1/3) = 2.70. Then a = 1.5^2 / 2 and U = 1.5 is the
/// equilibrium of the first pass.
#[test]
fn passage_entry_speed() {
    let side = |approach: f64| law::Side {
        h: 1.0,
        eta: 1.0,
        approach,
    };
    let after = |approach| {
        law::pass_speed(
            0.0,
            f64::INFINITY,
            1.0,
            side(approach),
            side(0.0),
            1.5,
            0.02,
        )
    };
    assert!((after(1.5) - 1.5).abs() < 1e-15 && after(2.0) > 1.5);
    let mut scene = Scene::channel(1.0, vec![0.0; 3], vec![1.0; 3]);
    scene.sides[0] = Side::Discharge {
        q: 2.0,
        speed: Some(1.5),
        rate: 0.0,
    };
    scene.gate(Gate::new(0, 1, 0, 0.0), 1.5);
    let mut run = scene.start("entry speed");
    let mut reference = Reference::new(&scene, Some((2.0, 1.5)));
    let off = follow(&mut run, &mut reference, 0.02, 10, FEW_STEPS, |_| {});
    println!(
        "entry speed: U {:.9} after 10 steps, gap {off:.2e}",
        run.base.opening_speeds()[0]
    );
}

/// A line turning twice in a 4 x 4 basin, jets at 45 degrees: the ordinary faces
/// beside its corners receive the jet across. The reference without that term
/// differs by far more than the limit, so the trial sees it.
#[test]
fn passage_staircase_corner() {
    let h = (0..16).map(|k| 1.0 + 0.01 * ((k * 7) % 5) as f64).collect();
    let mut scene = Scene::new(4, 4, 1.0, vec![0.0; 16], h);
    let beyond = |i: usize, j: usize| i + j >= 3;
    let diagonal = [std::f64::consts::FRAC_1_SQRT_2; 2];
    for axis in 0..2 {
        for j in axis..4 {
            for i in (1 - axis)..4 {
                if beyond(i, j) != beyond(i - (1 - axis), j - axis) {
                    let gate = Gate {
                        dir: diagonal,
                        ..Gate::new(axis, i, j, 0.0)
                    };
                    scene.gate(gate, 1.0);
                }
            }
        }
    }
    for k in 0..scene.u.len() {
        scene.u[k] = if k % 5 == 0 || k % 5 == 4 { 0.0 } else { 0.3 };
    }
    for k in 4..16 {
        scene.v[k] = 0.2;
    }
    for g in &scene.gates {
        let face = g.face(4);
        if g.axis == 0 {
            scene.u[face] = 0.0;
        } else {
            scene.v[face] = 0.0;
        }
    }
    let mut run = scene.start("staircase corner");
    let mut reference = Reference::new(&scene, None);
    let off = follow(&mut run, &mut reference, 0.02, 10, FEW_STEPS, |_| {});
    let mut without = Reference::new(&scene, None);
    without.no_transverse_jet = true;
    (0..10).for_each(|_| without.step(0.02));
    let seen = gap(&run, &without);
    println!("staircase corner: gap {off:.2e}; without the jet across it would be {seen:.2e}");
    assert!(
        seen > 1e3 * FEW_STEPS,
        "the trial does not see the jet across"
    );
}

/// Approach Froude number squared of the cell before face `i`, as part 2 reads it.
fn froude(reference: &Reference, i: usize) -> f64 {
    let (h, u) = (&reference.state.h, &reference.state.w[0]);
    let depth = h[i - 1];
    if depth > 0.0 {
        u[i - 1].max(0.0).powi(2) / (G * depth)
    } else {
        0.0
    }
}

/// Ten cells, opening at face 5, 300 steps of 0.01 s. The approach must pass
/// the threshold U_L^2 = g h_L in the direction asked for.
fn crossing(name: &str, upward: bool) {
    let fast = 2.0 * G.sqrt();
    // Going up, the torrent of the entry runs over still water 0.1 m deep.
    let depth = if upward { 0.1 } else { 1.0 };
    let mut scene = Scene::channel(1.0, vec![0.0; 10], vec![depth; 10]);
    let entry = upward.then_some((fast, fast));
    if upward {
        scene.sides[0] = Side::Discharge {
            q: fast,
            speed: Some(fast),
            rate: 0.0,
        };
    } else {
        // A torrent running into the east wall: the bore goes back through the opening.
        scene.u[1..10].fill(fast);
    }
    scene.gate(Gate::new(0, 5, 0, 0.0), if upward { 0.0 } else { fast });
    let mut run = scene.start(name);
    let mut reference = Reference::new(&scene, entry);
    let first = froude(&reference, 5);
    let (mut below, mut above) = (first < 1.0, first > 1.0);
    let off = follow(&mut run, &mut reference, 0.01, 300, MANY_STEPS, |r| {
        let now = froude(r, 5);
        below |= now < 1.0;
        above |= now > 1.0;
    });
    let last = froude(&reference, 5);
    println!(
        "{name}: Froude^2 of the approach {first:.3} at the start, {last:.3} at the end, gap {off:.2e}"
    );
    assert!(below && above, "{name}: the threshold is not crossed");
    assert!((last > 1.0) == upward, "{name}: crossed the wrong way");
}

#[test]
fn passage_into_torrent() {
    crossing("into torrent", true);
}

#[test]
fn passage_out_of_torrent() {
    crossing("out of torrent", false);
}

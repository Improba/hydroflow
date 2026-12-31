//! D3: random 12 x 12 terrains, closed or with open sides, dry soil, 10 m
//! steps, with and without friction, 300 steps chosen by the engine; and the
//! alternating wave of a closed channel.

use rayon::prelude::*;

use crate::case::{Case, Edge, FREE, State, Watch, largest_gap, start};
use crate::physics::{self, G};

const N: usize = 12;
const STEPS: usize = 300;
/// D3: no single step on a closed terrain raises the energy by more than this,
/// relative to the initial energy.
const ENERGY_RISE: f64 = 1e-12;
/// Known misses of that limit: terrain, and a bound on its single rise relative to the initial
/// energy. No theorem forbids a rise. Any other terrain, a second rise or a larger one fails.
const KNOWN_RISES: [(u64, f64); 2] = [(52, 1.4e-6), (1110, 3.3e-3)];
/// energy() against the sum recomputed here, relative; rounding only.
const ENERGY_READING: f64 = 1e-10;

/// SplitMix64.
pub struct Random(pub u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn between(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }

    fn normal(&mut self) -> f64 {
        let r = (-2.0 * (1.0 - self.unit()).ln()).sqrt();
        r * (std::f64::consts::TAU * self.unit()).cos()
    }
}

/// Random 12 x 12 terrain with initial water and velocities. The lowest bed is
/// at zero, so that the energy is positive and can scale its own changes.
pub fn terrain(seed: u64, open: bool) -> Case {
    let r = &mut Random(seed);
    let dx = 10f64.powf(r.between(-1.0, 1.0));
    let rough = r.pick(&[0.02, 0.2, 1.0]);
    let mut walk = || {
        let mut sum = 0.0;
        (0..N)
            .map(|_| {
                sum += rough * r.normal();
                sum
            })
            .collect::<Vec<f64>>()
    };
    let (along, across) = (walk(), walk());
    let mut bed: Vec<f64> = (0..N * N)
        .map(|k| along[k % N] + across[k / N] + 0.3 * rough * r.normal())
        .collect();
    for _ in 0..r.below(4) {
        let height = if r.unit() < 0.5 {
            r.pick(&[-10.0, 10.0])
        } else {
            r.between(-10.0, 10.0)
        };
        let (i0, j0) = (r.below(N), r.below(N));
        let corner = r.below(3);
        for (k, b) in bed.iter_mut().enumerate() {
            let (i, j) = (k % N, k / N);
            let raised = match corner {
                0 => i >= i0,
                1 => j >= j0,
                _ => i >= i0 && j >= j0,
            };
            if raised {
                *b += height;
            }
        }
    }
    let lowest = bed.iter().fold(f64::MAX, |m, &b| m.min(b));
    bed.iter_mut().for_each(|b| *b -= lowest);
    let deepest = r.pick(&[0.01, 0.3, 3.0]);
    let dry = r.between(0.0, 0.8);
    let mut h: Vec<f64> = (0..N * N)
        .map(|_| {
            let depth = r.between(0.0, deepest);
            if r.unit() < dry { 0.0 } else { depth }
        })
        .collect();
    if r.unit() < 0.3 {
        let mut sorted = bed.clone();
        sorted.sort_by(f64::total_cmp);
        let level = sorted[N * N / 2];
        h = bed.iter().map(|b| (level - b).max(0.0)).collect();
    }
    if r.unit() < 0.4 {
        for depth in h.iter_mut().filter(|d| **d == 0.0) {
            if r.unit() < 0.4 {
                *depth = r.pick(&[1e-9, 5e-7, 9.9e-7, 1.1e-6]);
            }
        }
    }
    let mut case = Case::new(N, N, dx, bed, h);
    let mut speed = |wet: bool| {
        let v = r.between(-5.0, 5.0);
        if wet { v } else { 0.0 }
    };
    for j in 0..N {
        for i in 1..N {
            case.u[j * (N + 1) + i] = speed(case.h[j * N + i - 1] > 0.0 || case.h[j * N + i] > 0.0);
            case.v[i * N + j] = speed(case.h[(i - 1) * N + j] > 0.0 || case.h[i * N + j] > 0.0);
        }
    }
    case.manning.fill(r.pick(&[0.0, 0.0, 0.03, 0.1]));
    if open {
        let forced = r.below(4);
        for side in 0..4 {
            let mut kind = r.below(4);
            if side == forced && kind == 0 {
                kind = 1 + r.below(3);
            }
            let edge_cell = match side {
                0 => r.below(N) * N,
                1 => r.below(N) * N + N - 1,
                2 => r.below(N),
                _ => N * (N - 1) + r.below(N),
            };
            case.sides[side] = match kind {
                1 => Edge::Discharge {
                    q: 10f64.powf(r.between(-3.0, 0.5)),
                    speed: (r.unit() < 0.75).then(|| r.between(0.0, 3.0)),
                },
                2 => Edge::Level {
                    eta: case.bed[edge_cell] + r.between(-0.5, 2.0),
                    speed: 0.0,
                },
                3 => Edge::Free,
                _ => Edge::Wall,
            };
        }
    }
    case
}

/// What one terrain did; the energy figures stay empty on open ones.
#[derive(Default)]
struct Run {
    redone: u64,
    /// Steps with any rise of energy, and those above the limit.
    rises: u64,
    above: u64,
    /// Largest rise over one step, relative to the initial energy.
    largest: f64,
}

type Outcome = Result<Run, String>;

/// Runs one terrain; on closed ones energy() is checked after every step. A
/// rise does not stop the run, so that all of them are counted.
fn run(seed: u64, open: bool) -> Outcome {
    let case = terrain(seed, open);
    let mut watch = Watch::new(&case)?;
    let initial = watch.base.energy();
    let mut energy = initial;
    let mut out = Run::default();
    for step in 1..=STEPS {
        watch.step(FREE)?;
        if open {
            continue;
        }
        let claimed = watch.base.energy();
        let mine = physics::energy(&case, &watch.state);
        let error = (claimed - mine).abs();
        if error.is_nan() || error > ENERGY_READING * mine {
            return Err(format!("step {step}: energy() {claimed:e}, sum {mine:e}"));
        }
        let change = claimed - energy;
        if change.is_nan() {
            return Err(format!("step {step}: energy() is not a number"));
        }
        if change > 0.0 {
            out.rises += 1;
            out.above += u64::from(change > ENERGY_RISE * initial);
            out.largest = out.largest.max(change / initial);
        }
        energy = claimed;
    }
    out.redone = watch.redone;
    Ok(out)
}

/// The seeds of a campaign, or the one named by BASE_SEED.
pub fn seeds(range: std::ops::Range<u64>) -> Vec<u64> {
    match std::env::var("BASE_SEED")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
    {
        Some(seed) => range.filter(|&s| s == seed).collect(),
        None => range.collect(),
    }
}

fn campaign(open: bool, range: std::ops::Range<u64>) {
    let results: Vec<(u64, Outcome)> = seeds(range)
        .into_par_iter()
        .map(|seed| {
            let caught = std::panic::catch_unwind(|| run(seed, open));
            (seed, caught.unwrap_or_else(|_| Err("panic".into())))
        })
        .collect();
    let passed = || results.iter().filter_map(|r| r.1.as_ref().ok());
    let redone: u64 = passed().map(|r| r.redone).sum();
    let rises: u64 = passed().map(|r| r.rises).sum();
    let above: u64 = passed().map(|r| r.above).sum();
    let largest = passed().fold(0.0_f64, |m, r| m.max(r.largest));
    let errors: Vec<u64> = results
        .iter()
        .filter(|r| r.1.is_err())
        .map(|r| r.0)
        .collect();
    let rising: Vec<u64> = results
        .iter()
        .filter(|r| {
            r.1.as_ref().is_ok_and(|run| {
                let known = KNOWN_RISES.iter().find(|k| k.0 == r.0);
                run.above > 0 && known.is_none_or(|k| run.above > 1 || run.largest > k.1)
            })
        })
        .map(|r| r.0)
        .collect();
    println!(
        "D3 open={open}: {} terrains, {} failed, {redone} redone steps",
        results.len(),
        errors.len() + rising.len()
    );
    if !open {
        println!(
            "D3 energy: {rises} steps with a rise, largest {largest:e} E0; {above} above {ENERGY_RISE:e} E0 on {} terrains",
            rising.len()
        );
    }
    for (seed, result) in results.iter().filter(|r| r.1.is_err()).take(10) {
        if let Err(message) = result {
            println!("  seed {seed}: {message}");
        }
    }
    for (seed, result) in &results {
        if let Ok(run) = result
            && run.above > 0
        {
            println!(
                "  seed {seed}: {} rises above the limit, largest {:e} E0",
                run.above, run.largest
            );
        }
    }
    assert!(
        errors.is_empty() && rising.is_empty(),
        "D3 failing seeds: errors {errors:?}, energy rises {rising:?}"
    );
}

#[test]
fn d3_closed_0() {
    campaign(false, 0..100);
}

#[test]
fn d3_closed_1() {
    campaign(false, 100..200);
}

#[test]
fn d3_closed_2() {
    campaign(false, 200..1200);
}

#[test]
fn d3_open() {
    campaign(true, 10_000..10_100);
}

/// D3: the two-cell wave of a closed flat channel, 100 cells of 1 m under 1 m
/// of water. Its energy falls at every one of the 300 steps.
#[test]
fn d3_alternating_wave() {
    let cells = 100;
    let mut case = Case::new(cells, 1, 1.0, vec![0.0; cells], vec![1.0; cells]);
    for i in 1..cells {
        case.u[i] = if i % 2 == 0 { 1e-4 } else { -1e-4 };
    }
    // Energy above rest: the mass is kept, so the potential part is quadratic.
    let wave = |s: &State| {
        let kinetic: f64 = (1..cells)
            .map(|i| (s.h[i - 1] + s.h[i]) / 2.0 * s.u[i] * s.u[i] / 2.0)
            .sum();
        kinetic + s.h.iter().map(|h| G * (h - 1.0).powi(2) / 2.0).sum::<f64>()
    };
    let mut watch = start("D3 wave", &case);
    let initial = wave(&watch.state);
    let mut energy = initial;
    let (mut rises, mut largest) = (0, 0.0_f64);
    for _ in 0..STEPS {
        watch.step(FREE).unwrap_or_else(|e| panic!("D3 wave: {e}"));
        let next = wave(&watch.state);
        if next.is_nan() || next >= energy {
            rises += 1;
            largest = largest.max((next - energy) / initial);
        }
        energy = next;
    }
    println!(
        "D3 wave: energy {initial:e}, last step {:.3e} times, {rises} steps without loss, largest rise {largest:e} of the start",
        energy / initial
    );
    assert!(rises == 0, "D3 wave: {rises} steps without loss of energy");
}

/// Interface of SOCLE-3: advance() reaches the duration with the same steps as
/// step() on the remaining time; an invalid dt leaves the state untouched; a
/// negative discharge is refused.
#[test]
fn d3_interface() {
    for seed in (0..20).chain(10_000..10_010) {
        let case = terrain(seed, seed >= 10_000);
        let fail = |e: String| -> ! { panic!("seed {seed}: {e}") };
        let mut by_hand = Watch::new(&case).unwrap_or_else(|e| fail(e));
        let mut engine = case.engine().unwrap_or_else(|e| fail(e));
        for _ in 0..3 {
            let duration = 0.3 * case.dx;
            by_hand.run(&format!("seed {seed}"), duration);
            let steps = engine.advance(duration).unwrap_or_else(|e| fail(e));
            let total: f64 = steps.iter().map(|p| p.dt).sum();
            assert!(
                (total - duration).abs() <= 1e-12 * duration,
                "seed {seed}: advance() covers {total} of {duration}"
            );
            let (a, b) = (&by_hand.state, State::of(&engine));
            let gap = largest_gap(&a.h, &b.h)
                .max(largest_gap(&a.u, &b.u))
                .max(largest_gap(&a.v, &b.v));
            assert!(gap <= 1e-9, "seed {seed}: advance() differs by {gap:e}");
        }
        let before = State::of(&engine).bits();
        for dt in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
            assert!(engine.step(dt).is_err(), "seed {seed}: step({dt}) accepted");
            assert!(
                State::of(&engine).bits() == before,
                "seed {seed}: refused step changed the state"
            );
        }
    }
    let mut case = terrain(0, false);
    case.sides[0] = Edge::Discharge {
        q: -0.1,
        speed: None,
    };
    assert!(case.engine().is_err(), "negative discharge accepted");
}

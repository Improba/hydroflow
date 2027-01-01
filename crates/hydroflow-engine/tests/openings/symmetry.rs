//! O9: images and threads. O11: no opening, the engine of before. O17: mirrors,
//! and a step started again.

use hydroflow_engine::base::{Base, Side};
use rayon::prelude::*;

use crate::law;
use crate::passages::follow;
use crate::reference::Reference;
use crate::scene::{FREE, G, Gate, Random, Run, Scene, worst};
use crate::terrain::{moving, rugged};

/// O9 and O17: images to this.
const IMAGE: f64 = 1e-10;
/// O17: one step of the engine against the reference; rounding only.
const IMAGE_REFERENCE: f64 = 1e-12;

/// A flip along x, along y, then a transposition.
#[derive(Clone, Copy, Debug)]
struct Image {
    flip: [bool; 2],
    transpose: bool,
}

const MIRROR: Image = Image {
    flip: [true, false],
    transpose: false,
};

impl Image {
    fn all() -> impl Iterator<Item = Image> {
        (1..8).map(|k| Image {
            flip: [k & 1 != 0, k & 2 != 0],
            transpose: k & 4 != 0,
        })
    }

    /// Place of `(i, j)` in a field of `w` x `h` values.
    fn place(self, [i, j]: [usize; 2], [w, h]: [usize; 2]) -> [usize; 2] {
        let a = if self.flip[0] { w - 1 - i } else { i };
        let b = if self.flip[1] { h - 1 - j } else { j };
        if self.transpose { [b, a] } else { [a, b] }
    }

    /// A field of cells (`axis` None) or of faces of an axis, and where it goes.
    fn field(self, scene: &Scene, values: &[f64], axis: Option<usize>) -> Vec<f64> {
        let size = [
            scene.nx + usize::from(axis == Some(0)),
            scene.ny + usize::from(axis == Some(1)),
        ];
        let width = if self.transpose { size[1] } else { size[0] };
        let sign = match axis {
            Some(d) if self.flip[d] => -1.0,
            _ => 1.0,
        };
        let mut out = vec![0.0; values.len()];
        for (k, value) in values.iter().enumerate() {
            let [i, j] = self.place([k % size[0], k / size[0]], size);
            out[j * width + i] = sign * value;
        }
        out
    }

    /// The two face fields, in the order of the image.
    fn faces(self, scene: &Scene, u: &[f64], v: &[f64]) -> [Vec<f64>; 2] {
        let (x, y) = (self.field(scene, u, Some(0)), self.field(scene, v, Some(1)));
        if self.transpose { [y, x] } else { [x, y] }
    }

    /// Values of the openings: their sign follows the flip of their axis.
    fn gates(self, scene: &Scene, values: &[f64]) -> Vec<f64> {
        let sign = |g: &Gate| if self.flip[g.axis] { -1.0 } else { 1.0 };
        let pairs = scene.gates.iter().zip(values);
        pairs.map(|(g, v)| sign(g) * v).collect()
    }

    fn gate(self, scene: &Scene, gate: &Gate) -> Gate {
        let mut size = [scene.nx, scene.ny];
        size[gate.axis] += 1;
        let mut dir = gate.dir;
        for (n, flip) in dir.iter_mut().zip(self.flip) {
            if flip {
                *n = -*n;
            }
        }
        if self.transpose {
            dir.swap(0, 1);
        }
        Gate {
            axis: gate.axis ^ usize::from(self.transpose),
            cell: self.place(gate.cell, size),
            dir,
            ..*gate
        }
    }

    fn scene(self, scene: &Scene) -> Scene {
        let [mut w, mut e, mut s, mut n] = scene.sides;
        if self.flip[0] {
            std::mem::swap(&mut w, &mut e);
        }
        if self.flip[1] {
            std::mem::swap(&mut s, &mut n);
        }
        let [u, v] = self.faces(scene, &scene.u, &scene.v);
        let (nx, ny) = if self.transpose {
            (scene.ny, scene.nx)
        } else {
            (scene.nx, scene.ny)
        };
        Scene {
            nx,
            ny,
            dx: scene.dx,
            bed: self.field(scene, &scene.bed, None),
            manning: self.field(scene, &scene.manning, None),
            sides: if self.transpose {
                [s, n, w, e]
            } else {
                [w, e, s, n]
            },
            h: self.field(scene, &scene.h, None),
            u,
            v,
            gates: scene.gates.iter().map(|g| self.gate(scene, g)).collect(),
            speeds: self.gates(scene, &scene.speeds),
        }
    }

    /// Largest difference between the image run and the image of the original,
    /// on h, u, v, U and the discharges.
    fn gap(self, original: &Run, image: &Run) -> f64 {
        let (scene, a, b) = (&original.scene, &original.base, &image.base);
        let [u, v] = self.faces(scene, a.u(), a.v());
        let [fx, fy] = self.faces(scene, a.fluxes().0, a.fluxes().1);
        let pairs = [
            (self.field(scene, a.h(), None), b.h()),
            (u, b.u()),
            (v, b.v()),
            (fx, b.fluxes().0),
            (fy, b.fluxes().1),
            (self.gates(scene, a.opening_speeds()), b.opening_speeds()),
            (self.gates(scene, a.opening_flows()), b.opening_flows()),
        ];
        pairs.iter().fold(0.0, |m, (x, y)| {
            assert_eq!(x.len(), y.len(), "field sizes differ");
            x.iter()
                .zip(*y)
                .fold(m, |m, (x, y)| worst(m, (x - y).abs()))
        })
    }
}

fn images(range: std::ops::Range<u64>) {
    let gap = range
        .clone()
        .into_par_iter()
        .map(|seed| {
            let scene = moving(9000 + seed, 12, seed % 2 == 1);
            let mut original = scene.start(&format!("O9 seed {seed}"));
            let mut others: Vec<(Image, Run)> = Image::all()
                .map(|m| (m, m.scene(&scene).start(&format!("O9 seed {seed} {m:?}"))))
                .collect();
            let mut largest = 0.0;
            for step in 1..=200 {
                original.step(FREE);
                for (image, run) in &mut others {
                    run.step(FREE);
                    let gap = image.gap(&original, run);
                    assert!(
                        gap <= IMAGE,
                        "O9 seed {seed} {image:?} step {step}: {gap:e}"
                    );
                    largest = worst(largest, gap);
                }
            }
            largest
        })
        .reduce(|| 0.0, worst);
    println!("O9 images of terrains {range:?}: largest gap {gap:e}");
}

#[test]
fn o9_images_0() {
    images(0..25);
}

#[test]
fn o9_images_1() {
    images(25..50);
}

#[test]
fn o9_images_2() {
    images(50..75);
}

#[test]
fn o9_images_3() {
    images(75..100);
}

fn trace(scene: &Scene, name: &str) -> Vec<u64> {
    let mut run = scene.start(name);
    let mut bits = Vec::new();
    for step in 1..=200 {
        let info = run.step(FREE);
        let redone = u64::from(info.redone);
        bits.extend([info.dt.to_bits(), info.inflow.to_bits(), redone]);
        if step % 20 == 0 {
            bits.extend(run.bits());
        }
    }
    bits
}

#[test]
fn o9_threads() {
    let mut large = rugged(160, 120, 9);
    let r = &mut Random(9);
    for (face, c) in [(30, 1.0), (60, 0.6), (61, 1.0), (100, 0.9)] {
        for j in 0..120 {
            let gate = Gate {
                c,
                ..Gate::new(0, face, j, 0.04 * face as f64)
            };
            large.gate(gate, r.between(-1.0, 2.0));
        }
    }
    for i in 0..160 {
        let gate = Gate {
            top: 3.0 + 0.04 * i as f64,
            dir: [0.6, 0.8],
            ..Gate::new(1, i, 40, 0.5)
        };
        large.gate(gate, r.between(-1.0, 1.0));
    }
    let run = || {
        let many: Vec<u64> = (0..40u64)
            .into_par_iter()
            .map(|seed| trace(&moving(9500 + seed, 12, seed % 2 == 1), "O9 threads"))
            .collect::<Vec<_>>()
            .concat();
        [trace(&large, "O9 threads large"), many].concat()
    };
    let [one, two, five] = [1, 2, 5].map(|threads| {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap();
        pool.install(run)
    });
    println!("O9 threads: {} words compared", one.len());
    assert!(one == two, "O9: 2 threads differ from 1 thread");
    assert!(one == five, "O9: 5 threads differ from 1 thread");
}

/// Bits of a run of an engine without openings.
fn plain(mut base: Base, name: &str) -> Vec<u64> {
    let mut bits = Vec::new();
    for step in 0..=200 {
        if step > 0 {
            let info = base.step(FREE).unwrap_or_else(|e| panic!("{name}: {e}"));
            let redone = u64::from(info.redone);
            bits.extend([info.dt.to_bits(), info.inflow.to_bits(), redone]);
        }
        let (fx, fy) = base.fluxes();
        let fields = [base.h(), base.u(), base.v(), fx, fy];
        bits.extend(fields.into_iter().flatten().map(|x| x.to_bits()));
        bits.push(base.energy().to_bits());
    }
    bits
}

/// Terrains of O11, their openings removed.
fn bare(seed: u64) -> Scene {
    let mut scene = if seed == 40 {
        rugged(96, 64, 11)
    } else {
        moving(11_000 + seed, 12, seed % 2 == 1)
    };
    scene.gates.clear();
    scene.speeds.clear();
    scene
}

/// FNV-1a.
fn digest(words: &[u64]) -> u64 {
    words
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        })
}

/// Digest of 30 of these runs of `Base::new` by the engine before the openings (commit ce5e30c),
/// computed by this test on cc60232, which then still gave the bits of that engine on all 41.
const BEFORE: u64 = 0x15be_e315_0c15_04d4;

/// Whether that engine gives the same flow: the friction of free outflow was corrected on
/// 2027-01-01 (docs/science/models/staggered.md).
fn is_as_before(scene: &Scene) -> bool {
    !scene.sides.contains(&Side::Free) || scene.manning.iter().all(|n| *n == 0.0)
}

#[test]
fn o11_without_openings() {
    let runs: Vec<Option<Vec<u64>>> = (0..41u64)
        .into_par_iter()
        .map(|seed| {
            let scene = bare(seed);
            let (h, u, v) = (scene.h.clone(), scene.u.clone(), scene.v.clone());
            let old = Base::new(scene.setup(), h.clone(), Some(u.clone()), Some(v.clone()))
                .unwrap_or_else(|e| panic!("O11 seed {seed}: {e}"));
            let old = plain(old, "O11 new");
            for speeds in [None, Some(Vec::new())] {
                let new = Base::with_openings(
                    scene.setup(),
                    h.clone(),
                    Some(u.clone()),
                    Some(v.clone()),
                    Vec::new(),
                    speeds,
                )
                .unwrap_or_else(|e| panic!("O11 seed {seed}: {e}"));
                assert!(new.opening_speeds().is_empty() && new.opening_flows().is_empty());
                let same = old == plain(new, "O11 empty");
                assert!(same, "O11 seed {seed}: bits differ");
            }
            is_as_before(&scene).then_some(old)
        })
        .collect();
    let kept: Vec<_> = runs.into_iter().flatten().collect();
    let found = digest(&kept.concat());
    println!("O11: 41 terrains identical; digest of Base::new {found:#018x}");
    assert_eq!(kept.len(), 30);
    assert!(
        found == BEFORE,
        "O11: Base::new no longer gives the bits of the engine before the openings"
    );
}

/// O17: channels of 20 cells with three openings and their mirror.
#[test]
fn o17_mirrored_channels() {
    let gap = (0..40u64)
        .into_par_iter()
        .map(|seed| {
            let r = &mut Random(1700 + seed);
            let bed: Vec<f64> = (0..20).map(|_| r.unit()).collect();
            let h = bed
                .iter()
                .map(|b| (1.2 * r.unit() + 0.3 - b).max(0.0))
                .collect();
            let mut scene = Scene::channel(1.0, bed, h);
            for (face, c, bottom) in [(5, 1.0, 0.5), (9, 0.6, 0.2), (14, 1.0, -1.0)] {
                let gate = Gate {
                    c,
                    ..Gate::new(0, face, 0, bottom)
                };
                scene.gate(gate, r.between(-3.0, 3.0));
            }
            let mut a = scene.start(&format!("O17 seed {seed}"));
            let mut b = MIRROR.scene(&scene).start(&format!("O17 mirror {seed}"));
            let mut largest = 0.0;
            for step in 1..=60 {
                a.step(FREE);
                b.step(FREE);
                let gap = MIRROR.gap(&a, &b);
                assert!(gap <= IMAGE, "O17 seed {seed} step {step}: {gap:e}");
                largest = worst(largest, gap);
            }
            largest
        })
        .reduce(|| 0.0, worst);
    println!("O17 40 mirrored channels: largest gap {gap:e}");
}

#[test]
fn o17_step_started_again() {
    let mut scene = Scene::channel(1.0, vec![0.0; 2], vec![1.0, 0.0]);
    scene.gate(Gate::new(0, 1, 0, 0.0), 0.05);
    let mut first = scene.start("O17 redone");
    let mut second = scene.start("O17 direct");
    let redone = first.step(FREE);
    let direct = second.step(redone.dt);
    println!(
        "O17 two cells: dt {:e}, started again {} times, then {} times with that dt",
        redone.dt, redone.redone, direct.redone
    );
    assert!(redone.redone > 0, "O17: the step was not started again");
    assert_eq!(direct.redone, 0, "O17: the direct step was started again");
    assert_eq!(direct.dt.to_bits(), redone.dt.to_bits(), "O17: other dt");
    assert!(first.bits() == second.bits(), "O17: states differ");
}

/// Astra's counterexample, given for g = 1: h 1 on both sides, approaches 2
/// and 1, U -0.175, dt / dx 0.1; here speeds times sqrt(g) and dt over sqrt(g).
/// Four cells so that the faces beyond give the approaches. The torrent cap
/// leaves only the branch towards R = -0.025 sqrt(g) with kappa 1.
#[test]
fn o17_both_branches() {
    let root = G.sqrt();
    let dt = 0.1 / root;
    let mut scene = Scene::channel(1.0, vec![0.0; 4], vec![1.0; 4]);
    (scene.u[1], scene.u[3]) = (2.0 * root, -root);
    scene.gate(Gate::new(0, 2, 0, 0.0), -0.175 * root);
    let side = |approach| law::Side {
        h: 1.0,
        eta: 1.0,
        approach,
    };
    let (left, right) = (side(2.0 * root), side(root));
    let after = law::pass_speed(0.0, f64::INFINITY, 1.0, left, right, -0.175 * root, dt);
    let by_hand = -0.05 * root / (1.0 + 1.005_f64.sqrt());
    assert!(
        (after - by_hand).abs() <= 1e-14,
        "O17 Astra: first pass {after}, by hand {by_hand}"
    );
    let mut a = scene.start("O17 Astra");
    let mut b = MIRROR.scene(&scene).start("O17 Astra mirrored");
    // The first step of the engine holds that pass: the reference does all three.
    let mut c = scene.start("O17 Astra against the reference");
    let mut reference = Reference::new(&scene, None);
    let off = follow(&mut c, &mut reference, dt, 1, IMAGE_REFERENCE, |_| {});
    let mut largest = 0.0;
    for step in 1..=60 {
        a.step(dt);
        b.step(dt);
        let gap = MIRROR.gap(&a, &b);
        assert!(gap <= IMAGE, "O17 Astra step {step}: {gap:e}");
        largest = worst(largest, gap);
    }
    println!(
        "O17 Astra: first pass U {after:.9} (by hand {by_hand:.9}), first step {off:.2e} from the reference, mirror gap over 60 steps {largest:e}"
    );
}

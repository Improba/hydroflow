//! Levels of a river at a side and torrents that enter, on the whole grid and on a divided one.

use hydroflow_engine::base::{Base, Grid, Setup, Side};
use hydroflow_engine::divided::{self, Divided, Mesh};

const G: f64 = 9.81;
const DX: f64 = 2.0;

/// A channel of one row along `x`, or of one column along `y`, on the whole grid and with its two
/// first cells divided once.
struct Channel {
    cells: usize,
    upright: bool,
    slope: f64,
    n: f64,
    ends: [Side; 2],
}

/// Depths and speeds along the channel after some steps, the whole grid first.
type Ends = [Result<[Vec<f64>; 2], String>; 2];

impl Channel {
    fn run(&self, h: impl Fn(f64) -> f64, u: f64, steps: usize) -> Ends {
        let Self {
            cells,
            upright,
            slope,
            n,
            ends: [first, last],
        } = *self;
        let [nx, ny] = if upright { [1, cells] } else { [cells, 1] };
        let grid = Grid { nx, ny, dx: DX };
        let sides = grid.whole(if upright {
            [Side::Wall, Side::Wall, first, last]
        } else {
            [first, last, Side::Wall, Side::Wall]
        });
        let at = |k: usize| DX * (k as f64 + 0.5);
        let setup = Setup {
            grid,
            bed: (0..cells).map(|k| -slope * at(k)).collect(),
            manning: vec![n; cells],
            sides: sides.clone(),
        };
        let depths = (0..cells).map(|k| h(at(k))).collect();
        let along = vec![u; cells + 1];
        let [x, y] = if upright {
            [None, Some(along)]
        } else {
            [Some(along), None]
        };
        let mut base = Base::new(setup, depths, x, y).unwrap();
        let whole = (0..steps).try_for_each(|_| base.step(1e6).map(|_| ()));
        let speeds = if upright { base.v() } else { base.u() };
        let whole = whole.map(|()| [base.h().to_vec(), speeds.to_vec()]);

        let levels: Vec<u32> = (0..cells).map(|k| u32::from(k < 2)).collect();
        let mesh = Mesh::new(grid, &levels, [false; 2]).unwrap();
        let axis = usize::from(upright);
        // Corners count half cells.
        let middle =
            |k: &divided::Cell| DX * (k.corner[axis] as f64 + 0.5 * k.size[axis] as f64) / 2.0;
        let places: Vec<f64> = mesh.cells().iter().map(middle).collect();
        let speeds = |face: &divided::Face| if face.axis == axis { u } else { 0.0 };
        let speeds: Vec<f64> = mesh.faces().iter().map(speeds).collect();
        let setup = divided::Setup {
            bed: places.iter().map(|x| -slope * x).collect(),
            manning: vec![n; places.len()],
            mesh,
            sides,
        };
        let depths = places.iter().map(|x| h(*x)).collect();
        let mut run = Divided::new(setup, depths, Some(speeds)).unwrap();
        let fine = (0..steps).try_for_each(|_| run.step(1e6).map(|_| ()));
        let along = |(face, speed): (&divided::Face, &f64)| (face.axis == axis).then_some(*speed);
        let speeds = run.mesh().faces().iter().zip(run.speeds());
        let fine = fine.map(|()| [run.h().to_vec(), speeds.filter_map(along).collect()]);
        [whole, fine]
    }
}

fn all_near(values: &[f64], expected: f64, limit: f64) {
    for value in values {
        assert!(
            (value - expected).abs() <= limit,
            "{value} instead of {expected}"
        );
    }
}

/// Under `Side::Level` calm water would enter and brake the flow.
#[test]
fn water_that_enters_under_the_level_of_a_river_keeps_its_speed() {
    for (upright, u) in [(false, 0.7), (false, -0.7), (true, 0.7), (true, -0.7)] {
        let mut channel = Channel {
            cells: 6,
            upright,
            slope: 0.0,
            n: 0.0,
            ends: [Side::RiverLevel { eta: 1.0 }; 2],
        };
        for [h, speeds] in channel.run(|_| 1.0, u, 40).map(Result::unwrap) {
            all_near(&h, 1.0, 1e-13);
            all_near(&speeds, u, 1e-13);
        }
        channel.ends = [Side::Level {
            eta: 1.0,
            speed: 0.0,
        }; 2];
        for [_, speeds] in channel.run(|_| 1.0, u, 40).map(Result::unwrap) {
            assert!(speeds.iter().all(|speed| speed.abs() < 0.9 * u.abs()));
        }
    }
}

/// One cell with a wall in front: the three passes of a step, by hand.
#[test]
fn a_river_level_drives_the_water_of_its_face() {
    let (dt, n, h, u, outside) = (0.05, 0.05, 0.6, 0.3, 0.9);
    let mass = |h: f64| 0.5 * (h + outside);
    let pass = |[h, m]: [f64; 2]| {
        let u = m / mass(h);
        let end = h + dt / DX * outside * u;
        // All the discharge enters with the speed of the face, and half leaves towards the wall.
        let force = m + dt / DX * 0.5 * outside * u * u + dt / DX * G * mass(h) * (outside - h);
        let friction = dt * G * n * n * u / mass(end).cbrt();
        [end, mass(end) * force / (mass(end) + friction)]
    };
    let start = [h, mass(h) * u];
    let mean = |a: f64, x: [f64; 2]| [0, 1].map(|k| a * start[k] + (1.0 - a) * x[k]);
    let [depth, m] = mean(1.0 / 3.0, pass(mean(0.75, pass(pass(start)))));
    let grid = Grid {
        nx: 1,
        ny: 1,
        dx: DX,
    };
    let sides = grid.whole([
        Side::RiverLevel { eta: outside },
        Side::Wall,
        Side::Wall,
        Side::Wall,
    ]);
    let setup = Setup {
        grid,
        bed: vec![0.0],
        manning: vec![n],
        sides: sides.clone(),
    };
    let mut base = Base::new(setup, vec![h], Some(vec![u, 0.0]), None).unwrap();
    assert_eq!(base.step(dt).unwrap().dt, dt);
    let mesh = Mesh::new(grid, &[0], [false; 2]).unwrap();
    let face = mesh.sides().iter().find(|at| at.side == 0).unwrap().face;
    let mut speeds = vec![0.0; mesh.faces().len()];
    speeds[face] = u;
    let setup = divided::Setup {
        mesh,
        bed: vec![0.0],
        manning: vec![n],
        sides,
    };
    let mut run = Divided::new(setup, vec![h], Some(speeds)).unwrap();
    assert_eq!(run.step(dt).unwrap().dt, dt);
    for [h, u] in [[base.h()[0], base.u()[0]], [run.h()[0], run.speeds()[face]]] {
        all_near(&[h], depth, 1e-14);
        all_near(&[u], m / mass(depth), 1e-13);
    }
}

fn torrent(upright: bool) -> (Channel, f64, f64) {
    let (slope, n, q) = (0.05_f64, 0.03, 1.2_f64);
    let depth = (q * n / slope.sqrt()).powf(0.6);
    let channel = Channel {
        cells: 7,
        upright,
        slope,
        n,
        ends: [Side::Supercritical { q, depth }, Side::Normal { slope }],
    };
    (channel, depth, q / depth)
}

#[test]
fn a_uniform_torrent_keeps_its_depth() {
    for upright in [false, true] {
        let (channel, depth, speed) = torrent(upright);
        for [h, speeds] in channel.run(|_| depth, speed, 60).map(Result::unwrap) {
            all_near(&h, depth, 1e-12);
            // A face with an imposed discharge has no speed of its own.
            let moving: Vec<f64> = speeds.into_iter().filter(|u| *u != 0.0).collect();
            assert!(moving.len() >= 7);
            all_near(&moving, speed, 1e-11);
        }
        // From dry ground too.
        for [h, _] in channel.run(|_| 0.0, 0.0, 2_000).map(Result::unwrap) {
            all_near(&h, depth, 1e-9);
        }
    }
}

#[test]
fn a_drowned_torrent_stops_before_its_step() {
    for (upright, place) in [
        (false, "west side, cell 1 from the south"),
        (true, "south side, cell 1 from the west"),
    ] {
        let (channel, depth, speed) = torrent(upright);
        // A fixed jump: q^2 / h + g h^2 / 2 is the same on both sides.
        let q = speed * depth;
        let force = |h: f64| q * q / h + 0.5 * G * h * h;
        let (mut low, mut high) = ((q * q / G).cbrt(), 10.0);
        for _ in 0..100 {
            let middle = 0.5 * (low + high);
            if force(middle) < force(depth) {
                low = middle;
            } else {
                high = middle;
            }
        }
        let below = |h: f64| channel.run(move |_| h, 0.0, 1);
        assert!(below(low * (1.0 - 1e-9)).iter().all(Result::is_ok));
        for stopped in below(low * (1.0 + 1e-9)) {
            let why = stopped.unwrap_err();
            assert!(why.starts_with(&format!("Drowned inlet, {place}. {low:.4} m deep")));
            assert!(why.contains(&format!("conjugate depth {low:.4} m")));
            assert!(why.contains("Use river_inflow"), "{why}");
        }
    }
}

#[test]
fn a_torrent_below_its_critical_discharge_is_refused() {
    let grid = Grid {
        nx: 1,
        ny: 2,
        dx: DX,
    };
    let critical = G.sqrt() * 0.4_f64.powf(1.5);
    for (q, valid) in [(1.001 * critical, true), (0.999 * critical, false)] {
        let setup = Setup {
            grid,
            bed: vec![0.0; 2],
            manning: vec![0.0; 2],
            sides: grid.whole([
                Side::Supercritical { q, depth: 0.4 },
                Side::Free,
                Side::Wall,
                Side::Wall,
            ]),
        };
        assert_eq!(Base::new(setup, vec![0.0; 2], None, None).is_ok(), valid);
    }
}

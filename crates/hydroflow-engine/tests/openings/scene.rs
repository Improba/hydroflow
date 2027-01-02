//! Test-side description of a run with openings, and what is read from it.

use hydroflow_engine::base::{Base, Grid, Opening, Setup, Side, StepInfo};

pub const G: f64 = 9.81;
/// A dt_max above any stable step of these trials: the engine chooses.
pub const FREE: f64 = 1e6;
pub const WALLS: [Side; 4] = [Side::Wall; 4];
pub const OPEN: f64 = f64::INFINITY;

/// One opening, kept on the test side so that it can be copied and mirrored.
#[derive(Clone, Copy, Debug)]
pub struct Gate {
    pub axis: usize,
    pub cell: [usize; 2],
    pub bottom: f64,
    pub top: f64,
    pub c: f64,
    pub dir: [f64; 2],
}

impl Gate {
    /// Full width, no ceiling, jet along the axis of the face.
    pub fn new(axis: usize, i: usize, j: usize, bottom: f64) -> Gate {
        let dir = if axis == 0 { [1.0, 0.0] } else { [0.0, 1.0] };
        Gate {
            axis,
            cell: [i, j],
            bottom,
            top: OPEN,
            c: 1.0,
            dir,
        }
    }

    pub fn n_a(&self) -> f64 {
        self.dir[self.axis].abs()
    }

    /// Cells before and after the face.
    pub fn cells(&self, nx: usize) -> (usize, usize) {
        let after = self.cell[1] * nx + self.cell[0];
        (after - if self.axis == 0 { 1 } else { nx }, after)
    }

    /// Index of the face in `u` (axis 0) or `v` (axis 1).
    pub fn face(&self, nx: usize) -> usize {
        let [i, j] = self.cell;
        j * (nx + 1 - self.axis) + i
    }

    fn opening(&self) -> Opening {
        Opening {
            axis: self.axis,
            cell: self.cell,
            bottom: self.bottom,
            top: self.top,
            coefficient: self.c,
            direction: self.dir,
        }
    }
}

#[derive(Clone)]
pub struct Scene {
    pub nx: usize,
    pub ny: usize,
    pub dx: f64,
    pub bed: Vec<f64>,
    pub manning: Vec<f64>,
    pub sides: [Side; 4],
    pub h: Vec<f64>,
    pub u: Vec<f64>,
    pub v: Vec<f64>,
    pub gates: Vec<Gate>,
    /// Speed U of each opening, same order.
    pub speeds: Vec<f64>,
}

impl Scene {
    /// Water at rest, frictionless, four walls, no opening.
    pub fn new(nx: usize, ny: usize, dx: f64, bed: Vec<f64>, h: Vec<f64>) -> Scene {
        assert_eq!((bed.len(), h.len()), (nx * ny, nx * ny));
        Scene {
            nx,
            ny,
            dx,
            bed,
            manning: vec![0.0; nx * ny],
            sides: WALLS,
            h,
            u: vec![0.0; (nx + 1) * ny],
            v: vec![0.0; nx * (ny + 1)],
            gates: Vec::new(),
            speeds: Vec::new(),
        }
    }

    /// One row along x.
    pub fn channel(dx: f64, bed: Vec<f64>, h: Vec<f64>) -> Scene {
        Scene::new(bed.len(), 1, dx, bed, h)
    }

    pub fn gate(&mut self, gate: Gate, speed: f64) {
        self.gates.push(gate);
        self.speeds.push(speed);
    }

    pub fn setup(&self) -> Setup {
        let grid = Grid {
            nx: self.nx,
            ny: self.ny,
            dx: self.dx,
        };
        Setup {
            grid,
            bed: self.bed.clone(),
            manning: self.manning.clone(),
            sides: grid.whole(self.sides),
        }
    }

    pub fn start(&self, name: &str) -> Run {
        let base = Base::with_openings(
            self.setup(),
            self.h.clone(),
            Some(self.u.clone()),
            Some(self.v.clone()),
            self.gates.iter().map(Gate::opening).collect(),
            Some(self.speeds.clone()),
        )
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            base.opening_speeds().len(),
            self.gates.len(),
            "{name}: one speed per opening"
        );
        Run {
            name: name.into(),
            scene: self.clone(),
            base,
            time: 0.0,
            steps: 0,
        }
    }
}

pub struct Run {
    pub name: String,
    pub scene: Scene,
    pub base: Base,
    pub time: f64,
    pub steps: usize,
}

impl Run {
    pub fn step(&mut self, dt_max: f64) -> StepInfo {
        self.steps += 1;
        let info = self
            .base
            .step(dt_max)
            .unwrap_or_else(|e| panic!("{} step {}: {e}", self.name, self.steps));
        assert!(
            info.dt > 0.0 && info.dt <= dt_max,
            "{} step {}: dt {:e}",
            self.name,
            self.steps,
            info.dt
        );
        self.time += info.dt;
        info
    }

    /// Steps up to a time, calling `watch` after each one.
    pub fn until(&mut self, time: f64, mut watch: impl FnMut(&Run)) {
        while time - self.time > 1e-12 * time {
            self.step(time - self.time);
            watch(self);
        }
    }

    pub fn advance(&mut self, duration: f64) {
        let steps = self
            .base
            .advance(duration)
            .unwrap_or_else(|e| panic!("{}: {e}", self.name));
        self.steps += steps.len();
        self.time += duration;
        let finite = self.base.h().iter().all(|x| x.is_finite() && *x >= 0.0);
        assert!(finite, "{}: a depth is negative or not finite", self.name);
    }

    /// The same state without friction, restarted from what is saved: h, u, v and U.
    pub fn without_friction(&self) -> Run {
        let mut scene = self.scene.clone();
        scene.manning.fill(0.0);
        scene.h = self.base.h().to_vec();
        scene.u = self.base.u().to_vec();
        scene.v = self.base.v().to_vec();
        scene.speeds = self.base.opening_speeds().to_vec();
        let mut run = scene.start(&self.name);
        (run.time, run.steps) = (self.time, self.steps);
        run
    }

    /// Largest gap between `q` and the discharge of any face of direction `d`.
    pub fn unsteady(&self, d: usize, q: f64) -> f64 {
        let (fx, fy) = self.base.fluxes();
        let faces = if d == 0 { fx } else { fy };
        faces.iter().fold(0.0, |m, f| worst(m, (f - q).abs()))
    }

    /// Cell energy, face energy and the columns of the openings, without dx; walls only.
    pub fn energy(&self) -> f64 {
        let s = &self.scene;
        let (h, u, v) = (self.base.h(), self.base.u(), self.base.v());
        let mut total: f64 = h
            .iter()
            .zip(&s.bed)
            .map(|(h, b)| G * h * (h / 2.0 + b))
            .sum();
        for j in 0..s.ny {
            for i in 1..s.nx {
                let k = j * s.nx + i;
                total += 0.25 * (h[k - 1] + h[k]) * u[j * (s.nx + 1) + i].powi(2);
            }
        }
        for j in 1..s.ny {
            for i in 0..s.nx {
                let k = j * s.nx + i;
                total += 0.25 * (h[k - s.nx] + h[k]) * v[k].powi(2);
            }
        }
        for (gate, &speed) in s.gates.iter().zip(self.base.opening_speeds()) {
            let (left, right) = gate.cells(s.nx);
            let depth = h[if speed > 0.0 { left } else { right }];
            total += 0.5 * gate.n_a() * gate.c * depth * speed * speed;
        }
        total
    }

    /// Every bit of the state and of the published discharges.
    pub fn bits(&self) -> Vec<u64> {
        let (fx, fy) = self.base.fluxes();
        let fields = [
            self.base.h(),
            self.base.u(),
            self.base.v(),
            fx,
            fy,
            self.base.opening_speeds(),
            self.base.opening_flows(),
        ];
        let values = fields.into_iter().flatten().map(|x| x.to_bits());
        values.chain([self.base.energy().to_bits()]).collect()
    }
}

/// Running maximum in which a NaN is an infinite value.
pub fn worst(m: f64, x: f64) -> f64 {
    if x.is_nan() { f64::INFINITY } else { m.max(x) }
}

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

    pub fn normal(&mut self) -> f64 {
        let r = (-2.0 * (1.0 - self.unit()).ln()).sqrt();
        r * (std::f64::consts::TAU * self.unit()).cos()
    }
}

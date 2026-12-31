//! Independent reading of the equations. One code path serves both axes: along
//! axis x, i counts columns and j rows; along axis y, i counts rows.

use crate::case::{Case, Edge, State};

pub const G: f64 = 9.81;
pub const EPS: f64 = 1e-6;

#[derive(Clone, Copy)]
pub struct Axis {
    pub x: bool,
    /// Cells along the axis and across it.
    pub nn: usize,
    pub nt: usize,
    nx: usize,
}

impl Axis {
    pub fn both(case: &Case) -> [Axis; 2] {
        Axis::of(case.nx, case.ny)
    }

    pub fn of(nx: usize, ny: usize) -> [Axis; 2] {
        [
            Axis {
                x: true,
                nn: nx,
                nt: ny,
                nx,
            },
            Axis {
                x: false,
                nn: ny,
                nt: nx,
                nx,
            },
        ]
    }

    pub fn cell(&self, i: usize, j: usize) -> usize {
        if self.x {
            j * self.nx + i
        } else {
            i * self.nx + j
        }
    }

    pub fn face(&self, i: usize, j: usize) -> usize {
        if self.x {
            j * (self.nx + 1) + i
        } else {
            i * self.nx + j
        }
    }

    /// Sides closing the axis at its low and high ends.
    pub fn ends(&self, case: &Case) -> [Edge; 2] {
        let k = if self.x { 0 } else { 2 };
        [case.sides[k], case.sides[k + 1]]
    }

    pub fn normal<'a>(&self, state: &'a State) -> &'a [f64] {
        if self.x { &state.u } else { &state.v }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Face {
    /// Whether the face has a momentum balance and kinetic energy.
    pub mom: bool,
    pub theta: f64,
    /// Depths on the low and high side, ghost included.
    pub h_lo: f64,
    pub h_hi: f64,
    /// phi(high) - phi(low), and the matching bed jump.
    pub dphi: f64,
    pub db: f64,
}

impl Face {
    /// Passage a: never thicker than the upstream water.
    pub fn passage(&self, towards_high: bool) -> f64 {
        self.theta
            .min(if towards_high { self.h_lo } else { self.h_hi })
    }
}

pub fn face(case: &Case, h: &[f64], axis: &Axis, i: usize, j: usize) -> Face {
    let phi = |k: usize| G * (h[k] + case.bed[k]);
    if i > 0 && i < axis.nn {
        let (l, r) = (axis.cell(i - 1, j), axis.cell(i, j));
        return Face {
            mom: true,
            theta: (h[l] + h[r]) / 2.0,
            h_lo: h[l],
            h_hi: h[r],
            dphi: phi(r) - phi(l),
            db: case.bed[r] - case.bed[l],
        };
    }
    let low = i == 0;
    let k = axis.cell(if low { 0 } else { axis.nn - 1 }, j);
    let inner = h[k];
    let (mom, theta, outer, outer_phi) = match axis.ends(case)[usize::from(!low)] {
        Edge::Level { eta, .. } => {
            let ghost = (eta - case.bed[k]).max(0.0);
            (
                true,
                (ghost + inner) / 2.0,
                ghost,
                G * (ghost + case.bed[k]),
            )
        }
        Edge::Free => (true, inner / 2.0, inner, phi(k)),
        Edge::Wall | Edge::Discharge { .. } => (false, 0.0, inner, phi(k)),
    };
    let (h_lo, h_hi, dphi) = if low {
        (outer, inner, phi(k) - outer_phi)
    } else {
        (inner, outer, outer_phi - phi(k))
    };
    Face {
        mom,
        theta,
        h_lo,
        h_hi,
        dphi,
        db: 0.0,
    }
}

/// k |V| u theta without theta: g n^2 / theta^(4/3).
pub fn friction(case: &Case, axis: &Axis, i: usize, j: usize, theta: f64) -> f64 {
    if theta <= 0.0 {
        return 0.0;
    }
    let lo = axis.cell(i.saturating_sub(1).min(axis.nn - 1), j);
    let hi = axis.cell(i.min(axis.nn - 1), j);
    let n = (case.manning[lo] + case.manning[hi]) / 2.0;
    G * n * n / theta.powf(4.0 / 3.0)
}

/// Velocity a discharge side gives to its water, positive into the domain.
pub fn inflow_speed(q: f64, speed: Option<f64>, h: f64) -> f64 {
    speed.unwrap_or_else(|| {
        if q > 0.0 {
            (q / h).min((G * q).cbrt())
        } else {
            0.0
        }
    })
}

/// Speed |V| on a momentum face. The transverse component is the mean of the
/// neighbouring faces weighted by their mass theta (SOCLE-2D.md, precisions).
pub fn speed(case: &Case, state: &State, axes: &[Axis; 2], a: usize, i: usize, j: usize) -> f64 {
    let (axis, other) = (&axes[a], &axes[1 - a]);
    let u = axis.normal(state)[axis.face(i, j)];
    let w = other.normal(state);
    let (mut sum, mut weight) = (0.0, 0.0);
    for c in [i.wrapping_sub(1), i] {
        if c >= axis.nn {
            continue;
        }
        let h = state.h[axis.cell(c, j)];
        for row in [j, j + 1] {
            let mut v = w[other.face(row, c)];
            let mut theta = face(case, &state.h, other, row, c).theta;
            if row == 0 || row == axis.nt {
                let inward = if row == 0 { 1.0 } else { -1.0 };
                match other.ends(case)[usize::from(row > 0)] {
                    Edge::Wall => (v, theta) = (0.0, h / 2.0),
                    Edge::Discharge { q, speed } => {
                        (v, theta) = (inward * inflow_speed(q, speed, h), h / 2.0);
                    }
                    Edge::Level { .. } | Edge::Free => {}
                }
            }
            sum += theta * v;
            weight += theta;
        }
    }
    let mean = if weight > 0.0 { sum / weight } else { 0.0 };
    u.hypot(mean)
}

/// Energy of SOCLE.md, without dx, and a magnitude for relative comparisons.
pub fn energy(case: &Case, state: &State) -> (f64, f64) {
    let mut kinetic = 0.0;
    for axis in &Axis::both(case) {
        for j in 0..axis.nt {
            for i in 0..=axis.nn {
                let f = face(case, &state.h, axis, i, j);
                if f.mom {
                    kinetic += f.theta * axis.normal(state)[axis.face(i, j)].powi(2) / 2.0;
                }
            }
        }
    }
    let (mut potential, mut magnitude) = (0.0, kinetic);
    for (h, b) in state.h.iter().zip(&case.bed) {
        let p = G * h * h / 2.0 + G * h * b;
        potential += p;
        magnitude += p.abs();
    }
    (kinetic + potential, magnitude)
}

/// Along-flow momentum flux of one cell and its dissipation, without lambda.
/// An interval only where SOCLE.md leaves a wall face mass open.
#[derive(Clone, Copy)]
pub struct Transport {
    pub low: f64,
    pub high: f64,
    pub loss_low: f64,
    pub loss_high: f64,
}

/// Cell next to a discharge side; big and the velocities are along the axis,
/// sign is +1 at the low end. The loss closes the kinetic energy brought in.
fn discharge(big: f64, inner: f64, sign: f64, q: f64, u_in: f64) -> Transport {
    let entering = big * sign;
    let (t, loss) = if entering > 0.0 {
        let carried = sign * u_in * (q / entering).min(1.0).sqrt();
        let kinetic = q * u_in * u_in - entering * carried * carried;
        (
            big * carried,
            (entering * (inner - carried).powi(2) + kinetic) / 2.0,
        )
    } else {
        // What G takes back to the boundary leaves the balance too.
        (
            big * inner,
            (q * u_in * u_in - entering * inner * inner) / 2.0,
        )
    };
    Transport {
        low: t,
        high: t,
        loss_low: loss,
        loss_high: loss,
    }
}

pub fn transport(
    case: &Case,
    state: &State,
    flux: &[f64],
    axis: &Axis,
    i: usize,
    j: usize,
) -> Transport {
    let (fl, fr) = (axis.face(i, j), axis.face(i + 1, j));
    let (um, up) = (axis.normal(state)[fl], axis.normal(state)[fr]);
    let big = (flux[fl] + flux[fr]) / 2.0;
    let k = axis.cell(i, j);
    let [lo_end, hi_end] = axis.ends(case);
    if let (0, Edge::Discharge { q, speed }) = (i, lo_end) {
        return discharge(big, up, 1.0, q, inflow_speed(q, speed, state.h[k]));
    }
    if let (true, Edge::Discharge { q, speed }) = (i + 1 == axis.nn, hi_end) {
        return discharge(big, um, -1.0, q, inflow_speed(q, speed, state.h[k]));
    }
    let thetas = |wall: f64| {
        [i, i + 1].map(|n| {
            let f = face(case, &state.h, axis, n, j);
            if f.mom { f.theta } else { wall * state.h[k] }
        })
    };
    let [s0, s1] = case.sigma;
    let d = up - um;
    let u2 = (um * um).max(up * up);
    let one = |wall: f64| {
        let [a, b] = thetas(wall);
        let froude = if u2 > 0.0 { u2 / (G * a.min(b)) } else { 0.0 };
        let sigma = ((froude - s0) / (s1 - s0)).clamp(0.0, 1.0);
        let t = big * (um + up) / 2.0 - big.abs() / 2.0 * (d.min(0.0) + sigma * d.max(0.0));
        let loss = big.abs() / 2.0 * (d.min(0.0).powi(2) + sigma * d.max(0.0).powi(2));
        (t, loss)
    };
    let ((ta, da), (tb, db)) = (one(0.5), one(1.0));
    Transport {
        low: ta.min(tb),
        high: ta.max(tb),
        loss_low: da.min(db),
        loss_high: da.max(db),
    }
}

/// Transverse mass flux carrying the velocity of face column i across the row
/// interface k, domain sides included. Ghost cells contribute nothing, which
/// keeps dual mass exact.
pub fn cross(flux: &[f64], axes: &[Axis; 2], a: usize, i: usize, k: usize) -> f64 {
    let (axis, other) = (&axes[a], &axes[1 - a]);
    let mut sum = 0.0;
    if i > 0 {
        sum += flux[other.face(k, i - 1)];
    }
    if i < axis.nn {
        sum += flux[other.face(k, i)];
    }
    sum / 2.0
}

/// Velocities below and above the row interface k. Outside the domain the
/// parallel velocity is zero: water enters without any.
pub fn across(u: &[f64], axis: &Axis, i: usize, k: usize) -> (f64, f64) {
    let below = if k > 0 { u[axis.face(i, k - 1)] } else { 0.0 };
    let above = if k < axis.nt { u[axis.face(i, k)] } else { 0.0 };
    (below, above)
}

//! Bed pressure on cell corners: S q = r with S = sum_c G_c^T G_c / h_c.
//! S behaves like 1 - (h/2)^2 Laplacian, so its reach is about half a depth
//! and the iteration count depends on h/dx, never on the length of the domain.

/// One enriched cell. Corners are ordered W-S, E-S, W-N, E-N.
pub struct Cell {
    pub c: usize,
    pub n: [usize; 4],
    pub gx: [f64; 4],
    pub gy: [f64; 4],
    pub ih: f64,
    /// Same for the vertical momentum, with its added inertia.
    pub iw: f64,
    pub hg: f64,
}

pub fn apply(cells: &[Cell], extra: &[f64], q: &[f64], out: &mut [f64]) {
    for i in 0..q.len() {
        out[i] = extra[i] * q[i];
    }
    for e in cells {
        let v = [q[e.n[0]], q[e.n[1]], q[e.n[2]], q[e.n[3]]];
        let (mut fx, mut fy, mut m) = (0.0, 0.0, 0.0);
        for i in 0..4 {
            fx += e.gx[i] * v[i];
            fy += e.gy[i] * v[i];
            m += 0.25 * v[i];
        }
        fx *= e.ih;
        fy *= e.ih;
        m *= e.iw;
        // The averaged gradient cannot see a checkerboard. Penalise it, O(dx^2).
        let g = e.hg * (v[0] - v[1] - v[2] + v[3]);
        for i in 0..4 {
            out[e.n[i]] += e.gx[i] * fx + e.gy[i] * fy + 0.25 * m + if i % 3 == 0 { g } else { -g };
        }
    }
}

/// Jacobi-preconditioned conjugate gradients. Inactive unknowns have dinv = 0.
pub fn cg(
    cells: &[Cell],
    extra: &[f64],
    dinv: &[f64],
    r0: &[f64],
    q: &mut [f64],
    w: &mut [Vec<f64>; 4],
) -> usize {
    let [r, z, p, s] = w;
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let goal: f64 =
        r0.iter().zip(dinv).map(|(x, d)| x * x * d).sum::<f64>() * 1e-12 + 1e-20 * q.len() as f64; // The floor is about 1e-9 m2/s2 of pressure.
    apply(cells, extra, q, s);
    for i in 0..q.len() {
        r[i] = if dinv[i] > 0.0 { r0[i] - s[i] } else { 0.0 };
        z[i] = r[i] * dinv[i];
        p[i] = z[i];
    }
    let mut rz = dot(r, z);
    for k in 0..2000 {
        if rz <= goal || rz < 1e-300 {
            return k;
        }
        apply(cells, extra, p, s);
        for i in 0..s.len() {
            if dinv[i] == 0.0 {
                s[i] = 0.0;
            }
        }
        let al = rz / dot(p, s);
        for i in 0..q.len() {
            q[i] += al * p[i];
            r[i] -= al * s[i];
            z[i] = r[i] * dinv[i];
        }
        let nz = dot(r, z);
        let be = nz / rz;
        rz = nz;
        for i in 0..q.len() {
            p[i] = z[i] + be * p[i];
        }
    }
    panic!("pressure solve did not converge");
}

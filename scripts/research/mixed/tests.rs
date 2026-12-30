//! Small controls only. Dense reference algebra is deliberately separate from factorization.
use super::*;

fn integral(a: &[f64], b: &[f64], derivative: bool) -> f64 {
    let mut value = 0.0;
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            if derivative {
                if i * j > 0 {
                    value += x * y * (i * j) as f64 / (i + j - 1) as f64;
                }
            } else {
                value += x * y / (i + j + 1) as f64;
            }
        }
    }
    value
}
fn dense(l: &Layout, alpha: f64) -> Vec<Vec<f64>> {
    let basis = [vec![0.0, 1.0], vec![0.0, -0.5, 0.0, 0.5]];
    let mut a = vec![vec![0.0; l.size]; l.size];
    let n = l.mask.len();
    for i in 0..n {
        for b in 0..l.mask[i] {
            for c in 0..l.mask[i] {
                a[l.offsets[i] + b][l.offsets[i] + c] += integral(&basis[b], &basis[c], true);
            }
        }
        let faces = [i, (i + 1) % n];
        for (side, &f) in faces.iter().enumerate() {
            for (other, &g) in faces.iter().enumerate() {
                let sign = if side == other { 1.0 } else { -1.0 };
                for b in 0..l.mask[f] {
                    for c in 0..l.mask[g] {
                        let v = integral(&basis[b], &basis[c], false)
                            + if b == 0 && c == 0 { alpha } else { 0.0 };
                        a[l.offsets[f] + b][l.offsets[g] + c] += sign * v / (H * H);
                    }
                }
            }
        }
    }
    a
}
fn solve(mut a: Vec<Vec<f64>>, mut x: Vec<f64>) -> Vec<f64> {
    for i in 0..x.len() {
        assert!(a[i][i] > 0.0);
        for j in i + 1..x.len() {
            let q = a[j][i] / a[i][i];
            for k in i + 1..x.len() {
                a[j][k] -= q * a[i][k];
            }
            x[j] -= q * x[i];
        }
    }
    for i in (0..x.len()).rev() {
        for j in i + 1..x.len() {
            x[i] -= a[i][j] * x[j];
        }
        x[i] /= a[i][i];
    }
    x
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-13, "{a:.17e} != {b:.17e}");
}
fn energy(l: &Layout, s: &State, m: &[Vec<f64>]) -> f64 {
    let kinetic: f64 = (0..l.size)
        .map(|i| {
            (0..l.size)
                .map(|j| s.psi[i] * m[i][j] * s.psi[j])
                .sum::<f64>()
        })
        .sum();
    (kinetic + s.eta.iter().map(|x| x * x).sum::<f64>()) * H / 2.0
}
#[test]
fn cyclic_general_rhs_and_constrained_launch() {
    for case in ["small-a", "small-b", "small-one", "small-cubic", "constant"] {
        let (l, _) = layout(case).unwrap();
        for alpha in [0.0, HALF * HALF] {
            let a = dense(&l, alpha);
            let rhs: Vec<_> = (0..l.size).map(|i| ((i + 1) as f64).sin()).collect();
            let expected = solve(a, rhs.clone());
            let mut actual = rhs;
            Factor::new(l.matrix(alpha)).solve(&mut actual);
            for (x, y) in actual.iter().zip(expected) {
                close(*x, y);
            }
        }
        let mut s = State::new(&l, case);
        let a = dense(&l, 0.0);
        let shapes: Vec<_> = (0..l.mask.len())
            .filter(|&i| l.mask[i] == 2)
            .map(|i| l.offsets[i] + 1)
            .collect();
        let rhs: Vec<_> = shapes
            .iter()
            .map(|&i| -(0..l.size).map(|j| a[i][j] * s.psi[j]).sum::<f64>())
            .collect();
        let sub = shapes
            .iter()
            .map(|&i| shapes.iter().map(|&j| a[i][j]).collect())
            .collect();
        let expected = solve(sub, rhs);
        l.initialize(&mut s.psi);
        for (&j, x) in shapes.iter().zip(expected) {
            close(s.psi[j], x);
        }
    }
}
#[test]
fn eight_steps_pressure_energy_and_stationarity() {
    for case in ["small-a", "small-b", "small-one", "small-cubic", "constant"] {
        let (l, _) = layout(case).unwrap();
        let m = dense(&l, 0.0);
        let a = dense(&l, HALF * HALF);
        let mut s = State::new(&l, case);
        l.initialize(&mut s.psi);
        let e0 = energy(&l, &s, &m);
        let mass0: f64 = s.eta.iter().sum();
        let mut factor = Factor::new(l.matrix(HALF * HALF));
        let mut pressure = vec![0.0; 36];
        for _ in 0..8 {
            let eta = s.eta.clone();
            let psi = s.psi.clone();
            let mut rhs = vec![0.0; l.size];
            let pred: Vec<_> = (0..12)
                .map(|i| eta[i] - HALF * (psi[l.offsets[(i + 1) % 12]] - psi[l.offsets[i]]) / H)
                .collect();
            for i in 0..12 {
                rhs[l.offsets[i]] = (pred[(i + 11) % 12] - pred[i]) / H;
            }
            let acc = solve(a.clone(), rhs);
            s.step(&l, &mut factor, &mut pressure);
            for i in 0..l.size {
                close(s.psi[i], psi[i] + DT * acc[i]);
            }
            for i in 0..12 {
                let j = (i + 1) % 12;
                close(
                    s.eta[i],
                    eta[i]
                        - DT / H
                            * (psi[l.offsets[j]] - psi[l.offsets[i]]
                                + HALF * (acc[l.offsets[j]] - acc[l.offsets[i]])),
                );
                close(
                    pressure[3 * i] + pressure[3 * i + 1] + pressure[3 * i + 2],
                    (eta[i] + s.eta[i]) / 2.0,
                );
                for y in [0.0, 0.13, 0.47, 0.91, 1.0] {
                    let gradient =
                        2.0 * pressure[3 * i + 1] * y + 4.0 * pressure[3 * i + 2] * y.powi(3);
                    let diff = l.divergence(&acc, i, 0) * y
                        + l.divergence(&acc, i, 1) * (y.powi(3) - y) / 2.0;
                    close(gradient, diff);
                }
            }
            close(s.eta.iter().sum(), mass0);
            assert!((energy(&l, &s, &m) / e0 - 1.0).abs() < 1e-12);
            for face in 0..12 {
                if l.mask[face] == 2 {
                    let i = l.offsets[face] + 1;
                    close((0..l.size).map(|j| m[i][j] * s.psi[j]).sum(), 0.0);
                }
            }
        }
    }
}
#[test]
fn frozen_layout_counts() {
    let (m, steps) = layout("mixed").unwrap();
    assert_eq!(steps, 7168);
    assert_eq!(m.size, 14849);
    assert_eq!(m.mask.iter().filter(|&&d| d == 1).count(), 1535);
    for i in [0, 2720, 4256, 8191] {
        assert_eq!(m.mask[i], 2);
    }
}

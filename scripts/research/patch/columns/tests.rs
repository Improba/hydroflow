use super::{Columns, DT, DX, Profile};
use crate::profiles::{expand, restrict};

// Integrate the weak residual directly against each native nodal hat.
// Simpson's rule on quarters is exact for products of these linear traces.
fn check(orders: &[usize], periodic: bool, x: &[Profile], pressure: Option<(&[f64], bool)>) {
    let n = orders.len() - 1;
    assert_eq!(x[n], x[0]);
    if !periodic {
        assert_eq!(x[0], [0.; 4]);
    }
    for j in usize::from(!periodic)..n {
        let p = orders[j];
        if p == 2 {
            assert_eq!(x[j], expand(restrict(x[j])));
        }
        let left = if j == 0 { n - 1 } else { j - 1 };
        let face = |i: usize, k: usize| if k == 0 { 0. } else { x[i][k - 1] };
        let lap = |k| (2. * face(j, k) - face(left, k) - face(j + 1, k)) / (DX * DX);
        for node in 1..=p - usize::from(pressure.is_none()) {
            let hat = |k: usize| (1. - (node as f64 - k as f64 * p as f64 / 4.).abs()).max(0.);
            let mut residual = 0.;
            for k in 0..4 {
                let (a, b) = (hat(k), hat(k + 1));
                let (c, d) = (lap(k), lap(k + 1));
                residual += 4. * (b - a) * (face(j, k + 1) - face(j, k));
                residual += (a * c + (a + b) * (c + d) + b * d) / 24.;
            }
            if let Some((eta, midpoint)) = pressure {
                residual -= hat(4) * (eta[left] - eta[j]) / DX;
                if midpoint {
                    residual += hat(4) * DT * DT * lap(4) / 4.;
                }
            }
            assert!(
                residual.abs() < 1e-11,
                "face {j}, node {node}, residual {residual}"
            );
        }
    }
}

#[test]
fn native_residuals_and_boundaries() {
    for orders in [
        vec![2, 4, 2],
        vec![2; 9],
        vec![4; 9],
        vec![2, 4, 4, 2, 2, 4, 2, 2, 2],
        vec![4, 2, 4, 4, 2, 2, 4, 4, 4],
    ] {
        for periodic in [false, true] {
            let n = orders.len() - 1;
            let mut solver = Columns::new(&orders, periodic);
            assert!(solver.bytes() > 0);
            let mut q: Vec<_> = (0..=n).map(|k| (0.8 * k as f64 + 0.2).cos()).collect();
            if !periodic {
                q[0] = 0.;
            }
            q[n] = q[0];
            let mut x = vec![[f64::NAN; 4]; n + 1];
            solver.initialize(&q, &mut x);
            for j in 0..=n {
                assert_eq!(x[j][3], q[j]);
            }
            check(&orders, periodic, &x, None);
            for midpoint in [false, true, false] {
                solver.acceleration(&q[..n], midpoint, &mut x);
                check(&orders, periodic, &x, Some((&q[..n], midpoint)));
            }
        }
    }
}

#[test]
fn constant_discharge_and_surface() {
    let orders = [2, 2, 4, 4, 2, 2, 2];
    let mut x = [[0.; 4]; 7];
    for periodic in [true, false] {
        let mut solver = Columns::new(&orders, periodic);
        let q = if periodic { 1. } else { 0. };
        solver.initialize(&[q; 7], &mut x);
        for row in x {
            for (k, v) in row.into_iter().enumerate() {
                assert!((v - q * (k + 1) as f64 / 4.).abs() < 1e-11);
            }
        }
        for midpoint in [true, false] {
            solver.acceleration(&[1.; 6], midpoint, &mut x);
            assert_eq!(x, [[0.; 4]; 7]);
        }
    }
}

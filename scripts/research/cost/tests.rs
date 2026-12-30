//! Lightweight checks. The external replay tests numerical accuracy on full histories.

use super::*;

#[test]
fn require_exact_arguments() {
    let parse = |s: &str| {
        let args: Vec<_> = s.split_whitespace().map(OsString::from).collect();
        Request::parse(&args).is_some()
    };
    assert!(parse("lower O reduced 0 out"));
    assert!(parse("original W quintic 0 out"));
    assert!(parse("crossing W cubic 0 out"));
    assert!(parse("higher O cubic 0 out"));
    for input in [
        "lower O reduced out",
        "lower O reduced 0 out extra",
        "lower O reduced 0.0 out",
        "lower O reduced -0 out",
        "lower O reduced 1 out",
        "lower O reduced NaN out",
        "lower O reduced false out",
        "unknown O reduced 0 out",
        "lower unknown reduced 0 out",
        "lower O unknown 0 out",
    ] {
        assert!(!parse(input), "{input}");
    }
}

fn check<const N: usize>(column: Column<N>, periodic: bool) {
    let n = 16;
    let factor = |alpha| Factor::new(n, periodic, column.k, column.g, alpha);
    let mut midpoint = factor(HALF * HALF);
    let mut endpoint = factor(0.0);
    let mut state = State {
        eta: vec![0.25; n],
        psi: vec![[0.0; N]; n + 1],
        acceleration: vec![[f64::NAN; N]; n + 1],
        predictor: vec![f64::NAN; n],
    };
    let mut row = vec![[0; 8]; 1 + 3 * n];
    let mut data = Vec::new();
    for _ in 0..SAVE {
        state.step(&mut midpoint);
    }
    state
        .save(SAVE, &mut endpoint, column.integrals, &mut row, &mut data)
        .unwrap();
    let expected: Vec<u8> = std::iter::once(0.125_f64)
        .chain(vec![0.25; n])
        .chain(vec![0.0; n])
        .chain(vec![0.25; n])
        .flat_map(f64::to_le_bytes)
        .collect();
    assert_eq!(data, expected);
    assert_eq!(midpoint.solves, SAVE);
    assert_eq!(endpoint.solves, 1);

    // Nonconstant elevation must accelerate interior faces. The periodic seam
    // also responds, whereas both wall profiles stay exactly zero.
    state.eta[0] = 1.0;
    state.step(&mut midpoint);
    assert!(state.psi[1][0] > 0.0);
    assert_eq!(state.psi[0], state.psi[n]);
    if periodic {
        assert!(state.psi[0][0] < 0.0);
    } else {
        assert_eq!(state.psi[0], [0.0; N]);
    }
    state.psi[1][1] = f64::INFINITY;
    assert!(
        state
            .save(SAVE, &mut endpoint, column.integrals, &mut row, &mut data)
            .is_err()
    );
    assert_eq!(data, expected);
}

#[test]
fn equilibrium_boundaries_and_records() {
    for periodic in [false, true] {
        check(Column::pair(0.0), periodic);
        check(Column::pair(LAMBDA), periodic);
        check(Column::quintic(), periodic);
    }
}

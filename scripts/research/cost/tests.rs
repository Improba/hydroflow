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
        "lower O one 0 out",
        "original W one 0 out",
        "spacing W one 0 out",
        "spacing W cubic 0 out",
        "spacing O one out",
        "spacing O one -0 out",
        "spacing O one 1 out",
        "spacing O one NaN out",
        "spacing-faces W cubic 0 out",
        "spacing-faces O cubic out",
        "spacing-faces O cubic 0.0 out",
        "spacing-faces O cubic 1 out",
    ] {
        assert!(!parse(input), "{input}");
    }
}

#[test]
fn spacing_requests_use_the_frozen_periodic_grid() {
    for (name, faces_only) in [("spacing", false), ("spacing-faces", true)] {
        for space in ["one", "reduced", "cubic", "quintic"] {
            let args = [name, "O", space, "0", "out"].map(OsString::from);
            let (request, path) = Request::parse(&args).unwrap();
            assert_eq!(request.faces_only, faces_only);
            assert!(request.periodic);
            assert_eq!(request.packet.cells(true), 8192);
            let steps = (request.packet.end(true) / DT) as usize;
            assert_eq!(steps, 7168);
            assert_eq!(steps / SAVE + 1, 1793);
            assert_eq!(matches!(request.kind, Kind::One), space == "one");
            assert_eq!(path, "out");
        }
    }
}

#[test]
fn spacing_launch_uses_both_bands_at_their_staggered_origins() {
    use std::f64::consts::PI;

    let packet = Packet::parse("spacing").unwrap();
    let (eta, faces) = Column::one().launch(&packet, true);
    let mut expected = [0.0; 2];
    // At x = 10 the face phase is zero. At the following cell centre it is kh/2.
    let bands = [
        (6..=35, 0.25, 1.0 / 16.0),
        (72..=152, 7.0 * PI / 16.0, 0.22),
    ];
    for (modes, centre, sigma) in bands {
        let mut total = 0.0;
        let mut weighted = [0.0; 2];
        for mode in modes {
            let k = f64::from(mode) * PI / 256.0;
            let weight = (-(k - centre).powi(2) / (2.0 * sigma * sigma)).exp();
            let z = k / 32.0;
            weighted[0] += weight * (2.0 * z).sin() / (2.0 * z);
            weighted[1] += weight * (k.tanh() / k).sqrt() * z.tan() / z;
            total += weight;
        }
        for (sum, band) in expected.iter_mut().zip(weighted) {
            *sum += 0.001 * band / total;
        }
    }
    for (actual, expected) in [eta[160], faces[160][0]].into_iter().zip(expected) {
        assert!(((actual - expected) / 0.001).abs() <= 1e-10);
    }
    assert_eq!(faces[8192], faces[0]);
}

#[test]
fn spacing_face_dump_is_little_endian_and_includes_the_seam() {
    let args = ["spacing-faces", "O", "quintic", "0", "out"].map(OsString::from);
    let (request, _) = Request::parse(&args).unwrap();
    let column = Column::quintic();
    let (_, faces) = column.launch(&request.packet, true);
    let mut data = Vec::new();
    save_launch_faces(&request, &column, &mut data).unwrap();
    assert_eq!(data.len(), 8193 * 3 * 8);
    assert_eq!(&data[..24], &data[8192 * 24..]);
    for (bytes, value) in data.chunks_exact(8).zip(faces.into_iter().flatten()) {
        assert_eq!(bytes, value.to_le_bytes().as_slice());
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
    state.psi[1][N - 1] = f64::INFINITY;
    assert!(
        state
            .save(SAVE, &mut endpoint, column.integrals, &mut row, &mut data)
            .is_err()
    );
    assert_eq!(data, expected);
}

#[test]
fn equilibrium_boundaries_and_records() {
    check(Column::one(), true);
    for periodic in [false, true] {
        check(Column::pair(0.0), periodic);
        check(Column::pair(LAMBDA), periodic);
        check(Column::quintic(), periodic);
    }
}

use super::*;
use crate::execution::wet::{Summary, trace};
use crate::model::parse_case;

const CASE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../validation/cases/a03-conservation-volume/case.toml"
));

#[test]
fn water_column_uses_the_registered_island_bed_disc_and_manning_source() {
    let case = parse_case(CASE).unwrap();
    let study = cases::column(&case).unwrap().study;
    assert_eq!((study.nx, study.ny, study.stop), (64, 64, Stop::Steps(500)));
    assert_eq!(study.h.iter().filter(|&&h| h > 0.0).count(), 316);
    assert_eq!(study.bed[44 + 10 * 64], 2.5);
    assert_eq!(study.h[44 + 10 * 64], 0.0);
    assert_eq!(study.h[21 + 20 * 64], 0.0);
    assert_eq!(study.h[22 + 20 * 64] + study.bed[22 + 20 * 64], 4.0);
    assert!(study.qx.iter().chain(&study.qy).all(|x| x.to_bits() == 0));
    assert!(
        study
            .resolved_manning()
            .unwrap()
            .unwrap()
            .iter()
            .all(|&n| n == 0.03)
    );
    let friction = study.manning.unwrap();
    assert_eq!(friction.default.n, 0.03);
    assert!(friction.default.source.contains(A03));
}

fn record(bytes: &mut Vec<u8>, step: u64, elapsed: f64, study: &StudyRun, depth: &[f64]) {
    bytes.extend(step.to_le_bytes());
    bytes.extend(elapsed.to_le_bytes());
    for value in depth.iter().chain(&study.study.qx).chain(&study.study.qy) {
        bytes.extend(value.to_le_bytes());
    }
}

#[test]
fn rejects_nonfinite_and_truncated_traces_and_detects_transient_imbalance() {
    let case = parse_case(CASE).unwrap();
    let mut run = cases::column(&case).unwrap();
    run.study.stop = Stop::Steps(3);
    let mut bytes = Vec::new();
    let initial = run.study.h.clone();
    let mut faulty = initial.clone();
    record(&mut bytes, 0, 0.0, &run, &initial);
    faulty[7] = -0.5;
    faulty[8] = 0.5;
    record(&mut bytes, 1, 0.25, &run, &faulty);
    faulty[8] = 0.0;
    record(&mut bytes, 2, 0.5, &run, &faulty);
    record(&mut bytes, 3, 0.75, &run, &initial);
    let summary = Summary {
        boundary_balance: None,
        requested_threads: None,
        effective_threads: None,
        steps: 3,
        elapsed_s: 0.75,
    };
    let mut volume = Conservation::default();
    let (frame, _) = trace::decode(
        bytes.as_slice(),
        &run.study,
        &summary,
        3,
        |step, _, frame| volume.observe(step, frame, 1.0),
    )
    .unwrap();
    assert_eq!(frame.h, initial);
    assert_eq!(volume.max_drift_step, 2);
    assert!(volume.max_relative_volume_drift > 1e-11);
    let violation = volume.negative_depth.unwrap();
    assert_eq!(
        (violation.step, violation.cell, violation.magnitude_m),
        (1, 7, 0.5)
    );

    let truncated = &bytes[..bytes.len() - 1];
    let failure = trace::decode(truncated, &run.study, &summary, 3, |_, _, _| Ok(())).unwrap_err();
    assert!(failure.contains("complete trace record for step 3"));

    let record_bytes = 16 + 24 * initial.len();
    let bad_momentum = record_bytes + 16 + 8 * (2 * initial.len() + 42);
    bytes[bad_momentum..bad_momentum + 8].copy_from_slice(&f64::NAN.to_le_bytes());
    let failure =
        trace::decode(bytes.as_slice(), &run.study, &summary, 3, |_, _, _| Ok(())).unwrap_err();
    assert!(failure.contains("step 1 has nonfinite qy at cell 42"));
}

/// Supply the application diagnostic cross-check with the exact frozen input.
/// The science runner still evaluates the independent trace separately.
#[test]
#[ignore = "local diagnostic replay, writes .work/a03.json"]
fn export_water_column_for_diagnostics() {
    use std::io::Write;
    let study = cases::column(&parse_case(CASE).unwrap()).unwrap().study;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.work/a03.json");
    let bytes = serde_json::to_vec(&study).unwrap();
    let mut file = std::fs::File::create_new(path).unwrap();
    file.write_all(&bytes).unwrap();
    println!("A03 study SHA-256 {}", sha256(&bytes));
}

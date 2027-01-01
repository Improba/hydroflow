use super::{decode as decode_with_cap, *};
use crate::execution::{sha256, wet::invariants::AllSteps};

const SUMMARY: Summary = Summary {
    boundary_balance: None,
    requested_threads: None,
    effective_threads: None,
    steps: 2,
    elapsed_s: 0.75,
};
const CELLS: usize = 4;
const RECORD_BYTES: usize = HEADER_BYTES + 24 * CELLS;

fn decode(
    bytes: &[u8],
    input: &HydraulicStudy,
    summary: &Summary,
    mut observe: impl FnMut(&Frame),
) -> Result<(Frame, String), String> {
    decode_with_cap(bytes, input, summary, MAX_STEPS, |_, _, frame| {
        observe(frame);
        Ok(())
    })
}

fn study(stop: Stop) -> HydraulicStudy {
    HydraulicStudy {
        schema_version: 1,
        nx: 2,
        ny: 2,
        dx: 1.0,
        dy: 1.0,
        gravity: 9.81,
        cfl: 0.9,
        dry_depth: 1e-6,
        bed: vec![0.0; CELLS],
        h: vec![2.0; CELLS],
        qx: vec![0.0; CELLS],
        qy: vec![0.0; CELLS],
        structures: vec![],
        division: None,
        stop,
        manning: None,
        scheme: None,
        boundaries: None,
    }
}

fn record(index: u64, time: f64, h: [f64; CELLS], qx: [f64; CELLS], qy: [f64; CELLS]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend(index.to_le_bytes());
    bytes.extend(time.to_le_bytes());
    for value in h.into_iter().chain(qx).chain(qy) {
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

fn fixture() -> Vec<u8> {
    let quiet = [0.0; CELLS];
    [
        record(0, 0.0, [2.0; CELLS], quiet, quiet),
        record(1, 0.5, [2.0, 3.0, 2.0, 2.0], [3.0; CELLS], [4.0; CELLS]),
        record(2, 0.75, [2.0; CELLS], quiet, quiet),
    ]
    .concat()
}

#[test]
fn all_steps_capture_a_transient_fault_even_when_the_final_state_recovers() {
    let input = study(Stop::Time(0.75));
    let bytes = fixture();
    let mut lake = AllSteps::Lake {
        stage: 2.0,
        surface: 0.0,
        discharge: 0.0,
        island: None,
    };
    let mut disk = AllSteps::Symmetry {
        transpose: 0.0,
        mirror_x: 0.0,
        mirror_y: 0.0,
    };
    let mut observed = 0;
    let (frame, hash) = decode_with_cap(
        bytes.as_slice(),
        &input,
        &SUMMARY,
        MAX_STEPS,
        |step, time, frame| {
            assert_eq!(step, observed);
            assert_eq!(time, [0.0, 0.5, 0.75][step as usize]);
            lake.observe(&input, step, frame);
            disk.observe(&input, step, frame);
            observed += 1;
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(observed, 3);
    assert_eq!(frame.h, input.h);
    assert_eq!(frame.qx, input.qx);
    assert_eq!(frame.qy, input.qy);
    assert_eq!(hash, sha256(&bytes));
    assert_eq!(
        lake.metrics()
            .iter()
            .map(|metric| metric.value)
            .collect::<Vec<_>>(),
        [1.0, 5.0]
    );
    assert_eq!(
        disk.metrics()
            .iter()
            .map(|metric| metric.value)
            .collect::<Vec<_>>(),
        [1.0, 1.0, 1.0]
    );
}

#[test]
fn rejects_missing_and_duplicate_updates() {
    let input = study(Stop::Steps(2));
    let bytes = fixture();
    let missing = [&bytes[..RECORD_BYTES], &bytes[2 * RECORD_BYTES..]].concat();
    let duplicate = [&bytes[..2 * RECORD_BYTES], &bytes[RECORD_BYTES..]].concat();
    for (invalid, message) in [
        (missing.as_slice(), "expected trace step 1, found 2"),
        (duplicate.as_slice(), "expected trace step 2, found 1"),
        (
            &bytes[..bytes.len() - 1],
            "complete trace record for step 2",
        ),
        (&[bytes.as_slice(), &[0u8]].concat(), "trailing bytes"),
    ] {
        assert!(
            decode(invalid, &input, &SUMMARY, |_| {})
                .unwrap_err()
                .contains(message)
        );
    }
}

fn replace_word(offset: usize, word: [u8; 8], expected: &str) {
    let input = study(Stop::Time(0.75));
    let mut invalid = fixture();
    invalid[offset..offset + 8].copy_from_slice(&word);
    let message = decode(invalid.as_slice(), &input, &SUMMARY, |_| {}).unwrap_err();
    assert!(message.contains(expected), "{message}");
}

#[test]
fn rejects_invalid_initialization_and_nonfinite_components() {
    replace_word(0, 1_u64.to_le_bytes(), "expected trace step 0");
    replace_word(8, (-0.0_f64).to_le_bytes(), "initialization at time 0");
    replace_word(
        HEADER_BYTES,
        2.1_f64.to_le_bytes(),
        "initialization differs for h",
    );
    replace_word(
        2 * RECORD_BYTES - 8,
        f64::INFINITY.to_le_bytes(),
        "nonfinite qy at cell 3",
    );
}

#[test]
fn rejects_early_and_inexact_final_times() {
    replace_word(
        RECORD_BYTES + 8,
        0.0_f64.to_le_bytes(),
        "non-increasing time",
    );
    replace_word(RECORD_BYTES + 8, f64::NAN.to_le_bytes(), "nonfinite");
    replace_word(RECORD_BYTES + 8, 0.75_f64.to_le_bytes(), "final time early");
    replace_word(
        2 * RECORD_BYTES + 8,
        0.75_f64.next_down().to_le_bytes(),
        "trace ended at",
    );
    let bytes = fixture();
    let bad_time = Summary {
        elapsed_s: 0.75_f64.next_down(),
        ..SUMMARY
    };
    assert!(
        decode(
            bytes.as_slice(),
            &study(Stop::Time(0.75)),
            &bad_time,
            |_| {}
        )
        .unwrap_err()
        .contains("expected exact final time")
    );
    assert!(
        decode(bytes.as_slice(), &study(Stop::Steps(3)), &SUMMARY, |_| {})
            .unwrap_err()
            .contains("expected 3 steps")
    );
}

#[test]
fn verifies_dry_projection_with_unchanged_depth_and_active_momentum() {
    let mut input = study(Stop::Time(0.75));
    input.h = vec![0.0, input.dry_depth, input.dry_depth.next_up(), 2.0];
    input.qx = vec![1.0, 2.0, 3.0, 4.0];
    input.qy = vec![-1.0, -2.0, -3.0, -4.0];
    let mut bytes = fixture();
    let h = [0.0, input.dry_depth, input.dry_depth.next_up(), 2.0];
    let momenta = [0.0, 0.0, 3.0, 4.0];
    bytes[..RECORD_BYTES].copy_from_slice(&record(0, 0.0, h, momenta, [0.0, 0.0, -3.0, -4.0]));
    assert!(decode(bytes.as_slice(), &input, &SUMMARY, |_| {}).is_ok());
    for (offset, bad_value) in [
        (HEADER_BYTES + 8, 0.0_f64),
        (HEADER_BYTES + 8 * CELLS, -0.0),
        (HEADER_BYTES + 8 * (CELLS + 1), 2.0),
        (HEADER_BYTES + 8 * (CELLS + 2), 0.0),
    ] {
        let mut bad = bytes.clone();
        bad[offset..offset + 8].copy_from_slice(&bad_value.to_le_bytes());
        assert!(
            decode(bad.as_slice(), &input, &SUMMARY, |_| {})
                .unwrap_err()
                .contains("initialization differs")
        );
    }
}

#[test]
fn rejects_an_otherwise_complete_trace_over_the_registered_step_cap() {
    let input = study(Stop::Time(0.75));
    let bytes = fixture();
    let mut observations = 0;
    let error = decode_with_cap(bytes.as_slice(), &input, &SUMMARY, 1, |_, _, _| {
        observations += 1;
        Ok(())
    })
    .unwrap_err();
    assert!(error.contains("2 accepted steps outside 1..=1"));
    assert_eq!(observations, 0);
}

#[test]
fn endpoint_layout_is_explicit_and_never_accepted_as_all_steps() {
    let study = study(Stop::Time(0.75));
    let full = fixture();
    let pair = [&full[..RECORD_BYTES], &full[2 * RECORD_BYTES..]].concat();
    let read =
        |bytes: &[u8]| decode_records(bytes, &study, &SUMMARY, MAX_STEPS, [0, 2], |_, _, _| Ok(()));
    assert_eq!(read(&pair).unwrap().1, sha256(&pair));
    assert!(read(&full).is_err());
    assert!(read(&pair[..pair.len() - 1]).is_err());
    assert!(decode(&pair, &study, &SUMMARY, |_| {}).is_err());
    let mut altered = pair;
    altered[RECORD_BYTES + 8..RECORD_BYTES + 16].copy_from_slice(&0.74_f64.to_le_bytes());
    assert!(read(&altered).is_err());
}

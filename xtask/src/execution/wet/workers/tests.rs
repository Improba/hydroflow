use super::*;
use crate::execution::wet::Summary;
use serde_json::json;

fn fixture() -> (Case, &'static Path) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let case = parse_case(include_str!(
        "../../../../../validation/cases/l08-identite-fils/case.toml"
    ))
    .unwrap();
    (case, root)
}

#[test]
fn replay_uses_the_locked_dry_front_study_and_rejects_missing_or_changed_sources() {
    let (mut case, root) = fixture();
    let (a11, digest, _) = replay_identity(root, &case).unwrap();
    let (study, cap) = basins::a11_replay(root, &a11).unwrap();
    assert_eq!((study.nx, study.ny, cap), (100, 100, 450));
    assert!(study.h.contains(&0.0));
    assert!(study.h.iter().any(|&depth| depth > study.dry_depth));
    assert!(replay_identity(&root.join("xtask"), &case).is_err());
    assert!(check_lock_entry("", &digest).is_err());
    let duplicate = format!("{digest}  {A11_PATH}\n{digest}  {A11_PATH}\n");
    assert!(check_lock_entry(&duplicate, &digest).is_err());
    assert!(check_lock_entry(&format!("wrong  {A11_PATH}\n"), &digest).is_err());

    case.setup
        .as_mut()
        .unwrap()
        .insert("initializer_sha256".into(), "different".into());
    assert!(
        replay_identity(root, &case)
            .unwrap_err()
            .contains("initializer digest mismatch")
    );
    case.setup
        .as_mut()
        .unwrap()
        .insert("replayed_case_sha256".into(), "different".into());
    assert!(
        replay_identity(root, &case)
            .unwrap_err()
            .contains("case digest mismatch")
    );
}

#[test]
fn rejects_fallback_missing_counts_and_incompatible_legacy_response() {
    let old = json!({"steps": 2, "elapsed_s": 1.0});
    let missing: Summary = serde_json::from_value(old.clone()).unwrap();
    assert!(missing.validate_threads(None).is_ok());
    assert!(missing.validate_threads(Some(1)).is_err());
    for (requested, effective) in [
        (json!(8), json!(8)),
        (json!(8), json!(2)),
        (json!(2), json!(8)),
    ] {
        let mut response = old.clone();
        let valid = requested == effective;
        response["requested_threads"] = requested;
        response["effective_threads"] = effective;
        let summary: Summary = serde_json::from_value(response).unwrap();
        assert_eq!(summary.validate_threads(Some(8)).is_ok(), valid);
        assert!(summary.validate_threads(None).is_err());
    }
    for invalid in [json!(null), json!(8.0), json!(-8), json!("8")] {
        let mut response = old.clone();
        response["requested_threads"] = json!(8);
        response["effective_threads"] = invalid;
        assert!(serde_json::from_value::<Summary>(response).is_err());
    }
}

fn frame() -> Frame {
    Frame {
        h: vec![1.0, 2.0],
        qx: vec![3.0, -4.0],
        qy: vec![-0.0, 6.0],
    }
}

#[test]
fn canonical_layout_interleaves_cell_components_and_preserves_signed_zero() {
    let bytes = canonical_state(&frame(), 2).unwrap();
    let mut expected = Vec::new();
    for value in [1.0_f64, 3.0, -0.0, 2.0, -4.0, 6.0] {
        expected.extend(value.to_le_bytes());
    }
    assert_eq!(bytes.len(), 48);
    assert_eq!(bytes, expected);
    let mut altered = frame();
    altered.qy[0] = 0.0;
    let altered_bytes = canonical_state(&altered, 2).unwrap();
    assert_ne!(bytes, altered_bytes);
    assert_ne!(sha256(&bytes), sha256(&altered_bytes));
}

#[test]
fn rejects_nonfinite_values_and_shape_defects_before_comparing_bytes() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut frame = frame();
        frame.qy[1] = bad;
        assert!(
            canonical_state(&frame, 2)
                .unwrap_err()
                .contains("nonfinite")
        );
    }
    let mut ragged = frame();
    ragged.qx.pop();
    assert!(canonical_state(&ragged, 2).is_err());
    assert!(canonical_state(&frame(), 1).is_err());
    assert!(canonical_state(&frame(), 3).is_err());
}

fn run(threads: u32) -> HydraulicRun {
    HydraulicRun {
        run_id: format!("threads-{threads}"),
        nx: 2,
        ny: 1,
        cells: 2,
        steps: 2,
        elapsed_s: 1.0,
        threads,
        cli_duration_s: 0.0,
        trace_duration_s: 0.0,
        study_sha256: "study".into(),
        trace_sha256: "trace".into(),
        intervals: None,
        wetting_probes: Vec::new(),
        input_sha256: None,
        conservation: None,
        boundary_balance: None,
        worker_identity: None,
    }
}

#[test]
fn compares_bytes_directly_and_detects_trace_only_and_provenance_differences() {
    let one = run(1);
    let bytes = canonical_state(&frame(), 2).unwrap();
    let mut candidate = run(2);
    assert_eq!(
        compare(&one, &bytes, &candidate, &bytes).unwrap(),
        (true, true)
    );

    let mut altered = frame();
    altered.qy[0] = 0.0;
    let altered = canonical_state(&altered, 2).unwrap();
    // An apparent hash match never hides different bytes.
    let mismatches = [2, 8]
        .into_iter()
        .filter(|&workers| !compare(&one, &bytes, &run(workers), &altered).unwrap().0)
        .count();
    assert_eq!(mismatches, 2);

    candidate.trace_sha256 = "different intermediate update".into();
    assert_eq!(
        compare(&one, &bytes, &candidate, &bytes).unwrap(),
        (true, false)
    );
    candidate.study_sha256 = "different initializer".into();
    assert!(compare(&one, &bytes, &candidate, &bytes).is_err());
    candidate.study_sha256 = one.study_sha256.clone();
    candidate.elapsed_s = 1.0_f64.next_down();
    assert!(compare(&one, &bytes, &candidate, &bytes).is_err());
}

#[test]
fn legacy_hydraulic_report_omits_all_worker_replay_fields() {
    let json = serde_json::to_value(run(1)).unwrap();
    assert_eq!(json["threads"], 1);
    for key in [
        "requested_threads",
        "effective_threads",
        "final_state_sha256",
        "trace_matches_single_thread",
    ] {
        assert!(json.get(key).is_none());
    }
}

#[test]
fn rejects_a_one_bit_change_in_the_boundary_balance_with_identical_fields() {
    let mut one = run(1);
    let mut eight = run(8);
    let bytes = canonical_state(&frame(), 2).unwrap();
    one.boundary_balance = Some(super::super::BoundaryBalance {
        inflow_m3: 0.0,
        outflow_m3: 1.0,
        backflow_m3: 0.0,
        first_backflow_s: None,
        first_approximate_outflow_s: None,
    });
    eight.boundary_balance = one.boundary_balance.clone();
    assert_eq!(compare(&one, &bytes, &eight, &bytes).unwrap(), (true, true));
    eight.boundary_balance.as_mut().unwrap().outflow_m3 = 1.0_f64.next_up();
    assert_eq!(
        compare(&one, &bytes, &eight, &bytes).unwrap_err(),
        "worker identity: boundary ledger differs"
    );
}

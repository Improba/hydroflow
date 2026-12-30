use super::*;
use crate::execution::{Scratch, wet::HydraulicRun};
use std::os::unix::fs::symlink;

#[test]
fn longitudinal_projection_precedes_absolute_difference() {
    // The pair means are 2 and 4. The signed gaps cancel exactly.
    assert_eq!(estimate(&[3.0, 3.0], &[1.0, 3.0, 2.0, 6.0]), 1.0);
    let frame = Frame {
        h: vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
        qx: vec![2.0; 8],
        qy: vec![-3.0; 8],
    };
    let exact = [[3.5, 0.0], [6.5, 0.0]];
    let x = rows(&frame, true, &exact).unwrap();
    let y = rows(&frame, false, &exact).unwrap();
    assert_eq!(x[2].h_m, [5.0, 6.0]);
    assert_eq!(y[2].h_m, [3.0, 7.0]);
    assert_eq!(y[2].depth_mae_m, 0.5);
    assert_eq!(x[2].depth_mae_m, 1.0);
    assert_eq!(y[2].qx_m2_s, [2.0; 2]);
    assert_eq!(y[2].qy_m2_s, [-3.0; 2]);
    assert!(rows(&frame, true, &exact[..1]).is_err());
}

#[test]
fn shared_bias_hides_error_without_modifying_a_run() {
    let row = |n: usize, h: f64| Row {
        row: 0,
        h_m: vec![h; n],
        qx_m2_s: vec![0.0; n],
        qy_m2_s: vec![0.0; n],
        depth_mae_m: h - 1.0,
    };
    let coarse = row(2, 1.25);
    let fine = row(4, 1.125);
    let exact = [[1.0, 0.0]; 4];
    let actual = compare(&coarse, &fine, &exact, 0.0).unwrap();
    let biased = compare(&coarse, &fine, &exact, 1.0).unwrap();
    assert_eq!(actual.eta_m, 0.125);
    assert_eq!(biased.eta_m, actual.eta_m);
    assert_eq!(biased.fine_error_m, 1.125);
    assert_eq!(fine.h_m, [1.125; 4]);
    assert_eq!(decisions::summary(&[actual])["target_met"], true);
    assert_eq!(decisions::summary(&[biased])["target_met"], false);
    assert!(compare(&fine, &coarse, &exact, 0.0).is_err());
}

#[test]
fn every_tolerance_is_covered_and_acceptance_includes_equality() {
    let scores = [
        Comparison::new(0.5, 3.0).unwrap(),
        Comparison::new(2.0, 1.0).unwrap(),
    ];
    let summary = decisions::summary(&scores);
    assert_eq!(summary["decisions"], 2);
    assert_eq!(summary["abstentions"], 0);
    assert_eq!(summary["target_met"], false);
    let intervals = summary["counts_by_tolerance"].as_array().unwrap();
    assert_eq!(intervals.len(), 4);
    let expected = [
        (0.0, 0, 0, 0),
        (1.0, 1, 1, 1),
        (3.0, 1, 0, 1),
        (4.0, 2, 0, 0),
    ];
    for (i, (lo, count, fa, fr)) in expected.into_iter().enumerate() {
        let span = &intervals[i];
        assert_eq!(span["lower_inclusive_m"], lo);
        assert_eq!(
            span["upper_exclusive_m"],
            json!(expected.get(i + 1).map(|p| p.0))
        );
        assert_eq!(span["accepted"], count);
        assert_eq!(span["false_acceptances"], fa);
        assert_eq!(span["false_rejections"], fr);
    }
    let edges = [
        Comparison::new(0.5, 1.0).unwrap(),
        Comparison::new(2.0, 1.0).unwrap(),
    ];
    assert_eq!(decisions::summary(&edges)["target_met"], true);
    assert_eq!(decisions::summary(&[])["target_met"], false);
    assert!(Comparison::new(f64::INFINITY, 1.0).is_err());
}

#[test]
fn maxima_cannot_rescue_failed_rows_and_zero_error_is_tested_separately() {
    let scores = [
        Comparison::new(0.0, 0.5).unwrap(),
        Comparison::new(1.0, 1.0).unwrap(),
    ];
    let worst = Comparison::maxima(&scores).unwrap();
    assert_eq!(decisions::summary(&[worst])["target_met"], true);
    assert_eq!(decisions::summary(&scores)["target_met"], false);
    let zero = json!(Comparison::new(0.0, 0.0).unwrap());
    assert!(zero["eta_over_error"].is_null());
    assert_eq!(zero["zero_error_invariant_met"], true);
    let miss = json!(Comparison::new(1.0, 0.0).unwrap());
    assert_eq!(miss["zero_error_invariant_met"], false);
    assert_eq!(miss["absolute_difference_m"], 1.0);
}

#[test]
fn all_six_grids_are_bound_to_their_source_and_trace() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let case = crate::model::parse_case(include_str!(
        "../../../../../validation/cases/a12-onde-simple/case.toml"
    ))
    .unwrap();
    let studies = cases::studies(&case).unwrap().unwrap();
    let mut frames = Vec::new();
    let mut outcome = Outcome::default();
    let time = cases::Setup(case.setup.as_ref().unwrap())
        .number("final_time_s")
        .unwrap();
    for input in &studies {
        let s = &input.study;
        frames.push(Frame {
            h: s.h.clone(),
            qx: s.qx.clone(),
            qy: s.qy.clone(),
        });
        outcome.runs.push(Run::Hydraulic(HydraulicRun {
            run_id: input.label.clone(),
            nx: s.nx,
            ny: s.ny,
            cells: s.h.len(),
            steps: 1,
            elapsed_s: time,
            threads: 1,
            cli_duration_s: 0.0,
            trace_duration_s: 0.0,
            study_sha256: sha256(&serde_json::to_vec(s).unwrap()),
            trace_sha256: sha256(input.label.as_bytes()),
            intervals: None,
            wetting_probes: Vec::new(),
            input_sha256: None,
            conservation: None,
            boundary_balance: None,
            worker_identity: None,
        }));
    }
    frames[5].qx[7] = -0.0;
    let report = archive(root, &case, &studies, &frames, &outcome).unwrap();
    let encoded = serde_json::to_vec(&report).unwrap();
    let data: Value = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(data["observed"]["by_row"]["decisions"], 16);
    assert_eq!(data["observed"]["by_pair"]["decisions"], 4);
    assert_eq!(data["observed"]["pairs"][3]["coarse_run_id"], "y-400");
    assert_eq!(data["observed"]["pairs"][3]["fine_run_id"], "y-800");
    assert_eq!(
        data["negative_control"]["analysis"]["common_depth_bias_m"],
        1.0
    );
    assert_eq!(data["runs"][5]["trace_sha256"], sha256(b"y-800"));
    let row = &data["runs"][5]["rows"][3];
    assert_eq!(
        row["qx_m2_s"][1].as_f64().unwrap().to_bits(),
        (-0.0_f64).to_bits()
    );
    assert_eq!(row["qy_m2_s"][280], frames[5].qy[1123]);
    outcome.runs.swap(0, 1);
    assert!(archive(root, &case, &studies, &frames, &outcome).is_err());
    outcome.runs.swap(0, 1);
    let mut changed = case;
    changed.reference.files[1].sha256 = Some("0".repeat(64));
    assert!(archive(root, &changed, &studies, &frames, &outcome).is_err());
}

#[test]
fn writes_are_exclusive_and_confined_to_immediate_work_children() {
    let scratch = Scratch::new().unwrap();
    let root = &scratch.0;
    let work = root.join(".work");
    fs::create_dir(&work).unwrap();
    let path = work.join("result.json");
    write_new(root, Path::new(".work/result.json"), b"keep").unwrap();
    assert!(write_new(root, &path, b"replace").is_err());
    assert_eq!(fs::read(path).unwrap(), b"keep");
    let other = root.join("elsewhere");
    fs::create_dir(&other).unwrap();
    let link = work.join("link");
    symlink(other.join("new"), &link).unwrap();
    assert!(write_new(root, &link, b"").is_err());
    for name in ["elsewhere/new", ".work/../elsewhere/new", ".work/sub/new"] {
        assert!(write_new(root, Path::new(name), b"").is_err());
    }
    fs::rename(&work, root.join("old")).unwrap();
    symlink(&other, &work).unwrap();
    assert!(write_new(root, &work.join("new"), b"").is_err());
    assert!(!other.join("new").exists());
}

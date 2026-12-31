use super::*;
use hydroflow_model::{contract::Count, hydraulic::Scheme, study::Numerics};

fn second_order(threshold: Option<f64>, workers: u32) -> Study {
    let mut kind = json!({"kind": "second_order"});
    if let Some(threshold) = threshold {
        kind["enrichment"] = json!({"threshold": threshold});
    }
    with_scheme(wet_bed(None), kind, workers)
}

fn with_scheme(mut study: Study, kind: Value, workers: u32) -> Study {
    let Numerics::Hydraulic {
        scheme, threads, ..
    } = &mut study.numerics
    else {
        unreachable!();
    };
    *scheme = Some(serde_json::from_value::<Scheme>(kind).unwrap());
    *threads = serde_json::from_value(json!(workers)).unwrap();
    study.validate().unwrap();
    study
}

#[cfg(target_os = "linux")]
#[test]
fn second_order_runs_resume_without_changing_a_bit() {
    check_resume(&second_order(None, 1));
}

#[cfg(target_os = "linux")]
#[test]
fn enriched_runs_resume_without_changing_a_bit() {
    check_resume(&second_order(Some(0.01), 1));
}

#[cfg(target_os = "linux")]
#[test]
fn staggered_runs_resume_without_changing_a_bit() {
    let mut study = wet_bed(None);
    // The scheme needs square cells.
    study.domain.grid.cell_height_m = study.domain.grid.cell_width_m;
    check_resume(&with_scheme(study, json!({"kind": "staggered"}), 1));
}

#[test]
fn schemes_change_the_result_and_workers_do_not() {
    let dir = TestDirectory::new();
    let app = dir.app();
    let depth = |mut study: Study| {
        study.conditions.duration_s = Count::new(2 * PERIOD_S).unwrap();
        let run = TestRun::launch(&app, &study);
        let manifest = app.wait(&run.id, TIMEOUT).unwrap();
        assert_eq!(manifest.state, RunState::Completed, "{manifest:?}");
        let archive = app.archive(&run.id).unwrap();
        artefact(&archive, "fields/depth/c/2/0/0")
            .sha256
            .as_str()
            .to_owned()
    };
    let first = depth(wet_bed(None));
    let plain = depth(second_order(None, 1));
    let rich = depth(second_order(Some(0.0), 1));
    assert!(first != plain && plain != rich && first != rich);
    assert_eq!(plain, depth(second_order(None, 3)));
    assert_eq!(rich, depth(second_order(Some(0.0), 3)));
}

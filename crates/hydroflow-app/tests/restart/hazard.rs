use super::*;
use hydroflow_model::{contract::Count, study::Numerics};

const HAZARD: &str = "hazard/cells.bin";

fn with_hazard(runtime_ms: Option<u32>, workers: u32) -> Study {
    let mut study = wet_bed(runtime_ms);
    let hazard = json!({"depth_thresholds_m": [0.5, 1.2, 1.4]});
    study.outputs.hazard = Some(serde_json::from_value(hazard).unwrap());
    let Numerics::Hydraulic { threads, .. } = &mut study.numerics else {
        unreachable!();
    };
    *threads = Count::new(workers).unwrap();
    study.validate().unwrap();
    study
}

fn finish(run: &TestRun<'_>) -> RunArchive {
    let manifest = run.app.wait(&run.id, TIMEOUT).unwrap();
    assert_eq!(manifest.state, RunState::Completed, "{manifest:?}");
    run.app.archive(&run.id).unwrap()
}

#[cfg(target_os = "linux")]
#[test]
fn hazard_values_survive_interruption_and_worker_counts() {
    let dir = TestDirectory::new();
    let app = dir.app();
    let study = with_hazard(None, 1);
    let partial = TestRun::launch(&app, &study);
    signal_after_first_output(&partial);
    let parent = partial.wait(RunState::Interrupted);
    let resumed = finish(&partial.resume());
    let baseline = finish(&TestRun::launch(&app, &study));
    let threaded = finish(&TestRun::launch(&app, &with_hazard(None, 4)));

    let expected = artefact(&baseline, HAZARD);
    assert_ne!(artefact(&parent, HAZARD), expected);
    assert_eq!(artefact(&resumed, HAZARD), expected);
    assert_eq!(artefact(&threaded, HAZARD), expected);

    // Asking for hazard values changes no other output.
    let plain = finish(&TestRun::launch(&app, &wet_bed(None)));
    assert!(!plain.path().join("hazard").exists());
    assert_eq!(artefact(&plain, MAXIMA), artefact(&baseline, MAXIMA));
    assert_eq!(artefact(&plain, SERIES), artefact(&baseline, SERIES));
    assert!(field_artefacts(&plain).eq(field_artefacts(&baseline)));
}

#[test]
fn resume_rejects_hazard_values_from_another_moment() {
    let dir = TestDirectory::new();
    let app = dir.app();
    let run = TestRun::launch(&app, &with_hazard(Some(1), 1));
    let parent = run.wait(RunState::Interrupted);
    let child = run.resume();
    let later = child.wait(RunState::Interrupted);

    let mut mixed = parent.manifest().clone();
    *mixed
        .artefacts
        .iter_mut()
        .find(|entry| entry.path.as_str() == HAZARD)
        .unwrap() = artefact(&later, HAZARD).clone();
    fs::copy(later.path().join(HAZARD), parent.path().join(HAZARD)).unwrap();
    fs::write(
        parent.path().join(MANIFEST),
        serde_json::to_vec(&mixed).unwrap(),
    )
    .unwrap();
    // The files and their digests agree, but the values belong to a later step.
    app.archive(&run.id).unwrap();
    let error = app.resume(&run.id).unwrap_err().to_string();
    assert!(error.contains("hazard values disagree"), "{error}");
}

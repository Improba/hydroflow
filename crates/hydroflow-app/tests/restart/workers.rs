use super::*;
use hydroflow_model::{contract::Count, study::Numerics};

fn study_with_workers(threads: u32, deadline: Option<u32>) -> Study {
    let mut study = wet_bed(deadline);
    study.conditions.duration_s = Count::new(2 * PERIOD_S).unwrap();
    let Numerics::Hydraulic { threads: count, .. } = &mut study.numerics else {
        unreachable!();
    };
    *count = Count::new(threads).unwrap();
    study
}

fn outputs(archive: &RunArchive) -> Vec<&RunArtefact> {
    archive
        .manifest()
        .artefacts
        .iter()
        .filter(|item| {
            item.kind == ArtefactKind::Field
                || matches!(item.path.as_str(), "series.csv" | "diagnostics/maxima.json")
        })
        .collect()
}

#[test]
fn worker_count_affects_provenance_but_preserves_the_physical_outputs() {
    let dir = TestDirectory::new();
    let app = dir.app();
    let reference = TestRun::launch(&app, &study_with_workers(1, None)).wait(RunState::Completed);
    for workers in [2, 8] {
        let run = TestRun::launch(&app, &study_with_workers(workers, None));
        let manifest = app.wait(&run.id, TIMEOUT).unwrap();
        assert_eq!(manifest.state, RunState::Completed);
        assert_eq!(manifest.engine.threads.get(), workers);
        assert_eq!(manifest.resources.cpu_threads.get(), workers);
        assert_ne!(
            manifest.resolved_study_sha256,
            reference.manifest().resolved_study_sha256
        );
        let other = app.archive(&run.id).unwrap();
        assert_eq!(
            other.manifest().diagnostics,
            reference.manifest().diagnostics
        );
        assert_eq!(outputs(&other), outputs(&reference));
        assert_eq!(
            app.launch(other.study(), LaunchPolicy::Reuse).unwrap(),
            run.id
        );
        println!(
            "{workers} workers: {} matching field and diagnostic artefacts",
            outputs(&other).len()
        );
    }
}

#[test]
fn reloading_a_checkpoint_recreates_the_requested_pool() {
    let dir = TestDirectory::new();
    let app = dir.app();
    let study = study_with_workers(2, Some(1));
    let parent = TestRun::launch(&app, &study);
    let first = app.wait(&parent.id, TIMEOUT).unwrap();
    assert_eq!(first.state, RunState::Interrupted);
    let child = parent.resume();
    let second = app.wait(&child.id, TIMEOUT).unwrap();
    assert!(matches!(
        second.state,
        RunState::Completed | RunState::Interrupted
    ));
    for record in [&first, &second] {
        assert_eq!(record.engine.threads.get(), 2);
        assert_eq!(record.resources.cpu_threads.get(), 2);
    }
    assert!(first.diagnostics.unwrap().step_count < second.diagnostics.unwrap().step_count);
}

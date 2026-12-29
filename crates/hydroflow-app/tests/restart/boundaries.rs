use super::*;

#[test]
fn incompatible_inlet_reports_the_equation_failure_and_keeps_initial_diagnostics() {
    let dir = TestDirectory::new();
    let app = dir.app();
    let mut study = wet_bed(None);
    study.conditions.initial.as_mut().unwrap().qx_m2_s[0] =
        hydroflow_model::contract::Finite::new(100.0).unwrap();
    let run = TestRun::launch(&app, &study);
    let result = run.wait(RunState::Failed);
    let record = result.manifest();
    assert_eq!(record.exit_code.unwrap().0, 1);
    assert_eq!(record.diagnostics.as_ref().unwrap().step_count, 0);
    assert!(
        record
            .warnings
            .iter()
            .any(|w| w.as_str().contains("Review study inputs"))
    );
    assert!(app.events(&run.id).unwrap().iter().any(|e| {
        e.warning
            .as_ref()
            .is_some_and(|w| w.contains("requires subcritical flow") && w.contains("step 1"))
    }));
    assert!(app.resume(&run.id).is_err());
}

#[test]
fn backflow_is_published_as_a_subset_of_inflow() {
    let dir = TestDirectory::new();
    let app = dir.app();
    let mut study = wet_bed(None);
    study.conditions.boundaries[3].condition =
        hydroflow_model::study::BoundaryCondition::Hydraulic {
            value: hydroflow_model::hydraulic::Boundary::Outflow,
        };
    study.conditions.duration_s = hydroflow_model::contract::Count::new(PERIOD_S).unwrap();
    let run = TestRun::launch(&app, &study);
    let result = run.wait(RunState::Completed);
    let record = result.manifest();
    let summary = record.diagnostics.as_ref().unwrap();
    assert!(summary.backflow_m3.get() > 0.0);
    assert_eq!(summary.inflow_m3, summary.backflow_m3);
    assert!(
        record
            .warnings
            .iter()
            .any(|w| w.as_str().contains("backflow_m3"))
    );
    assert!(result.read_series().unwrap().iter().any(|s| {
        s.name == "backflow_m3" && s.elapsed_s == PERIOD_S && s.value == summary.backflow_m3
    }));
}

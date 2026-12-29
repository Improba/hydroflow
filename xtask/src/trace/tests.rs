use crate::model::parse_case;

use super::{control::fixture, *};

const DRY_STRIP: &str =
    include_str!("../../../validation/cases/a06-rupture-fond-sec-invariants/case.toml");
const OSCILLATIONS: &str =
    include_str!("../../../validation/cases/l02-thacker-dix-periodes-invariants/case.toml");
const RATIOS: &str =
    include_str!("../../../validation/cases/l04-pente-uniforme-rapports/case.toml");
const RANDOM: &str = include_str!("../../../validation/cases/l07-robustesse/case.toml");
const SHOCK: &str = include_str!("../../../validation/cases/a05-rupture-fond-mouille/case.toml");
const BUILDING: &str = include_str!("../../../validation/cases/l09-batiment-isole/case.toml");

fn required(case: &str) -> Vec<TraceRequirement> {
    requirements(&parse_case(case).unwrap()).unwrap().unwrap()
}

fn covered(expected: &[TraceRequirement], traces: &[StepTrace]) -> Result<(), String> {
    validate(expected, traces, |_, _| Ok(()))
}

#[test]
fn trace_control_rejects_all_mutations_using_the_frozen_threshold() {
    let case = parse_case(DRY_STRIP).unwrap();
    let controls = run_control(&case).unwrap().unwrap();
    assert_eq!(controls.len(), 10);
    let transient = controls
        .iter()
        .find(|control| control.name == "transient-between-saved-frames")
        .unwrap();
    assert!(transient.failure.contains("min-depth exceeded"));
    assert!(transient.failure.contains("at x step 1"));
}

#[test]
fn trace_covers_both_orientations_with_a_shortened_last_step() {
    let expected = required(DRY_STRIP);
    let mut traces: Vec<_> = expected.iter().rev().map(fixture).collect();
    let mut visited = Vec::new();
    validate(&expected, &traces, |label, step| {
        visited.push((label.to_owned(), step.id, step.time_s, step.dt_s));
        Ok(())
    })
    .unwrap();
    for (records, label) in visited.chunks_exact(4).zip(["x", "y"]) {
        assert_eq!(records[0], (label.into(), 0, 0.0, 0.0));
        assert_eq!(records[3], (label.into(), 3, 6.0, 1.5));
        assert!(records[3].3 < records[2].3);
    }

    // Both the records and counter can agree on an early stop.
    traces[0].steps.pop();
    traces[0].accepted_steps -= 1;
    let error = covered(&expected, &traces).unwrap_err();
    assert!(error.contains("y: Expected final time 6 s, reached 4.5 s"));
}

#[test]
fn trace_extra_steps_and_overshoot_fail_independently_of_the_counter() {
    let expected = required(DRY_STRIP);
    let mut traces: Vec<_> = expected.iter().map(fixture).collect();
    let first = &mut traces[0];
    let mut extra = first.steps.last().unwrap().clone();
    extra.id += 1;
    extra.time_s += extra.dt_s;
    first.steps.push(extra);
    first.accepted_steps += 1;
    assert!(
        covered(&expected, &traces)
            .unwrap_err()
            .contains("overshoots")
    );

    let expected = required(BUILDING);
    let mut trace = fixture(&expected[0]);
    trace.steps.pop();
    trace.accepted_steps -= 1;
    let error = covered(&expected, &[trace]).unwrap_err();
    assert!(error.contains("Expected 40 updates, recorded 39"));
}

#[test]
fn trace_rejects_a_nonfinite_component_outside_the_metric_at_initialization() {
    let expected = required(BUILDING);
    let mut trace = fixture(&expected[0]);
    trace.steps[0].non_finite_count = 1;
    let error = covered(&expected, &[trace]).unwrap_err();
    assert!(error.contains("Nonfinite update at step 0"));
}

#[test]
fn trace_enforces_both_thacker_caps() {
    let expected = required(OSCILLATIONS);
    for (index, label, seconds, cap) in [
        (0, "planar", 44.857014654663736, 45_035),
        (1, "radial", 22.428507327331868, 4_503),
    ] {
        assert_eq!(expected[index].label, label);
        assert_eq!(
            expected[index].end,
            End::Time {
                seconds,
                max_steps: Some(cap)
            }
        );
        let mut traces: Vec<_> = expected.iter().map(fixture).collect();
        traces[index].accepted_steps = cap + 1;
        let error = covered(&expected, &traces).unwrap_err();
        assert_eq!(
            error,
            format!(
                "{label}: {} accepted updates exceed the cap of {cap}",
                cap + 1
            )
        );
    }
}

#[test]
fn trace_requirements_cover_each_ratio_orientation_and_draw() {
    let cases = required(RATIOS);
    assert_eq!(cases.len(), 16);
    assert_eq!(cases[0].label, "x/ratio-0.05");
    assert_eq!(cases[15].label, "y/ratio-20");
    let draws = required(RANDOM);
    assert_eq!(draws.len(), 200);
    assert_eq!(draws[199].label, "draw-199");
    assert_eq!(draws[199].end, End::Steps(2000));
    assert!(requirements(&parse_case(SHOCK).unwrap()).unwrap().is_none());
}

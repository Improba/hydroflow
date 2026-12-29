//! Synthetic runner controls for the trace contract.

use serde::Serialize;

use crate::model::{Case, Threshold};

use super::{AcceptedStep, End, StepTrace, TraceRequirement, requirements, validate};

#[derive(Debug, Serialize)]
pub struct TraceControl {
    pub name: &'static str,
    pub failure: String,
}

type TraceEdit = fn(&mut StepTrace);

pub fn run_control(case: &Case) -> Result<Option<Vec<TraceControl>>, String> {
    let Some(required) = requirements(case)? else {
        return Ok(None);
    };
    let mut traces: Vec<_> = required.iter().map(fixture).collect();
    let mut controls = Vec::new();
    let (metric, threshold) = control_threshold(case)?;
    let evaluate = |traces: &[StepTrace]| check_metric(&required, traces, metric, threshold.value);
    evaluate(&traces).map_err(|error| format!("Conforming trace was rejected: {error}"))?;

    let first = &required[0].label;
    let second_step = format!("{first}: Expected step 1");
    let last = traces.pop().expect("at least one trace is required");
    controls.push(expect_failure(
        "missing-trajectory",
        &format!("Missing trace for {}", last.label),
        evaluate(&traces),
    )?);
    traces.push(last);
    traces.push(fixture(&required[0]));
    controls.push(expect_failure(
        "duplicate-trajectory",
        &format!("Duplicate trace for {first}"),
        evaluate(&traces),
    )?);
    traces.pop();

    let edits: [(&'static str, &str, TraceEdit); 7] = [
        (
            "missing-initialization",
            "Expected initialization",
            |trace| {
                trace.steps.remove(0);
            },
        ),
        ("missing-update", &second_step, |trace| {
            trace.steps.remove(1);
        }),
        ("duplicate-update", "Expected step 2, found 1", |trace| {
            trace.steps.insert(2, trace.steps[1].clone());
        }),
        ("reordered-update", &second_step, |trace| {
            trace.steps.swap(1, 2);
        }),
        ("nonfinite-update", "Nonfinite update at step 1", |trace| {
            trace.steps[1].values[0] = f64::NAN;
        }),
        ("time-gap", "Invalid time increment at step 1", |trace| {
            trace.steps[1].dt_s /= 2.0;
        }),
        ("missing-final-update", "updates, run accepted", |trace| {
            trace.steps.pop();
        }),
    ];
    for (name, reason, edit) in edits {
        traces[0] = fixture(&required[0]);
        edit(&mut traces[0]);
        controls.push(expect_failure(name, reason, evaluate(&traces))?);
    }

    traces[0] = fixture(&required[0]);
    traces[0].steps[1].values[0] = if threshold.value == 0.0 {
        1.0
    } else {
        threshold.value.next_up()
    };
    // Both sparse saved frames retain the healthy value after this fault.
    let steps = &traces[0].steps;
    if steps[0].values[0].max(steps[steps.len() - 1].values[0]) > threshold.value {
        return Err("Transient control also changed the saved frames".into());
    }
    controls.push(expect_failure(
        "transient-between-saved-frames",
        &format!("{metric} exceeded its threshold at {first} step 1"),
        evaluate(&traces),
    )?);
    Ok(Some(controls))
}

pub(super) fn fixture(required: &TraceRequirement) -> StepTrace {
    let times: Vec<_> = match required.end {
        End::Steps(count) => (0..=count).map(|id| id as f64).collect(),
        // The last update is shorter than each of the first two updates.
        End::Time { seconds, .. } => vec![0.0, 0.375 * seconds, 0.75 * seconds, seconds],
    };
    let mut previous = 0.0;
    let steps = times
        .iter()
        .enumerate()
        .map(|(id, time)| {
            let dt_s = time - previous;
            previous = *time;
            AcceptedStep {
                id: id as u64,
                time_s: *time,
                dt_s,
                non_finite_count: 0,
                values: vec![0.0],
            }
        })
        .collect();
    StepTrace {
        label: required.label.clone(),
        accepted_steps: (times.len() - 1) as u64,
        steps,
    }
}

fn control_threshold(case: &Case) -> Result<(&str, &Threshold), String> {
    let metric = if case.id == "l04-pente-uniforme-rapports" {
        case.metric
            .iter()
            .find(|metric| metric.name == "manning-recurrence-relative-error")
    } else {
        case.metric.first()
    }
    .ok_or("Missing all-step metric for the trace control")?;
    let threshold = metric
        .threshold
        .iter()
        .find(|threshold| threshold.config == "order1" && threshold.kind == "max")
        .ok_or("Missing order1 maximum for the trace control")?;
    Ok((&metric.name, threshold))
}

fn check_metric(
    required: &[TraceRequirement],
    traces: &[StepTrace],
    metric: &str,
    threshold: f64,
) -> Result<(), String> {
    let mut worst = None;
    validate(required, traces, |label, step| {
        let value = step.values[0];
        if value > threshold
            && worst
                .as_ref()
                .is_none_or(|(previous, _, _)| value > *previous)
        {
            worst = Some((value, label.to_owned(), step.id));
        }
        Ok(())
    })?;
    if let Some((value, label, step)) = worst {
        return Err(format!(
            "{metric} exceeded its threshold at {label} step {step} ({value:e} > {threshold:e})"
        ));
    }
    Ok(())
}

fn expect_failure(
    name: &'static str,
    reason: &str,
    result: Result<(), String>,
) -> Result<TraceControl, String> {
    match result {
        Err(failure) if failure.contains(reason) => Ok(TraceControl { name, failure }),
        Err(failure) => Err(format!(
            "{name} was rejected for the wrong reason: {failure}"
        )),
        Ok(()) => Err(format!("{name} was accepted")),
    }
}

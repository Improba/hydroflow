//! Verification of accepted-update traces, independent of saved field frames.

mod control;
mod requirements;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

pub use control::{TraceControl, run_control};
pub use requirements::requirements;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum End {
    Steps(u64),
    Time {
        seconds: f64,
        max_steps: Option<u64>,
    },
}

#[derive(Debug, PartialEq)]
pub struct TraceRequirement {
    pub label: String,
    pub end: End,
}

pub struct StepTrace {
    pub label: String,
    /// The completed run's accepted-update counter, obtained separately from
    /// the records. Counting records would conceal a dropped update.
    pub accepted_steps: u64,
    pub steps: Vec<AcceptedStep>,
}

#[derive(Clone)]
pub struct AcceptedStep {
    /// Zero identifies initialization. Updates start at one.
    pub id: u64,
    pub time_s: f64,
    /// The increment actually used, including any clipping at the endpoint.
    pub dt_s: f64,
    /// Invalid conserved-state components, including ones outside the metric.
    pub non_finite_count: u64,
    /// Values consumed by the independent metric evaluator.
    pub values: Vec<f64>,
}

/// Check every required trajectory exactly once. The observer derives metrics
/// from every record in accepted-step order; its results are valid only if
/// this function succeeds.
pub fn validate(
    requirements: &[TraceRequirement],
    traces: &[StepTrace],
    mut observe: impl FnMut(&str, &AcceptedStep) -> Result<(), String>,
) -> Result<(), String> {
    if requirements.is_empty() {
        return Err("No trace requirements".into());
    }
    let mut by_label = BTreeMap::new();
    for trace in traces {
        if by_label.insert(trace.label.as_str(), trace).is_some() {
            return Err(format!("Duplicate trace for {}", trace.label));
        }
    }
    for required in requirements {
        let label = required.label.as_str();
        let trace = by_label
            .remove(label)
            .ok_or_else(|| format!("Missing trace for {label}"))?;
        validate_trace(required.end, trace, &mut observe)
            .map_err(|error| format!("{label}: {error}"))?;
    }
    if let Some((label, _)) = by_label.first_key_value() {
        return Err(format!("Unexpected trace for {label}"));
    }
    Ok(())
}

fn validate_trace(
    end: End,
    trace: &StepTrace,
    observe: &mut impl FnMut(&str, &AcceptedStep) -> Result<(), String>,
) -> Result<(), String> {
    let initial = trace.steps.first().ok_or("Missing initialization")?;
    if initial.id != 0 || initial.time_s != 0.0 || initial.dt_s != 0.0 {
        return Err("Expected initialization at step 0 with time and dt equal to zero".into());
    }
    if let End::Time {
        max_steps: Some(cap),
        ..
    } = end
        && trace.accepted_steps > cap
    {
        return Err(format!(
            "{} accepted updates exceed the cap of {cap}",
            trace.accepted_steps
        ));
    }

    let width = initial.values.len();
    let mut previous_time = 0.0;
    for (index, step) in trace.steps.iter().enumerate() {
        if step.id != index as u64 {
            return Err(format!("Expected step {index}, found {}", step.id));
        }
        if !step.time_s.is_finite()
            || !step.dt_s.is_finite()
            || step.non_finite_count != 0
            || step.values.iter().any(|value| !value.is_finite())
        {
            return Err(format!("Nonfinite update at step {index}"));
        }
        if width == 0 || step.values.len() != width {
            return Err(format!(
                "Missing or inconsistent observations at step {index}"
            ));
        }
        if index != 0 {
            let elapsed = step.time_s - previous_time;
            // Accommodate either adding dt or recording a clipped endpoint
            // with dt computed by subtraction, without a case-level tolerance.
            if step.dt_s <= 0.0
                || elapsed <= 0.0
                || (previous_time + step.dt_s != step.time_s && elapsed != step.dt_s)
            {
                return Err(format!("Invalid time increment at step {index}"));
            }
        }
        if let End::Time { seconds, .. } = end
            && step.time_s > seconds
        {
            return Err(format!("Step {index} overshoots final time {seconds} s"));
        }
        observe(&trace.label, step).map_err(|error| format!("Step {index}: {error}"))?;
        previous_time = step.time_s;
    }

    let recorded = (trace.steps.len() - 1) as u64;
    if recorded != trace.accepted_steps {
        return Err(format!(
            "Recorded {recorded} updates, run accepted {}",
            trace.accepted_steps
        ));
    }
    match end {
        End::Steps(expected) if recorded != expected => {
            Err(format!("Expected {expected} updates, recorded {recorded}"))
        }
        End::Time { seconds, .. } if previous_time != seconds => Err(format!(
            "Expected final time {seconds} s, reached {previous_time} s"
        )),
        _ => Ok(()),
    }
}

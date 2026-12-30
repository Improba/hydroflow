//! Compare complete final fields with a frozen, scientifically accepted engine run.

mod archive;
#[cfg(test)]
mod tests;

use super::{
    Case, Cli, Frame, MetricValue, Outcome, Run, Scratch, StudyRun, attach_measurements, cases,
    run_with_observer, step_cap,
};
use std::path::Path;

const R01: &str = "r01-circular-dam-break";
pub(super) const R02: &str = "r02-dry-bed-dam-break";
const METRICS: [&str; 3] = [
    "final-depth-linf",
    "final-discharge-x-linf",
    "final-discharge-y-linf",
];

pub(super) fn handles(id: &str) -> bool {
    source_case(id).is_some()
}

fn source_case(id: &str) -> Option<&'static str> {
    match id {
        R01 => Some(cases::DISK),
        R02 => Some(cases::A06),
        _ => None,
    }
}

pub(super) fn studies(case: &Case) -> Result<(&'static str, Vec<StudyRun>), String> {
    let source_id = source_case(&case.id).ok_or("unknown regression case")?;
    let mut study_case = case.clone();
    study_case.id = source_id.into();
    let studies = cases::studies(&study_case)?.ok_or("regression study fixture missing")?;
    Ok((source_id, studies))
}

pub(super) fn measure(
    root: &Path,
    case: &Case,
    cli: &Cli,
    outcome: &mut Outcome,
) -> Result<(), String> {
    let (source_id, studies) = studies(case)?;
    let frames = archive::load(root, case, source_id, &studies)?;
    let scratch = Scratch::new().map_err(|error| format!("create temporary run root: {error}"))?;
    let mut maxima = [0.0_f64; 3];
    for (index, (input, expected)) in studies.iter().zip(frames).enumerate() {
        let (run, actual) = run_with_observer(
            cli,
            &scratch.0,
            index,
            input,
            step_cap(source_id),
            |_, _, _| Ok(()),
        )
        .map_err(|error| format!("{}: {error}", input.label))?;
        outcome.runs.push(Run::Hydraulic(run));
        for (maximum, deviation) in maxima.iter_mut().zip(deviations(&expected, &actual)?) {
            *maximum = maximum.max(deviation);
        }
    }
    let metrics = METRICS
        .into_iter()
        .zip(maxima)
        .map(|(name, value)| MetricValue::scalar(name, value))
        .collect();
    attach_measurements(case, outcome, [(metrics, "engine-archive-final-state")])
}

fn deviations(expected: &Frame, actual: &Frame) -> Result<[f64; 3], String> {
    let mut maxima = [0.0_f64; 3];
    for (index, (reference, observed)) in [
        (&expected.h, &actual.h),
        (&expected.qx, &actual.qx),
        (&expected.qy, &actual.qy),
    ]
    .into_iter()
    .enumerate()
    {
        if reference.is_empty() || reference.len() != observed.len() {
            return Err("engine archive and live frame have incompatible field lengths".into());
        }
        maxima[index] = reference
            .iter()
            .zip(observed)
            .map(|(left, right)| (left - right).abs())
            .try_fold(0.0_f64, |maximum, difference| {
                if difference.is_finite() {
                    Ok(maximum.max(difference))
                } else {
                    Err("regression comparison yielded a nonfinite difference")
                }
            })?;
    }
    Ok(maxima)
}

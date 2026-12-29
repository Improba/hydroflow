//! All-step verification of the frozen rough-bed cases.

mod replay;
#[cfg(test)]
mod tests;

use super::{Cli, Frame, HydraulicRun, MetricValue, Outcome, Run, Scratch, StudyRun, cases};
use super::{attach_measurements, run_with_observer};
use crate::execution::{InputReplay, sha256};
use crate::model::Case;
use crate::{fields::hex, fsguard};
use hydroflow_model::hydraulic::Stop;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::Path;

pub(super) const A03: &str = "a03-conservation-volume";
pub(super) const L07: &str = "l07-robustesse";
const CASE_PATH: &str = "validation/cases/l07-robustesse/case.toml";

pub(super) fn measure(
    root: &Path,
    case: &Case,
    cli: &Cli,
    outcome: &mut Outcome,
) -> Result<(), String> {
    let scratch = Scratch::new().map_err(|error| format!("create temporary run root: {error}"))?;
    let values = if case.id == A03 {
        let input = cases::column(case)?;
        let (run, values) = track(cli, &scratch, 0, &input, None)?;
        outcome.runs.push(Run::Hydraulic(run));
        values.metrics()
    } else {
        random_beds(root, case, cli, &scratch, outcome)?
    };
    attach_measurements(case, outcome, [(values, "all-accepted-states")])
}

fn random_beds(
    root: &Path,
    case: &Case,
    cli: &Cli,
    scratch: &Scratch,
    outcome: &mut Outcome,
) -> Result<Vec<MetricValue>, String> {
    let config = replay::Config::new(case)?;
    let case_sha256 = sha256(&fsguard::read_confined(root, CASE_PATH)?);
    let (corpus_sha256, draws) = verified_inputs(config)?;
    outcome.input_replay = Some(InputReplay {
        generator: replay::GENERATOR,
        case_sha256: case_sha256.clone(),
        corpus_sha256,
        seed: config.seed,
        draws: draws.len(),
    });

    let mut drift = 0.0_f64;
    let mut negative = 0.0_f64;
    let mut generator = config.generator();
    for (index, input_sha256) in draws.into_iter().enumerate() {
        let context = |error: String| {
            format!(
                "{L07} case SHA-256 {case_sha256}, {} seed {} draw {index}, input SHA-256 {input_sha256}: {error}",
                replay::GENERATOR,
                config.seed
            )
        };
        let cells = generator.draw();
        let payload = replay::pack(&cells);
        if sha256(&payload) != input_sha256 {
            return Err(context("input replay changed after preflight".into()));
        }
        let (study, expected_volume) = config.study(index, &cells).map_err(context)?;
        let (mut run, values) =
            track(cli, scratch, index, &study, Some(expected_volume)).map_err(context)?;
        run.input_sha256 = Some(input_sha256);
        outcome.runs.push(Run::Hydraulic(run));
        drift = drift.max(values.max_relative_volume_drift);
        negative = negative.max(
            values
                .negative_depth
                .as_ref()
                .map_or(0.0, |v| v.magnitude_m),
        );
    }

    Ok(vec![
        MetricValue::scalar("volume-drift", drift),
        MetricValue::scalar("min-depth", negative),
        // The decoder checked every value in every completed record before reduction.
        MetricValue::scalar("non-finite-count", 0.0),
    ])
}

fn verified_inputs(config: replay::Config) -> Result<(String, Vec<String>), String> {
    let mut generator = config.generator();
    let mut corpus = Sha256::new();
    let mut draws = Vec::with_capacity(replay::DRAWS);
    for index in 0..replay::DRAWS {
        let cells = generator.draw();
        let bytes = replay::pack(&cells);
        let draw_sha256 = sha256(&bytes);
        replay::check_ticks(&cells).map_err(|error| {
            format!(
                "{} seed {} draw {index}, input SHA-256 {draw_sha256}: {error}",
                replay::GENERATOR,
                config.seed
            )
        })?;
        corpus.update(&bytes);
        draws.push(draw_sha256);
    }
    let corpus_sha256 = hex(&corpus.finalize());
    if corpus_sha256 != replay::CORPUS_SHA256 {
        return Err(format!(
            "{} seed {} corpus SHA-256 {corpus_sha256} differs from the frozen R0 replay",
            replay::GENERATOR,
            config.seed
        ));
    }
    Ok((corpus_sha256, draws))
}

fn track(
    cli: &Cli,
    scratch: &Scratch,
    index: usize,
    input: &StudyRun,
    expected_volume: Option<f64>,
) -> Result<(HydraulicRun, Conservation), String> {
    let Stop::Steps(steps) = input.study.stop else {
        return Err("rough-bed invariants require an exact accepted-step count".into());
    };
    let area = input.study.dx * input.study.dy;
    let mut volume = Conservation::default();
    let (mut run, _) =
        run_with_observer(cli, &scratch.0, index, input, steps, |step, _, frame| {
            volume.observe(step, frame, area)?;
            if step == 0
                && expected_volume.is_some_and(|expected| volume.initial_volume_m3 != expected)
            {
                return Err("initial trace volume differs from exact integer depth ticks".into());
            }
            Ok(())
        })?;
    run.conservation = Some(volume.clone());
    Ok((run, volume))
}

#[derive(Clone, Default, Serialize)]
pub(super) struct Conservation {
    initial_volume_m3: f64,
    max_relative_volume_drift: f64,
    max_drift_step: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    negative_depth: Option<NegativeDepth>,
}

#[derive(Clone, Serialize)]
struct NegativeDepth {
    magnitude_m: f64,
    step: u64,
    cell: usize,
}

impl Conservation {
    fn observe(&mut self, step: u64, frame: &Frame, area: f64) -> Result<(), String> {
        let depths = frame.h.iter().copied().enumerate().map(|(cell, depth)| {
            if depth < 0.0
                && self
                    .negative_depth
                    .as_ref()
                    .is_none_or(|v| -depth > v.magnitude_m)
            {
                self.negative_depth = Some(NegativeDepth {
                    magnitude_m: -depth,
                    step,
                    cell,
                });
            }
            depth
        });
        let volume = super::compensated_sum(depths) * area;
        if !volume.is_finite() {
            return Err("nonfinite stored volume".into());
        }
        if step == 0 {
            if volume <= 0.0 {
                return Err("nonpositive initial volume".into());
            }
            self.initial_volume_m3 = volume;
        }
        let drift = (volume - self.initial_volume_m3).abs() / self.initial_volume_m3;
        if !drift.is_finite() {
            return Err("invalid relative volume drift".into());
        }
        if drift > self.max_relative_volume_drift {
            self.max_relative_volume_drift = drift;
            self.max_drift_step = step;
        }
        Ok(())
    }

    fn metrics(&self) -> Vec<MetricValue> {
        vec![
            MetricValue::scalar("volume-drift", self.max_relative_volume_drift),
            MetricValue::scalar(
                "min-depth",
                self.negative_depth.as_ref().map_or(0.0, |v| v.magnitude_m),
            ),
        ]
    }
}

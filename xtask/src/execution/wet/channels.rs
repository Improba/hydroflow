//! Final-time verification of the three bump regimes and the MacDonald channel.

mod inputs;
#[cfg(test)]
mod tests;

use super::{
    Case, Cli, Frame, MetricValue, Outcome, Run, Scratch, attach_measurements, compensated_sum,
    run_with_observer,
};
use hydroflow_model::hydraulic::{HydraulicStudy, MAX_STEPS};
use std::path::Path;

const SUBCRITICAL: &str = "a07-bosse-fluviale";
const TRANSCRITICAL: &str = "a07-bosse-transcritique";
const SHOCK: &str = "a07-bosse-ressaut";
const MACDONALD: &str = "a08-canal-frottement-ressaut";
const CELLS: usize = 200;
const ROWS: usize = 4;

pub(super) fn supports(id: &str) -> bool {
    matches!(id, SUBCRITICAL | TRANSCRITICAL | SHOCK | MACDONALD)
}

pub(super) fn measure(
    root: &Path,
    case: &Case,
    cli: &Cli,
    outcome: &mut Outcome,
) -> Result<(), String> {
    let inputs = inputs::Inputs::load(root, case)?;
    let mut metrics = Metrics::new(case)?;
    let scratch = Scratch::new().map_err(|error| format!("create temporary run root: {error}"))?;
    for (index, along_x) in [true, false].into_iter().enumerate() {
        let input = inputs.study(along_x);
        let (run, frame) =
            run_with_observer(cli, &scratch.0, index, &input, MAX_STEPS, |_, _, _| Ok(()))
                .map_err(|error| format!("{}: {error}", input.label))?;
        outcome.runs.push(Run::Hydraulic(run));
        metrics.observe(&input.study, &frame, &inputs)?;
    }
    attach_measurements(case, outcome, [(metrics.values(), "final-state-reference")])
}

// Preserve the raw observation farthest from the target across rows and runs.
// The shared threshold comparison takes its absolute deviation exactly once.
struct Target {
    value: f64,
    worst: Option<f64>,
}

impl Target {
    fn new(case: &Case, name: &str) -> Result<Self, String> {
        let value = case
            .metric
            .iter()
            .find(|m| m.name == name)
            .and_then(|m| m.target)
            .ok_or_else(|| format!("missing {name} target"))?;
        Ok(Self { value, worst: None })
    }

    fn observe(&mut self, value: f64) -> Result<(), String> {
        if !(value - self.value).is_finite() {
            return Err("invalid channel target deviation".into());
        }
        if self
            .worst
            .is_none_or(|old| (value - self.value).abs() > (old - self.value).abs())
        {
            self.worst = Some(value);
        }
        Ok(())
    }
}

struct Metrics {
    l1: f64,
    q_deviation: Option<f64>,
    jump: Option<Target>,
    outlet_froude: Option<Target>,
}

impl Metrics {
    fn new(case: &Case) -> Result<Self, String> {
        let shock = matches!(case.id.as_str(), SHOCK | MACDONALD);
        Ok(Self {
            l1: 0.0,
            q_deviation: (!shock).then_some(0.0),
            jump: shock
                .then(|| Target::new(case, "jump-position"))
                .transpose()?,
            outlet_froude: (case.id == TRANSCRITICAL)
                .then(|| Target::new(case, "outlet-froude"))
                .transpose()?,
        })
    }

    fn observe(
        &mut self,
        study: &HydraulicStudy,
        frame: &Frame,
        inputs: &inputs::Inputs,
    ) -> Result<(), String> {
        let along_x = study.nx == CELLS;
        let discharge = if along_x { &frame.qx } else { &frame.qy };
        for row in 0..ROWS {
            let at = |i| {
                if along_x {
                    row * CELLS + i
                } else {
                    i * ROWS + row
                }
            };
            let depth = |i: usize| frame.h[at(i)];
            let error = compensated_sum(
                inputs
                    .reference
                    .iter()
                    .enumerate()
                    .map(|(i, [h, _])| (depth(i) - h).abs() * study.dx),
            );
            if !error.is_finite() {
                return Err("invalid channel depth norm".into());
            }
            self.l1 = self.l1.max(error);
            if let Some(maximum) = &mut self.q_deviation {
                for i in 0..CELLS {
                    *maximum = maximum.max((discharge[at(i)] - inputs.inflow).abs());
                }
            }
            if let Some(target) = &mut self.outlet_froude {
                let h = depth(CELLS - 1);
                if h <= 0.0 {
                    return Err(format!("undefined outlet Froude number in row {row}"));
                }
                target.observe(discharge[at(CELLS - 1)] / (h * (study.gravity * h).sqrt()))?;
            }
            if let Some(target) = &mut self.jump {
                let start = if inputs.id == SHOCK { 10.0 } else { 0.0 };
                target.observe(jump_position(CELLS, study.dx, start, depth)?)?;
            }
        }
        Ok(())
    }

    fn values(self) -> Vec<MetricValue> {
        let mut values = vec![MetricValue::scalar("l1-depth", self.l1)];
        for (name, value) in [
            ("max-discharge-deviation", self.q_deviation),
            ("jump-position", self.jump.and_then(|t| t.worst)),
            ("outlet-froude", self.outlet_froude.and_then(|t| t.worst)),
        ] {
            if let Some(v) = value {
                values.push(MetricValue::scalar(name, v));
            }
        }
        values
    }
}

fn jump_position(
    cells: usize,
    dx: f64,
    start: f64,
    depth: impl Fn(usize) -> f64,
) -> Result<f64, String> {
    let mut largest = 0.0;
    let mut location = None;
    for i in 1..cells {
        let face = i as f64 * dx;
        let rise = depth(i) - depth(i - 1);
        if face > start && rise > largest {
            largest = rise;
            location = Some(face);
        }
    }
    location.ok_or_else(|| "no positive depth rise in registered jump interval".into())
}

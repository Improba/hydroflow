use std::collections::BTreeSet;

use super::{Fine, History, Steps};
use crate::{Error, Result};
use hydroflow_model::{
    contract::{Finite, Positive},
    manifest::HydraulicDiagnostics,
};
use hydroflow_store::SeriesSample;
use serde_json::{Map, Value, json};

/// Names of the rows about an opening, in their order. They hold its position in `structures`,
/// since identifiers of the series cannot hold the name of a structure.
fn structure_rows(k: usize) -> [String; 2] {
    ["discharge_m3_s", "volume_m3"].map(|quantity| format!("structure_{k}_{quantity}"))
}

impl History {
    pub(in crate::worker) fn samples(&self, elapsed_s: u32) -> Result<Vec<SeriesSample>> {
        let s = self.summary()?;
        if s.elapsed_s.get() != f64::from(elapsed_s) {
            return Err(Error::invalid(
                "diagnostic samples require the current output time",
            ));
        }
        let values = serde_json::to_value(&s)?;
        let mut samples = Vec::new();
        for (name, value) in values.as_object().expect("summary is an object") {
            if name != "elapsed_s" && name != "structures" {
                samples.push(SeriesSample {
                    elapsed_s,
                    name: name.clone(),
                    value: Finite::new(value.as_f64().expect("diagnostic is numeric"))?,
                });
            }
        }
        for (k, flow) in s.structures.iter().enumerate() {
            let values = [flow.discharge_m3_s, flow.volume_m3];
            for (name, value) in structure_rows(k).into_iter().zip(values) {
                samples.push(SeriesSample {
                    elapsed_s,
                    name,
                    value,
                });
            }
        }
        if let Some(fine) = &self.fine {
            for sample in fine.samples(elapsed_s) {
                samples.push(sample?);
            }
        }
        samples.sort_unstable_by(|a, b| a.name.cmp(&b.name));
        Ok(samples)
    }

    pub(in crate::worker) fn validate_series_prefix(
        &self,
        period_s: u32,
        frames: usize,
        samples: &[SeriesSample],
    ) -> Result<()> {
        let invalid = || Error::invalid("invalid diagnostic series prefix");
        if period_s == 0
            || frames == 0
            || frames != (self.steps.time() as u32 / period_s) as usize + 1
        {
            return Err(invalid());
        }
        let mut latest = self.summary()?;
        // Rows of the structures and of the fine cells do not enter the summary of a frame. Every date has them all.
        let openings = std::mem::take(&mut latest.structures).len();
        let fine = self.fine.iter().flat_map(Fine::rows);
        let expected: BTreeSet<_> = (0..openings).flat_map(structure_rows).chain(fine).collect();
        let mut earlier = None;
        let mut rows = samples.iter().peekable();
        let mut accepted = self.steps.times().iter().copied().peekable();
        let mut steps = Steps::default();
        for frame in 0..frames {
            let first_row = rows.len();
            let time = u32::try_from(frame)
                .ok()
                .and_then(|i| i.checked_mul(period_s))
                .ok_or_else(invalid)?;
            let mut fields = Map::new();
            fields.insert("elapsed_s".to_owned(), json!(time));
            let mut previous = "";
            let mut others = 0;
            while rows.peek().is_some_and(|row| row.elapsed_s == time) {
                let row = rows.next().unwrap();
                if row.name.as_str() <= previous || row.name == "elapsed_s" {
                    return Err(invalid());
                }
                previous = &row.name;
                if expected.contains(&row.name) {
                    others += 1;
                    continue;
                }
                let x = row.value.get();
                let value = match row.name.as_str() {
                    "step_count" | "max_residual_step"
                        if x.fract() == 0.0 && (0.0..=u32::MAX as f64).contains(&x) =>
                    {
                        json!(x as u32)
                    }
                    _ => json!(x),
                };
                fields.insert(row.name.clone(), value);
            }
            let s: HydraulicDiagnostics =
                serde_json::from_value(Value::Object(fields)).map_err(|_| invalid())?;
            s.validate()?;
            if others != expected.len() {
                return Err(invalid());
            }
            while accepted.peek().is_some_and(|&t| t <= f64::from(time)) {
                steps
                    .add(accepted.next().unwrap())
                    .map_err(Error::invalid)?;
            }
            let (min_dt, median_dt) = steps.stats();
            if s.elapsed_s.get() != steps.time()
                || s.step_count != steps.len()
                || s.min_dt_s.map(Positive::get) != min_dt
                || s.median_dt_s.map(Positive::get) != median_dt
                || !consistent(&s, &latest)
                || earlier.as_ref().is_some_and(|prev| !consistent(prev, &s))
            {
                return Err(invalid());
            }
            if s.elapsed_s.get() == self.steps.time() {
                let from = samples.len() - first_row;
                let through = samples.len() - rows.len();
                let expected = self.samples(time)?;
                if !samples[from..through]
                    .iter()
                    .map(|r| (&r.name, r.value.get().to_bits()))
                    .eq(expected.iter().map(|r| (&r.name, r.value.get().to_bits())))
                    || s != latest
                {
                    return Err(invalid());
                }
            }
            earlier = Some(s);
        }
        if rows.next().is_some() {
            return Err(invalid());
        }
        Ok(())
    }
}

fn consistent(before: &HydraulicDiagnostics, after: &HydraulicDiagnostics) -> bool {
    before.initial_volume_m3 == after.initial_volume_m3
        && before.inflow_m3 <= after.inflow_m3
        && before.outflow_m3 <= after.outflow_m3
        && before.backflow_m3 <= after.backflow_m3
        && before.min_depth_m >= after.min_depth_m
        && before.max_abs_residual_m3 <= after.max_abs_residual_m3
        && before.max_affected_volume_fraction <= after.max_affected_volume_fraction
        && if before.max_abs_residual_m3 == after.max_abs_residual_m3 {
            before.max_residual_step == after.max_residual_step
                && before.max_residual_scale_m3 == after.max_residual_scale_m3
        } else {
            before.step_count < after.max_residual_step
        }
}

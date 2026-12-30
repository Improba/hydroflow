//! Shared wall-bounded Thacker trajectories and reductions for their paired cases.

mod inputs;
mod reduction;
#[cfg(test)]
mod tests;

use super::{
    Case, Cli, HydraulicRun, MetricValue, Outcome, Run, Scratch, StudyRun, attach_measurements,
    run_with_observer,
};
use crate::fields::hex;
use hydroflow_model::hydraulic::{HydraulicStudy, Stop};
use inputs::Data;
use reduction::{Samples, Volume, check_inactive, norm};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

const A11: &str = "a11-thacker-plan";
pub(super) const L02: &str = "l02-thacker-dix-periodes";

pub(super) fn supports(id: &str) -> bool {
    matches!(id.strip_suffix("-invariants").unwrap_or(id), A11 | L02)
}

pub(super) fn a11_replay(root: &Path, case: &Case) -> Result<(HydraulicStudy, u64), String> {
    if case.id != A11 || case.status != "ready" {
        return Err("L08 requires the ready A11 case".into());
    }
    inputs::check_setup(case, A11)?;
    let basin = Basin::OnePeriod;
    Ok((Data::load(root, basin)?.study, basin.step_cap()))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Basin {
    OnePeriod,
    Planar,
    Radial,
}

impl Basin {
    fn name(self) -> &'static str {
        match self {
            Self::OnePeriod | Self::Planar => "planar",
            Self::Radial => "radial",
        }
    }

    fn period(self) -> f64 {
        match self {
            Self::OnePeriod | Self::Planar => 4.485701465466374,
            Self::Radial => 2.242850732733187,
        }
    }

    fn n(self) -> usize {
        if self == Self::OnePeriod { 100 } else { 200 }
    }

    fn step_cap(self) -> u64 {
        match self {
            Self::OnePeriod => 450,
            Self::Planar => 45035,
            Self::Radial => 4503,
        }
    }

    fn intervals(self) -> u32 {
        if self == Self::OnePeriod { 1 } else { 100 }
    }

    fn time(self, tick: u32) -> f64 {
        if self == Self::OnePeriod {
            self.period() * f64::from(tick)
        } else {
            self.period() * (f64::from(tick) / 10.0)
        }
    }
}

pub(super) fn l02_oracle_inputs(
    root: &Path,
    case: &Case,
) -> Result<[(HydraulicStudy, Vec<f64>); 2], String> {
    inputs::check_setup(case, L02)?;
    let derived = inputs::Derived::load(root)?;
    let load = |basin: Basin| {
        let study = derived.initial(basin).map_err(|error| {
            format!(
                "{error}; supply the locked L02 initializers in .work/thacker/ with \
                 python3 -B scripts/generate_basin_references.py and the pinned dependencies"
            )
        })?;
        let times = (0..=basin.intervals())
            .map(|tick| basin.time(tick))
            .collect();
        Ok::<_, String>((study, times))
    };
    Ok([load(Basin::Planar)?, load(Basin::Radial)?])
}

struct BasinResult {
    run: HydraulicRun,
    // Preserve each metric's exact sampling convention for the report.
    values: Vec<(String, f64, &'static str)>,
}

struct Paired {
    root: PathBuf,
    cli_digest: String,
    next_case: String,
    results: Vec<BasinResult>,
}

thread_local! {
    static PARTNER: RefCell<Option<Paired>> = const { RefCell::new(None) };
}

pub(super) fn measure(
    root: &Path,
    case: &Case,
    cli: &Cli,
    outcome: &mut Outcome,
) -> Result<(), String> {
    let invariant = case.id.ends_with("-invariants");
    let family = case.id.strip_suffix("-invariants").unwrap_or(&case.id);
    let basins: &[Basin] = match family {
        A11 => &[Basin::OnePeriod],
        L02 => &[Basin::Planar, Basin::Radial],
        _ => return Err(format!("unsupported basin {}", case.id)),
    };
    inputs::check_setup(case, family)?;
    // Reauthenticate the inputs even for the paired case. Digests are fixed.
    let data = basins
        .iter()
        .map(|&b| Data::load(root, b))
        .collect::<Result<Vec<_>, _>>()?;
    let prior = PARTNER
        .take()
        .filter(|p| p.root == root && p.cli_digest == cli.sha256 && p.next_case == case.id);
    let shared = prior.is_some();
    let results = match prior {
        Some(p) => p.results,
        None => basins
            .iter()
            .zip(data)
            .map(|(&b, d)| trajectory(b, d, cli))
            .collect::<Result<_, _>>()?,
    };
    let mut groups = Vec::new();
    for basin in &results {
        outcome.runs.push(Run::Hydraulic(basin.run.clone()));
        for (name, value, basis) in &basin.values {
            if invariant == (*basis == "all-accepted-states") {
                groups.push((
                    vec![MetricValue {
                        name: name.clone(),
                        value: *value,
                        ..MetricValue::default()
                    }],
                    *basis,
                ));
            }
        }
    }
    attach_measurements(case, outcome, groups)?;
    if !shared {
        let next_case = if invariant {
            family.to_owned()
        } else {
            format!("{family}-invariants")
        };
        PARTNER.set(Some(Paired {
            root: root.into(),
            cli_digest: cli.sha256.clone(),
            next_case,
            results,
        }));
    }
    Ok(())
}

fn trajectory(basin: Basin, data: Data, cli: &Cli) -> Result<BasinResult, String> {
    let Data {
        study,
        terminal,
        rows,
    } = data;
    let mut input = StudyRun {
        label: basin.name().to_owned(),
        study,
    };
    let mut volume = Volume::default();
    let mut samples = Samples::default();
    let mut aggregate: Option<HydraulicRun> = None;
    let mut trace_chain = Sha256::new();
    let intervals = basin.intervals();
    for tick in 1..=intervals {
        let time = basin.time(tick);
        input.study.stop = Stop::Time(time - basin.time(tick - 1));
        let scratch = Scratch::new().map_err(|e| format!("create basin interval scratch: {e}"))?;
        let used = aggregate.as_ref().map_or(0, |run| run.steps);
        let budget = basin
            .step_cap()
            .checked_sub(used)
            .filter(|n| *n > 0)
            .ok_or("basin trajectory exhausted its accepted step budget")?;
        let (run, frame) = run_with_observer(
            cli,
            &scratch.0,
            tick as usize,
            &input,
            budget,
            |step, _, frame| {
                check_inactive(frame, input.study.dry_depth)?;
                volume.observe(&frame.h, input.study.dx)?;
                if intervals > 1 && volume.negative > 0.0 {
                    return Err("negative accepted depth in L02 trajectory".into());
                }
                if step == 0 && tick == 1 && intervals > 1 {
                    samples.observe(basin, 0, &rows[0], &input.study.bed, &frame.h)?;
                }
                Ok(())
            },
        )
        .map_err(|e| {
            format!(
                "{} interval {tick} after {used} verified updates at {} s: {e}",
                basin.name(),
                basin.time(tick - 1)
            )
        })?;
        if intervals > 1 {
            samples.observe(
                basin,
                tick,
                &rows[tick as usize],
                &input.study.bed,
                &frame.h,
            )?;
        }
        // Fixed-width lowercase hex hashes, in tick order, without separators.
        trace_chain.update(run.trace_sha256.as_bytes());
        if let Some(record) = aggregate.as_mut() {
            record.steps += run.steps;
            record.cli_duration_s += run.cli_duration_s;
            record.trace_duration_s += run.trace_duration_s;
            record.elapsed_s = time;
        } else {
            aggregate = Some(run);
        }
        input.study.h = frame.h;
        input.study.qx = frame.qx;
        input.study.qy = frame.qy;
    }
    let mut run = aggregate.ok_or("missing basin trajectory")?;
    let mut values = Vec::new();
    let area = input.study.dx * input.study.dy;
    let suffix = if intervals == 1 {
        String::new()
    } else {
        format!("-{}", basin.name())
    };
    let mut add = |name: &str, value, basis| values.push((format!("{name}{suffix}"), value, basis));
    add("volume-drift", volume.drift, "all-accepted-states");
    add(
        "l1-depth",
        norm(&terminal.h, &input.study.h, area)?,
        "final-state-reference",
    );
    if intervals == 1 {
        add("min-depth", volume.negative, "all-accepted-states");
        add(
            "l1-discharge-x",
            norm(&terminal.qx, &input.study.qx, area)?,
            "final-state-reference",
        );
        add(
            "l1-discharge-y",
            norm(&terminal.qy, &input.study.qy, area)?,
            "final-state-reference",
        );
    } else {
        run.intervals = Some(intervals);
        run.trace_sha256 = hex(&trace_chain.finalize());
        let (amplitude, variation) = samples.finish(basin)?;
        add("amplitude-drift", amplitude, "last-period-samples");
        add("total-variation-excess", variation, "all-output-samples");
    }
    Ok(BasinResult { run, values })
}

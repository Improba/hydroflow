//! Test-only adapter. The synthetic signal exercises archive decoding, reduction,
//! and threshold comparison against an independently specified zero signal.

use super::{
    ArchiveRun, Cli, Comparison, Instant, Measurement, Outcome, Run, Scratch, archive::Archive,
};
use crate::model::{Case, Metric};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const DEFAULT_COLUMNS: i64 = 4;
const MAX_COLUMNS: i64 = 240_000;

pub fn evaluate(case: &Case, cli: &Cli) -> Outcome {
    let start = Instant::now();
    let mut outcome = Outcome::default();
    match measure(case, cli, &mut outcome) {
        Ok(true) => {
            outcome.verdict = "fail";
            outcome.reason = Some("synthetic values violated every first-order threshold".into());
        }
        Ok(false) => {
            outcome.verdict = "unexpected-pass";
            outcome.reason = Some("a first-order threshold accepted a synthetic value".into());
        }
        Err(error) => {
            outcome.verdict = "execution-error";
            outcome.reason = Some(error);
        }
    }
    outcome.duration_s = Some(start.elapsed().as_secs_f64());
    outcome
}

fn measure(case: &Case, cli: &Cli, outcome: &mut Outcome) -> Result<bool, String> {
    if !cli.capabilities.contains("dummy") {
        return Err("the control requires the CLI's dummy model".into());
    }
    let scratch = Scratch::new().map_err(|error| format!("create temporary run root: {error}"))?;
    let columns: BTreeSet<_> = case.metric.iter().flat_map(grids).copied().collect();
    let mut errors = BTreeMap::new();
    for count in columns {
        if !(1..=MAX_COLUMNS).contains(&count) {
            return Err(format!("invalid synthetic grid size {count}"));
        }
        let (run, values) = run(cli, &scratch.0, case, count as usize)?;
        outcome.runs.push(run);
        // L1 deviation from the exact zero control reference. The synthetic signal
        // is dimensionless, independent of all hydraulic quantities and their units.
        let error = values.iter().map(|value| value.abs()).sum::<f64>() / values.len() as f64;
        errors.insert(count, error);
    }
    for metric in &case.metric {
        outcome.metrics.push(compare(metric, &errors)?);
    }
    outcome.trace_controls = crate::trace::run_control(case)?.unwrap_or_default();
    Ok(!outcome.metrics.is_empty()
        && outcome
            .metrics
            .iter()
            .flat_map(|metric| &metric.comparisons)
            .all(|comparison| !comparison.passed))
}

fn grids(metric: &Metric) -> &[i64] {
    metric.grids.as_deref().unwrap_or(&[DEFAULT_COLUMNS])
}

fn compare(metric: &Metric, by_grid: &BTreeMap<i64, f64>) -> Result<Measurement, String> {
    let mut adjacent_orders = Vec::new();
    let grids = grids(metric);
    let errors: Vec<_> = grids.iter().map(|grid| by_grid[grid]).collect();
    let (value, basis) = if metric.kind == "order" {
        adjacent_orders = crate::order::adjacent_orders(grids, &errors)?;
        (
            adjacent_orders
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min),
            "synthetic-order-of-l1-deviation-from-zero",
        )
    } else {
        (errors[0], "synthetic-l1-deviation-from-zero")
    };
    let comparisons = metric
        .threshold
        .iter()
        .filter(|threshold| threshold.config == "order1")
        .map(|threshold| Comparison::new(value, threshold))
        .collect::<Result<Vec<_>, _>>()?;
    if comparisons.is_empty() {
        return Err(format!("{} has no first-order threshold", metric.name));
    }
    Ok(Measurement {
        name: metric.name.clone(),
        value,
        basis,
        grids: grids.to_vec(),
        errors,
        adjacent_orders,
        comparisons,
    })
}

fn run(cli: &Cli, scratch: &Path, case: &Case, columns: usize) -> Result<(Run, Vec<f64>), String> {
    let root = scratch.join(format!("grid-{columns}"));
    let study_file = scratch.join(format!("study-{columns}.json"));
    let study = study(&case.id, columns);
    fs::write(&study_file, study.to_string()).map_err(|error| format!("write study: {error}"))?;
    let start = Instant::now();
    let response = cli.launch(&root, &study_file)?;
    let cli_duration_s = start.elapsed().as_secs_f64();
    let start = Instant::now();
    let archive = Archive::open(&root, &response, &study)?;
    let values = archive.control_final_signal(&study, columns)?;
    Ok((
        Run::Archive(ArchiveRun {
            run_id: archive.manifest["run_id"]
                .as_str()
                .expect("checked run ID")
                .into(),
            cells: columns,
            elapsed_s: 1,
            cli_duration_s,
            archive_duration_s: start.elapsed().as_secs_f64(),
            manifest_sha256: archive.manifest_sha256,
            engine: archive.manifest["engine"].clone(),
        }),
        values,
    ))
}

fn study(id: &str, columns: usize) -> Value {
    let wall = |edge, extent| {
        json!({
            "edge": edge,
            "start_index": 0,
            "end_index_exclusive": extent,
            "condition": {"kind":"wall"}
        })
    };
    json!({
        "schema_version": 1,
        "name": format!("Synthetic threshold control for {id}, {columns} columns"),
        "model": "dummy",
        "domain": {
            "projected_crs": {"epsg":2154},
            "vertical_datum": {"kind":"epsg","epsg":5720},
            "grid": {
                "columns": columns, "rows": 1,
                "origin_easting_m": 700000.25, "origin_northing_m": 6600000.75,
                "origin_corner": "north_west", "pixel_registration": "cell_corner",
                "axis_order": "easting_northing", "row_order": "north_to_south",
                "cell_width_m": 1.0, "cell_height_m": 1.0, "missing_data": "reject"
            },
            "terrain": {"kind":"synthetic_flat","elevation_m":120.0}
        },
        "conditions": {
            "start_time_utc": "2026-01-01T00:00:00.000Z",
            "duration_s": 1,
            "boundaries": [wall("north", columns), wall("east", 1), wall("south", columns), wall("west", 1)]
        },
        "numerics": {"time_step_s":1,"warning":{"kind":"disabled"}},
        "outputs": {
            "every_steps": 1,
            "fields": [{
                "name": "dummy_signal", "unit": "1",
                "dimensions": {"kind":"horizontal_grid","vertical":{"kind":"surface"}}
            }]
        }
    })
}

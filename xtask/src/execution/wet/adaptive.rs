//! Optional CAP-6 research archive for the smooth wave. Never feeds the case verdict.

mod decisions;
#[cfg(test)]
mod tests;

use super::{Case, Frame, Outcome, Run, StudyRun, cases, compensated_sum, sha256};
use decisions::Comparison;
use serde::Serialize;
use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::path::Path;

#[derive(Serialize)]
struct Row {
    row: usize,
    h_m: Vec<f64>,
    qx_m2_s: Vec<f64>,
    qy_m2_s: Vec<f64>,
    depth_mae_m: f64,
}

fn mean_error(h: &[f64], reference: &[[f64; 2]]) -> f64 {
    compensated_sum(
        h.iter()
            .zip(reference)
            .map(|(h, [exact, _])| (h - exact).abs()),
    ) / h.len() as f64
}

fn rows(frame: &Frame, along_x: bool, reference: &[[f64; 2]]) -> Result<Vec<Row>, String> {
    let n = reference.len();
    for field in [&frame.h, &frame.qx, &frame.qy] {
        if field.len() != 4 * n || field.iter().any(|v| !v.is_finite()) {
            return Err("invalid A12 final field".into());
        }
    }
    let mut result = Vec::new();
    for row in 0..4 {
        let extract = |values: &[f64]| -> Vec<f64> {
            if along_x {
                values[row * n..(row + 1) * n].to_vec()
            } else {
                values.iter().skip(row).step_by(4).copied().collect()
            }
        };
        let h_m = extract(&frame.h);
        let depth_mae_m = mean_error(&h_m, reference);
        if !depth_mae_m.is_finite() {
            return Err("nonfinite A12 row error".into());
        }
        result.push(Row {
            row,
            h_m,
            qx_m2_s: extract(&frame.qx),
            qy_m2_s: extract(&frame.qy),
            depth_mae_m,
        });
    }
    Ok(result)
}

// Only numerical depths are visible here. For p = 1, 2^p - 1 = 1.
fn estimate(coarse: &[f64], fine: &[f64]) -> f64 {
    let gaps = coarse
        .iter()
        .zip(fine.chunks_exact(2))
        .map(|(h, pair)| (h - (pair[0] + pair[1]) * 0.5).abs());
    compensated_sum(gaps) / coarse.len() as f64
}

fn compare(
    coarse: &Row,
    fine: &Row,
    reference: &[[f64; 2]],
    bias: f64,
) -> Result<Comparison, String> {
    if fine.h_m.len() != 2 * coarse.h_m.len() || reference.len() != fine.h_m.len() {
        return Err("expected adjacent A12 grids and fine-grid reference".into());
    }
    if bias == 0.0 {
        return Comparison::new(estimate(&coarse.h_m, &fine.h_m), fine.depth_mae_m);
    }
    // Repeat the arithmetic after injection so that any rounding change is visible.
    let shifted = |row: &Row| row.h_m.iter().map(|h| h + bias).collect::<Vec<_>>();
    let (a, b) = (shifted(coarse), shifted(fine));
    Comparison::new(estimate(&a, &b), mean_error(&b, reference))
}

fn analysis(
    studies: &[StudyRun],
    fields: &[Vec<Row>],
    references: &[Vec<[f64; 2]>],
    bias: f64,
) -> Result<Value, String> {
    let mut pairs = Vec::new();
    let mut row_scores = Vec::new();
    let mut pair_scores = Vec::new();
    // Study order is x then y at each level. Strip widths change, but the
    // extruded wave is uniform across the strip. Match transverse row indices.
    for i in 0..4 {
        let j = i + 2;
        let mut scores = Vec::new();
        if fields[i].len() != 4 || fields[j].len() != 4 {
            return Err("A12 requires all four transverse rows".into());
        }
        for (coarse, fine) in fields[i].iter().zip(&fields[j]) {
            scores.push(compare(coarse, fine, &references[j / 2], bias)?);
        }
        let worst = Comparison::maxima(&scores)?;
        pairs.push(json!({
            "coarse_run_id": studies[i].label,
            "fine_run_id": studies[j].label,
            "rows": scores,
            "worst_row_maxima": worst,
        }));
        row_scores.extend(scores);
        pair_scores.push(worst);
    }
    Ok(json!({
        "common_depth_bias_m": bias,
        "pairs": pairs,
        "by_row": decisions::summary(&row_scores),
        "by_pair": decisions::summary(&pair_scores),
    }))
}

fn archive(
    root: &Path,
    case: &Case,
    studies: &[StudyRun],
    frames: &[Frame],
    outcome: &Outcome,
) -> Result<Value, String> {
    if case.id != cases::WAVE || studies.len() != 6 || frames.len() != 6 || outcome.runs.len() != 6
    {
        return Err("expected six completed A12 studies".into());
    }
    let setup = cases::Setup(case.setup.as_ref().ok_or("missing A12 setup")?);
    let time = setup.number("final_time_s")?;
    let bias = setup.number("param_h0_m")?;
    if time >= setup.number("breaking_time_s")? || bias <= 0.0 {
        return Err("CAP-6 requires a smooth wave with positive background depth".into());
    }

    let mut runs = Vec::new();
    let mut fields = Vec::new();
    let mut references = Vec::new();
    for (level, n) in [200, 400, 800].into_iter().enumerate() {
        let reference = cases::wave_reference(root, case, level, &studies[2 * level].study)?;
        let source = &case.reference.files[level];
        for (axis, direction) in ["x", "y"].into_iter().enumerate() {
            let i = 2 * level + axis;
            let input = &studies[i];
            let study = &input.study;
            let Run::Hydraulic(run) = &outcome.runs[i] else {
                return Err("expected a hydraulic A12 trace".into());
            };
            let shape = if axis == 0 { (n, 4) } else { (4, n) };
            let bytes = serde_json::to_vec(study).map_err(|e| e.to_string())?;
            if (study.nx, study.ny) != shape
                || (run.nx, run.ny) != shape
                || study.dx != setup.number("domain_length_m")? / n as f64
                || study.dy != study.dx
                || run.elapsed_s != time
                || input.label != format!("{direction}-{n}")
                || run.run_id != input.label
                || run.study_sha256 != sha256(&bytes)
            {
                return Err(format!(
                    "inconsistent A12 study or trace for {direction}-{n}"
                ));
            }
            let rows = rows(&frames[i], axis == 0, &reference)?;
            runs.push(json!({
                "run_id": run.run_id, "direction": direction,
                "nx": run.nx, "ny": run.ny, "spacing_m": study.dx, "elapsed_s": time,
                "steps": run.steps, "study_sha256": run.study_sha256, "trace_sha256": run.trace_sha256,
                "reference_path": source.path, "reference_sha256": source.sha256,
                "rows": rows,
            }));
            fields.push(rows);
        }
        references.push(reference);
    }
    Ok(json!({
        "schema": 1, "case_id": case.id, "setup": setup.0,
        "scope": "CAP-6 research on A12 before breaking only. No guarantee at fronts or for total error.",
        "verification": "Agents compare projected numerical cell means against independent analytical averages under docs/science/precision-adaptable.md section 4.",
        "layout": "Zero-based rows across the strip, cells in increasing longitudinal coordinate. Match row indices across different widths for this transversely uniform wave. Discharges retain global axes.",
        "estimator": "For p=1, eta is the mean absolute difference between coarse depth and pair-averaged fine depth. E is the fine-grid mean absolute depth error.",
        "aggregation": "Require every row. Also report each direction and adjacent grid pair using separate maxima of eta and E over rows.",
        "decision": "Accept for epsilon >= 2 eta, reject below. Truth accepts for epsilon >= E. Intervals in metres include the lower bound and exclude the upper bound. Null upper bound means infinity. All finite pairs receive a decision.",
        "runs": runs,
        "observed": analysis(studies, &fields, &references, 0.0)?,
        "negative_control": {
            "kind": "Synthetic perturbation only. Add the background depth to both numerical grids, leaving the analytical reference unchanged.",
            "analysis": analysis(studies, &fields, &references, bias)?,
        },
    }))
}

fn write_new(root: &Path, path: &Path, data: &[u8]) -> Result<(), String> {
    let work = root.join(".work");
    let full = root.join(path);
    if full.parent() != Some(work.as_path())
        || full.file_name().is_none()
        || !work.symlink_metadata().is_ok_and(|m| m.is_dir())
    {
        return Err("HYDROFLOW_A12_OUTPUT requires a new file directly under .work".into());
    }
    fs::File::create_new(&full)
        .and_then(|mut file| file.write_all(data))
        .map_err(|e| format!("write new A12 archive {}: {e}", full.display()))
}

pub(super) fn retain(
    root: &Path,
    case: &Case,
    studies: &[StudyRun],
    frames: &[Frame],
    outcome: &Outcome,
) -> Result<(), String> {
    let path = std::env::var_os("HYDROFLOW_A12_OUTPUT").ok_or("missing A12 output path")?;
    let data = archive(root, case, studies, frames, outcome)?;
    let bytes = serde_json::to_vec(&data).map_err(|e| format!("encode A12 archive: {e}"))?;
    write_new(root, Path::new(&path), &bytes)
}

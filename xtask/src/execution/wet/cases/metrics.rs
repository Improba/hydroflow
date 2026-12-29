//! Final-time measurements on registered grids, independent of the engine.

#[cfg(test)]
mod tests;

use super::{
    A06, A06_INVARIANTS, Case, DISK, Frame, L01, LAKE, MetricValue, Path, STOKER, Stop, StudyRun,
    TRANSPOSE, VORTEX, WAVE,
};
use crate::{execution::sha256, fsguard, order};
use hydroflow_model::hydraulic::HydraulicStudy;

fn scalar(name: &str, value: f64) -> MetricValue {
    MetricValue {
        name: name.into(),
        value,
        ..Default::default()
    }
}

fn convergence(name: &str, grids: &[i64], errors: Vec<f64>) -> Result<MetricValue, String> {
    let adjacent_orders = order::adjacent_orders(grids, &errors)?;
    Ok(MetricValue {
        name: name.into(),
        value: adjacent_orders
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min),
        grids: grids.to_vec(),
        errors,
        adjacent_orders,
    })
}

// These analytic CSVs use a commented header, with exactly three numeric
// columns: cell center, depth mean and longitudinal discharge mean.
pub(super) fn reference(
    root: &Path,
    case: &Case,
    index: usize,
    study: &HydraulicStudy,
) -> Result<Vec<[f64; 2]>, String> {
    let entry = case
        .reference
        .files
        .get(index)
        .ok_or("missing analytic reference file")?;
    let path = entry
        .path
        .as_deref()
        .ok_or("missing analytic reference path")?;
    let bytes = fsguard::read_confined(root, path)?;
    if entry.sha256.as_deref() != Some(&sha256(&bytes)) {
        return Err(format!("reference digest mismatch for {path}"));
    }
    let text = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
    let module = match case.id.as_str() {
        STOKER => "stoker",
        A06 => "ritter",
        WAVE => "simple_wave",
        L01 if index < 5 => "stoker",
        L01 => "ritter",
        _ => return Err(format!("no analytic strip reference for {}", case.id)),
    };
    let module_header = format!("# module: analytic.{module} version ");
    if !text.lines().any(|s| s.starts_with(&module_header)) {
        return Err(format!("expected {module} reference in {path}"));
    }
    let n = study.nx.max(study.ny);
    let Stop::Time(time) = study.stop else {
        return Err("analytic reference requires a final time".into());
    };
    let time_header = text
        .lines()
        .find_map(|s| s.strip_prefix("# time: "))
        .and_then(|v| v.parse::<f64>().ok());
    if !text.lines().any(|s| s == "# x_center,h,q") || time_header != Some(time) {
        return Err(format!(
            "unexpected reference columns or evaluation time in {path}"
        ));
    }
    let mut profile = Vec::with_capacity(n);
    for line in text
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let mut cols = line.split(',');
        let mut number = || {
            cols.next()
                .and_then(|v| v.parse::<f64>().ok())
                .filter(|v| v.is_finite())
                .ok_or_else(|| format!("invalid reference number in {path}"))
        };
        let x = number()?;
        let h = number()?;
        let q = number()?;
        let center = (profile.len() as f64 + 0.5) * study.dx;
        if cols.next().is_some() || (x - center).abs() > 4.0 * f64::EPSILON * center {
            return Err(format!(
                "reference grid or columns differ in {path} at {center}"
            ));
        }
        profile.push([h, q]);
    }
    if profile.len() != n {
        return Err(format!("expected {n} cells in {path}"));
    }
    Ok(profile)
}

fn row_errors(study: &HydraulicStudy, frame: &Frame, profile: &[[f64; 2]]) -> [f64; 2] {
    let along_x = study.nx > study.ny;
    let longitudinal = if along_x { &frame.qx } else { &frame.qy };
    let mut worst = [0.0_f64; 2];
    for row in 0..study.nx.min(study.ny) {
        let mut sums = [0.0; 2];
        for (k, [h, q]) in profile.iter().enumerate() {
            let at = if along_x {
                row * study.nx + k
            } else {
                k * study.nx + row
            };
            sums[0] += (frame.h[at] - h).abs() * study.dx;
            sums[1] += (longitudinal[at] - q).abs() * study.dx;
        }
        worst[0] = worst[0].max(sums[0]);
        worst[1] = worst[1].max(sums[1]);
    }
    worst
}

fn strip_metrics(
    root: &Path,
    case: &Case,
    runs: &[StudyRun],
    frames: &[Frame],
) -> Result<Vec<MetricValue>, String> {
    if case.id == L01 {
        // Each solution has five independent grid pairs and five locked references.
        let stoker = depth_series(root, case, &runs[..10], &frames[..10], 0, "stoker")?;
        let ritter = depth_series(root, case, &runs[10..], &frames[10..], 5, "ritter")?;
        return Ok(vec![stoker, ritter]);
    }
    if matches!(case.id.as_str(), TRANSPOSE | A06_INVARIANTS) {
        let (x, y) = strip_pair(runs)?;
        let mut gap = 0.0_f64;
        for j in 0..x.ny {
            for i in 0..x.nx {
                gap = gap.max((frames[0].h[j * x.nx + i] - frames[1].h[i * y.nx + j]).abs());
            }
        }
        return Ok(vec![scalar("transposition", gap)]);
    }
    if case.id == WAVE {
        return Ok(vec![depth_series(root, case, runs, frames, 0, "")?]);
    }
    let [h, q] = pair_errors(root, case, 0, runs, frames)?;
    Ok(vec![scalar("l1-depth", h), scalar("l1-discharge", q)])
}

fn depth_series(
    root: &Path,
    case: &Case,
    runs: &[StudyRun],
    frames: &[Frame],
    first_reference: usize,
    family: &str,
) -> Result<MetricValue, String> {
    let mut grids = Vec::new();
    let mut errors = Vec::new();
    for (level, (pair, fields)) in runs.chunks_exact(2).zip(frames.chunks_exact(2)).enumerate() {
        let n = pair[0].study.nx;
        if !family.is_empty()
            && (pair[0].label != format!("{family}-x-{n}")
                || pair[1].label != format!("{family}-y-{n}"))
        {
            return Err(format!("unexpected {family} run at grid {n}"));
        }
        grids.push(n as i64);
        errors.push(pair_errors(root, case, first_reference + level, pair, fields)?[0]);
    }
    let metric = if family.is_empty() {
        "order-depth".into()
    } else {
        format!("order-depth-{family}")
    };
    convergence(&metric, &grids, errors)
}

fn strip_pair(runs: &[StudyRun]) -> Result<(&HydraulicStudy, &HydraulicStudy), String> {
    let x = &runs[0].study;
    let y = &runs[1].study;
    if x.nx != y.ny || x.ny != y.nx || x.nx <= x.ny {
        return Err("expected transposed strip grids".into());
    }
    Ok((x, y))
}

fn pair_errors(
    root: &Path,
    case: &Case,
    reference_index: usize,
    runs: &[StudyRun],
    frames: &[Frame],
) -> Result<[f64; 2], String> {
    let (x, y) = strip_pair(runs)?;
    let profile = reference(root, case, reference_index, x)?;
    let ex = row_errors(x, &frames[0], &profile);
    let ey = row_errors(y, &frames[1], &profile);
    Ok([ex[0].max(ey[0]), ex[1].max(ey[1])])
}

fn vortex(runs: &[StudyRun], frames: &[Frame]) -> Result<Vec<MetricValue>, String> {
    let mut grids = Vec::new();
    let mut series: [Vec<f64>; 3] = Default::default();
    for (run, last) in runs.iter().zip(frames) {
        let s = &run.study;
        grids.push(s.nx as i64);
        // The analytic cell means used for initialization are steady.
        let quantities = [(&s.h, &last.h), (&s.qx, &last.qx), (&s.qy, &last.qy)];
        for (errors, (exact, actual)) in series.iter_mut().zip(quantities) {
            errors.push(
                exact
                    .iter()
                    .zip(actual)
                    .map(|(a, b)| (a - b).abs() * s.dx * s.dy)
                    .sum(),
            );
        }
    }
    ["order-depth", "order-discharge-x", "order-discharge-y"]
        .into_iter()
        .zip(series)
        .map(|(name, errors)| convergence(name, &grids, errors))
        .collect()
}

pub(super) fn evaluate(
    root: &Path,
    case: &Case,
    runs: &[StudyRun],
    frames: &[Frame],
) -> Result<Vec<MetricValue>, String> {
    let expected = match case.id.as_str() {
        LAKE | DISK => return Ok(Vec::new()),
        STOKER | TRANSPOSE | A06 | A06_INVARIANTS => 2,
        L01 => 20,
        WAVE => 6,
        VORTEX => 3,
        _ => return Err(format!("unknown wet case {}", case.id)),
    };
    if frames.len() != expected || runs.len() != expected {
        return Err(format!(
            "expected {expected} final fields and study definitions for {}",
            case.id
        ));
    }
    for (s, f) in runs.iter().zip(frames) {
        for field in [&f.h, &f.qx, &f.qy] {
            if field.len() != s.study.nx * s.study.ny || field.iter().any(|v| !v.is_finite()) {
                return Err("invalid final field".into());
            }
        }
    }
    if case.id == VORTEX {
        vortex(runs, frames)
    } else {
        strip_metrics(root, case, runs, frames)
    }
}

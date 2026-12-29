//! Read the locked Bernoulli cell averages in longitudinal order.

use crate::execution::sha256;
use crate::fsguard::read_confined;
use crate::model::{Case, FileEntry};
use std::path::Path;

const DIR: &str = "validation/reports/gates/r0/steep-bed";
const UNIFORM: &str = "validation/references/analytic/uniform_flow.py";

pub(super) fn bernoulli(
    root: &Path,
    case: &Case,
    grids: &[(usize, f64)],
) -> Result<Vec<Vec<f64>>, String> {
    let files = &case.reference.files;
    if files.len() != 6 {
        return Err("expected all six locked Bernoulli CSV files".into());
    }

    let mut profiles = Vec::with_capacity(grids.len());
    let mut entries = files.iter();
    for &(along, dx) in grids {
        let mut profile = Vec::with_capacity(along);
        // The last grid is split in two, but the center index continues over
        // the break. All other grids are represented by a single file.
        let chunks: &[&str] = if along == 800 {
            &["-upstream", "-downstream"]
        } else {
            &[""]
        };
        for suffix in chunks {
            let path = format!("{DIR}/bernoulli-{along}{suffix}.csv");
            let bytes = read_verified(root, entries.next(), &path)?;
            append_profile(&mut profile, &bytes, along / chunks.len(), dx)
                .map_err(|error| format!("{path}: {error}"))?;
        }
        profiles.push(profile);
    }
    if entries.next().is_some() {
        return Err("unused Bernoulli reference files".into());
    }
    Ok(profiles)
}

pub(super) fn check_uniform_flow(root: &Path, case: &Case) -> Result<(), String> {
    let [entry] = case.reference.files.as_slice() else {
        return Err("expected one locked uniform-flow analytic reference".into());
    };
    read_verified(root, Some(entry), UNIFORM)?;
    Ok(())
}

fn read_verified(root: &Path, entry: Option<&FileEntry>, path: &str) -> Result<Vec<u8>, String> {
    let entry = entry.ok_or_else(|| format!("missing locked reference {path}"))?;
    if entry.path.as_deref() != Some(path) || entry.manifest.is_some() {
        return Err(format!("expected locked reference path {path}"));
    }
    let bytes = read_confined(root, path)?;
    if entry.sha256.as_deref() != Some(sha256(&bytes).as_str()) {
        return Err(format!("reference digest mismatch for {path}"));
    }
    Ok(bytes)
}

fn append_profile(
    profile: &mut Vec<f64>,
    bytes: &[u8],
    rows: usize,
    dx: f64,
) -> Result<(), String> {
    let before = profile.len();
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    for line in text.lines() {
        let index = profile.len();
        let (x, h) = line
            .split_once(',')
            .ok_or_else(|| format!("missing Bernoulli columns at cell {index}"))?;
        let number = |value: &str| {
            value
                .parse::<f64>()
                .ok()
                .filter(|&v| v.is_finite() && v > 0.0)
                .ok_or_else(|| format!("invalid Bernoulli value at cell {index}"))
        };
        let center = (index as f64 + 0.5) * dx;
        if (number(x)? - center).abs() > 4.0 * f64::EPSILON * center {
            return Err(format!("incorrect Bernoulli grid center at cell {index}"));
        }
        profile.push(number(h)?);
    }
    if profile.len() - before != rows {
        return Err(format!("expected {rows} Bernoulli rows in this file"));
    }
    Ok(())
}

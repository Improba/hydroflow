//! Read and validate the locked stationary or terminal strip profiles.

use super::{Case, Path, Stop, Strip};
use crate::{execution::sha256, fsguard};

pub(super) fn read(root: &Path, case: &Case, setup: &Strip) -> Result<Vec<[f64; 2]>, String> {
    let [entry] = case.reference.files.as_slice() else {
        return Err("expected one locked boundary reference file".into());
    };
    let path = entry
        .path
        .as_deref()
        .ok_or("missing boundary reference path")?;
    let bytes = fsguard::read_confined(root, path)?;
    if entry.sha256.as_deref() != Some(&sha256(&bytes)) {
        return Err(format!("boundary reference digest mismatch for {path}"));
    }
    let text = std::str::from_utf8(&bytes).map_err(|error| format!("{path}: {error}"))?;
    parse(text, setup).map_err(|error| format!("{path}: {error}"))
}

fn parse(text: &str, setup: &Strip) -> Result<Vec<[f64; 2]>, String> {
    let expected_time = match setup.stop {
        Stop::Steps(_) => 0.0,
        Stop::Time(seconds) => seconds,
    };
    let time = text
        .lines()
        .find_map(|line| line.strip_prefix("# time: "))
        .and_then(|value| value.split_ascii_whitespace().next())
        .and_then(|value| value.parse::<f64>().ok());
    if time != Some(expected_time) || !text.lines().any(|line| line == "# x_center,h,q") {
        return Err("unexpected reference time or columns".into());
    }
    let mut profile = Vec::with_capacity(setup.along);
    for (index, line) in text
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .enumerate()
    {
        let error = || format!("invalid reference data at longitudinal cell {index}");
        let mut columns = line.split(',');
        let mut number = || {
            columns
                .next()
                .and_then(|value| value.parse::<f64>().ok())
                .filter(|value| value.is_finite())
                .ok_or_else(error)
        };
        let center = number()?;
        let depth = number()?;
        let discharge = number()?;
        if columns.next().is_some()
            || center != (index as f64 + 0.5) * setup.spacing
            || depth != setup.depth
            || discharge <= 0.0
            || (setup.uniform && discharge != setup.discharge)
        {
            return Err(error());
        }
        profile.push([depth, discharge]);
    }
    if profile.len() != setup.along {
        return Err(format!(
            "expected {} reference cells, found {}",
            setup.along,
            profile.len()
        ));
    }
    Ok(profile)
}

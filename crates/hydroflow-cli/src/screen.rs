//! What a person reads on standard error around a run. Scripts read standard output.

use std::io::{Write, stderr};

use hydroflow_app::{
    Omissions, baseless_estimate,
    model::study::{Numerics, Study},
};

use super::Result;

pub fn warn<'a>(sentences: impl IntoIterator<Item = &'a str>) -> Result<()> {
    let mut stderr = stderr().lock();
    for sentence in sentences {
        writeln!(stderr, "warning: {sentence}")?;
    }
    Ok(())
}

/// State what a hydraulic study chose, or what follows when it did not.
pub fn before_run(study: &Study) -> Result<()> {
    let Numerics::Hydraulic { scheme, .. } = &study.numerics else {
        return Ok(());
    };
    let omitted = Omissions::of(study);
    let scheme = serde_json::json!(scheme);
    let scheme = format!("scheme: {}", scheme["kind"].as_str().unwrap_or_default());
    writeln!(
        stderr().lock(),
        "{}\n{}\n{}\n{}",
        omitted.scheme.unwrap_or(&scheme),
        omitted.friction.unwrap_or("friction: Manning"),
        omitted.maximum_maps.unwrap_or("maximum maps: asked for"),
        baseless_estimate(study).unwrap_or("estimate: rests on the initial water alone"),
    )?;
    Ok(())
}

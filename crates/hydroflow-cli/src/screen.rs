//! What a person reads on standard error around a run. Scripts read standard output.

use std::io::{Write, stderr};

use hydroflow_app::{
    GENERAL_NOTE, baseless_estimate,
    model::{
        hydraulic::Scheme,
        study::{Numerics, Study},
    },
    study_notes,
};

use super::Result;

/// Show a text. A full or closed standard error must not stop any work.
pub fn say(text: &str) {
    let _ = writeln!(stderr().lock(), "{text}");
}

/// Show each warning, last the one that says nothing of this run.
pub fn warn<'a>(warnings: impl IntoIterator<Item = &'a str>) {
    let mut warnings: Vec<_> = warnings.into_iter().collect();
    warnings.sort_by_key(|warning| *warning == GENERAL_NOTE);
    for warning in warnings {
        say(&format!("warning: {warning}"));
    }
}

/// Say the scheme of a hydraulic study and what it leaves out. Return the warnings shown.
pub fn before_run(study: &Study) -> Result<Vec<String>> {
    if let Numerics::Hydraulic {
        scheme: Some(scheme),
        ..
    } = &study.numerics
    {
        let name = match scheme {
            Scheme::FirstOrder {} => "first_order",
            Scheme::SecondOrder { .. } => "second_order",
            Scheme::Staggered {} => "staggered",
        };
        say(&format!("scheme: {name}"));
    }
    let notes = study_notes(study)?;
    warn(
        notes
            .iter()
            .map(String::as_str)
            .chain(baseless_estimate(study)),
    );
    Ok(notes)
}

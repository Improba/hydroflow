//! What a study leaves out and what follows, in one place for every command.
//! Nothing is chosen for the user, so each absence that matters is said.

use hydroflow_model::study::{Model, Numerics, Study};

use crate::{Result, rivers};

pub(crate) const NO_FRICTION: &str = "No friction: numerics.manning is absent, so nothing on the bed slows the water. Depths, \
     speeds and arrival times depend on it.";
pub(crate) const NO_SCHEME: &str = "No scheme chosen: numerics.scheme is absent, so the first-order scheme runs. Results \
     depend on the scheme.";
pub(crate) const NO_MAPS: &str = "No maximum maps: outputs.hazard is absent. Maximum maps, arrivals and durations cannot be \
     exported from this run.";

/// Absences that change the calculation. The run keeps them in its warnings, so each fits in a label.
pub(crate) fn omissions(study: &Study) -> impl Iterator<Item = String> {
    let (friction, scheme) = match &study.numerics {
        Numerics::Hydraulic {
            manning, scheme, ..
        } => (manning.is_none(), scheme.is_none()),
        Numerics::Dummy { .. } => (false, false),
    };
    let friction = friction.then_some(NO_FRICTION);
    let scheme = scheme.then_some(NO_SCHEME);
    friction.into_iter().chain(scheme).map(String::from)
}

/// What to tell of a valid study before any run.
pub fn study_notes(study: &Study) -> Result<Vec<String>> {
    match study.model {
        Model::Swe2d => Ok(notes(study, rivers::notes(&study.hydraulic_study()?)?)),
        Model::Dummy => Ok(Vec::new()),
    }
}

pub(crate) fn notes(study: &Study, rivers: Vec<String>) -> Vec<String> {
    let maps = study.outputs.hazard.is_none().then(|| NO_MAPS.into());
    omissions(study).chain(maps).chain(rivers).collect()
}

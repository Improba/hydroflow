//! What a study leaves out and what follows, in one place for every command.
//! Nothing is chosen for the user, so each absence that matters is said.

use hydroflow_model::study::{Model, Numerics, Study};

use crate::{Result, rivers};

/// One sentence for each absent choice. Each fits in a label.
#[derive(Clone, Copy, Debug, Default)]
pub struct Omissions {
    pub friction: Option<&'static str>,
    pub scheme: Option<&'static str>,
    pub maximum_maps: Option<&'static str>,
}

impl Omissions {
    pub fn of(study: &Study) -> Self {
        let Numerics::Hydraulic {
            manning, scheme, ..
        } = &study.numerics
        else {
            return Self::default();
        };
        Self {
            friction: manning.is_none().then_some(
                "No friction: numerics.manning is absent, so nothing on the bed slows the water. \
                 Depths, speeds and arrival times depend on it.",
            ),
            scheme: scheme.is_none().then_some(
                "No scheme chosen: numerics.scheme is absent, so the first-order scheme runs. \
                 Results depend on the scheme.",
            ),
            maximum_maps: study.outputs.hazard.is_none().then_some(
                "No maximum maps: outputs.hazard is absent. Maxima, arrivals and durations cannot \
                 be read after the run without running again.",
            ),
        }
    }

    /// Those that change the calculation. The run keeps them in its warnings.
    pub(crate) fn of_calculation(&self) -> impl Iterator<Item = String> {
        [self.friction, self.scheme]
            .into_iter()
            .flatten()
            .map(String::from)
    }
}

/// What to tell of a valid study before any run.
pub fn study_notes(study: &Study) -> Result<Vec<String>> {
    if study.model != Model::Swe2d {
        return Ok(Vec::new());
    }
    let omissions = Omissions::of(study);
    let mut notes: Vec<_> = omissions.of_calculation().collect();
    notes.extend(omissions.maximum_maps.map(String::from));
    notes.extend(rivers::notes(&study.hydraulic_study()?)?);
    Ok(notes)
}

use hydroflow_model::{contract::Label, study::Study};

use crate::{Error, Result};

/// Return an independent study document, retaining the complete original configuration.
pub fn duplicate_variant(study: &Study, name: &Label) -> Result<Study> {
    study.validate()?;
    if name.as_str().trim() == study.name.as_str().trim() {
        return Err(Error::invalid(
            "choose a distinct name for the study variant",
        ));
    }
    let mut variant = study.clone();
    variant.name = name.clone();
    Ok(variant)
}

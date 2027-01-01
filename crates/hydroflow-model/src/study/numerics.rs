//! Reads numerics as one set of fields, so that a refusal names the faulty or missing ones.
//! Untagged variants would only tell that none of them matches.

use serde::{Deserialize, Deserializer, de::Error};

use super::{DummyWarning, Numerics};
use crate::{
    contract::{Count, present},
    hydraulic::{Manning, Scheme},
};

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Fields {
    #[serde(deserialize_with = "present")]
    time_step_s: Option<Count>,
    #[serde(deserialize_with = "present")]
    warning: Option<DummyWarning>,
    #[serde(deserialize_with = "present")]
    gravity: Option<f64>,
    #[serde(deserialize_with = "present")]
    cfl: Option<f64>,
    #[serde(deserialize_with = "present")]
    dry_depth: Option<f64>,
    #[serde(deserialize_with = "present")]
    manning: Option<Manning>,
    #[serde(deserialize_with = "present")]
    scheme: Option<Scheme>,
    #[serde(deserialize_with = "present")]
    max_runtime_ms: Option<Count>,
    #[serde(deserialize_with = "present")]
    threads: Option<Count>,
}

impl<'de> Deserialize<'de> for Numerics {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let fields = Fields::deserialize(deserializer)?;
        if fields.time_step_s.is_some() || fields.warning.is_some() {
            fields.dummy()
        } else {
            fields.hydraulic()
        }
        .map_err(D::Error::custom)
    }
}

impl Fields {
    fn dummy(self) -> Result<Numerics, String> {
        let hydraulic = self.gravity.is_some()
            || self.cfl.is_some()
            || self.dry_depth.is_some()
            || self.manning.is_some()
            || self.scheme.is_some()
            || self.max_runtime_ms.is_some()
            || self.threads.is_some();
        if hydraulic {
            return Err("`time_step_s` and `warning` are for model dummy, \
                 every other field is for model swe_2d"
                .into());
        }
        match (self.time_step_s, self.warning) {
            (Some(time_step_s), Some(warning)) => Ok(Numerics::Dummy {
                time_step_s,
                warning,
            }),
            (time_step_s, warning) => Err(missing(&[
                ("time_step_s", time_step_s.is_none()),
                ("warning", warning.is_none()),
            ])),
        }
    }

    fn hydraulic(self) -> Result<Numerics, String> {
        match (self.gravity, self.cfl, self.dry_depth, self.threads) {
            (Some(gravity), Some(cfl), Some(dry_depth), Some(threads)) => Ok(Numerics::Hydraulic {
                gravity,
                cfl,
                dry_depth,
                manning: self.manning,
                scheme: self.scheme,
                max_runtime_ms: self.max_runtime_ms,
                threads,
            }),
            (gravity, cfl, dry_depth, threads) => Err(missing(&[
                ("gravity", gravity.is_none()),
                ("cfl", cfl.is_none()),
                ("dry_depth", dry_depth.is_none()),
                ("threads", threads.is_none()),
            ])),
        }
    }
}

fn missing(fields: &[(&str, bool)]) -> String {
    let names: Vec<_> = (fields.iter().filter(|(_, absent)| *absent))
        .map(|(name, _)| format!("`{name}`"))
        .collect();
    format!("missing {}", names.join(", "))
}

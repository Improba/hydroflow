//! Reads numerics as one set of fields, so that a refusal names the faulty or missing ones.
//! Untagged variants would only tell that none of them matches.

use std::fmt;

use serde::{
    Deserialize, Deserializer,
    de::{Error, MapAccess, Visitor, value::MapAccessDeserializer},
};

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

/// Takes an object only. The derived reader would also take a list of values.
struct Object;

impl<'de> Visitor<'de> for Object {
    type Value = Numerics;

    fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("an object")
    }

    fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<Numerics, M::Error> {
        let fields = Fields::deserialize(MapAccessDeserializer::new(map))?;
        fields.resolve().map_err(M::Error::custom)
    }
}

impl<'de> Deserialize<'de> for Numerics {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(Object)
    }
}

impl Fields {
    fn resolve(self) -> Result<Numerics, String> {
        let dummy = [
            ("time_step_s", self.time_step_s.is_some()),
            ("warning", self.warning.is_some()),
        ];
        let hydraulic = [
            ("gravity", self.gravity.is_some()),
            ("cfl", self.cfl.is_some()),
            ("dry_depth", self.dry_depth.is_some()),
            ("threads", self.threads.is_some()),
        ];
        let any = |fields: &[(&str, bool)]| fields.iter().any(|(_, given)| *given);
        let option =
            self.manning.is_some() || self.scheme.is_some() || self.max_runtime_ms.is_some();
        match (any(&dummy), option || any(&hydraulic)) {
            (true, true) => {
                return Err("`time_step_s` and `warning` are for model dummy, \
                     every other field is for model swe_2d"
                    .into());
            }
            (false, false) => {
                return Err(format!(
                    "missing {} for model swe_2d, or {} for model dummy",
                    missing(&hydraulic),
                    missing(&dummy)
                ));
            }
            (true, false) => (self.time_step_s.zip(self.warning))
                .map(|(time_step_s, warning)| Numerics::Dummy {
                    time_step_s,
                    warning,
                })
                .ok_or(&dummy[..]),
            (false, true) => (self.gravity.zip(self.cfl))
                .zip(self.dry_depth.zip(self.threads))
                .map(
                    |((gravity, cfl), (dry_depth, threads))| Numerics::Hydraulic {
                        gravity,
                        cfl,
                        dry_depth,
                        manning: self.manning,
                        scheme: self.scheme,
                        max_runtime_ms: self.max_runtime_ms,
                        threads,
                    },
                )
                .ok_or(&hydraulic[..]),
        }
        .map_err(|fields| format!("missing {}", missing(fields)))
    }
}

fn missing(fields: &[(&str, bool)]) -> String {
    let names: Vec<_> = (fields.iter().filter(|(_, given)| !given))
        .map(|(name, _)| format!("`{name}`"))
        .collect();
    names.join(", ")
}

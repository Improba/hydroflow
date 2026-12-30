use std::{collections::BTreeSet, fmt};

use hydroflow_model::study::Study;
use serde::{
    Deserialize,
    de::{self, DeserializeOwned, MapAccess, SeqAccess, Visitor},
};

use crate::{Error, Result};

/// Check names before any adapters can collect a JSON object into a map.
/// Decode the original tokens a second time to preserve integer vs float syntax.
pub fn decode_json<T: DeserializeOwned>(input: &[u8]) -> Result<T> {
    serde_json::from_slice::<Unique>(input)
        .map_err(|why| Error::invalid(format!("Correct the JSON document: {why}")))?;
    let mut decoder = serde_json::Deserializer::from_slice(input);
    serde_path_to_error::deserialize(&mut decoder)
        .map_err(|why| Error::invalid(format!("Correct {why}")))
}

pub fn validate_study(input: &[u8]) -> Result<Study> {
    if !input.trim_ascii_start().starts_with(b"{") {
        return Err(Error::invalid(
            "Correct the study: provide a JSON object with named fields",
        ));
    }
    let study: Study = decode_json(input).map_err(|why| {
        Error::invalid(format!(
            "{why}. Use the version 1 study fields, metres (_m), whole seconds (_s) and UTC timestamps."
        ))
    })?;
    study
        .validate()
        .map_err(|why| Error::invalid(format!("Correct the study: {why}")))?;
    Ok(study)
}

/// Keep the public adapters on their advertised synthetic contract until
/// they can label, resume and explain hydraulic runs consistently.
pub fn validate_public_study(input: &[u8]) -> Result<Study> {
    let study = validate_study(input)?;
    if study.model != hydroflow_model::study::Model::Dummy {
        return Err(Error::invalid(
            "This interface accepts only the dummy model. Hydraulic execution is under verification.",
        ));
    }
    Ok(study)
}

struct Unique;

impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: de::Deserializer<'de>>(decoder: D) -> std::result::Result<Self, D::Error> {
        decoder.deserialize_any(Unique)
    }
}

impl<'de> Visitor<'de> for Unique {
    type Value = Unique;

    fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("a JSON value with unique object keys")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> std::result::Result<Self, M::Error> {
        let mut keys = BTreeSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if keys.contains(&key) {
                return Err(de::Error::custom(format!(
                    "remove the duplicate key {key:?}"
                )));
            }
            keys.insert(key);
            map.next_value::<Unique>()?;
        }
        Ok(self)
    }

    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> std::result::Result<Self, S::Error> {
        while seq.next_element::<Unique>()?.is_some() {}
        Ok(self)
    }

    fn visit_unit<E>(self) -> std::result::Result<Self, E> {
        Ok(self)
    }
    fn visit_str<E>(self, _: &str) -> std::result::Result<Self, E> {
        Ok(self)
    }
    fn visit_i64<E>(self, _: i64) -> std::result::Result<Self, E> {
        Ok(self)
    }
    fn visit_u64<E>(self, _: u64) -> std::result::Result<Self, E> {
        Ok(self)
    }
    fn visit_f64<E>(self, _: f64) -> std::result::Result<Self, E> {
        Ok(self)
    }
    fn visit_bool<E>(self, _: bool) -> std::result::Result<Self, E> {
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DUMMY: &str = include_str!("../../hydroflow-model/examples/dummy.json");

    #[test]
    fn report_invalid_fields_and_units_before_launch() {
        validate_study(DUMMY.as_bytes()).unwrap();
        assert!(
            validate_study(b"[]")
                .unwrap_err()
                .to_string()
                .contains("object")
        );
        for (old, new, hint) in [
            (r#""time_step_s": 1,"#, "", "time_step_s"),
            ("cell_width_m", "cell_width_ft", "cell_width_m"),
            (r#""rows": 3"#, r#""rows": 42.0"#, "rows"),
            (
                r#""rows": 3"#,
                r#""rows": 3, "r\u006fws": 3"#,
                "duplicate key",
            ),
            (r#""every_steps": 2"#, r#""every_steps": 3"#, "every_steps"),
            (
                r#""schema_version": 1"#,
                r#""schema_version": 999"#,
                "schema_version",
            ),
            ("2026-01-01T00:00:00.000Z", "2026-02-31T00:00:00Z", "UTC"),
        ] {
            let bad = DUMMY.replacen(old, new, 1);
            let error = validate_study(bad.as_bytes()).unwrap_err().to_string();
            assert!(error.contains("Correct") && error.contains(hint), "{error}");
        }
    }

    #[test]
    fn public_inputs_never_label_hydraulic_output_as_synthetic() {
        let study = include_bytes!("../../hydroflow-model/examples/hydraulic.json");
        validate_study(study).unwrap();
        assert!(
            validate_public_study(study)
                .unwrap_err()
                .to_string()
                .contains("dummy")
        );
        for op in [
            crate::operations::Operation::Validate,
            crate::operations::Operation::Launch,
        ] {
            assert_eq!(op.input_schema()["$defs"]["Model"]["const"], "dummy");
        }
    }

    #[test]
    fn check_untyped_inputs_before_adapters_can_erase_evidence() {
        for input in [r#"[{"a":null,"a":true}]"#, "true false", "1e9999"] {
            assert!(decode_json::<serde_json::Value>(input.as_bytes()).is_err());
        }
    }
}

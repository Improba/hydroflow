use std::fmt;

use serde::{Deserialize, Deserializer, de};

use super::{Boundary, Signal, zero_signal};
use crate::contract::present;

// Serde's regular external tagging also accepts {"wall":null} and
// {"outflow":null}. Limit object tags to the variants that carry fields.
#[derive(Deserialize)]
#[serde(remote = "Boundary", rename_all = "snake_case", deny_unknown_fields)]
enum BoundaryObject {
    Level {
        stage_m: Signal,
        #[serde(default = "zero_signal")]
        tangent_m_s: Signal,
    },
    Discharge {
        inflow_m2_s: Signal,
        #[serde(default = "zero_signal")]
        tangent_m_s: Signal,
    },
    SupercriticalInflow {
        depth_m: Signal,
        inflow_m2_s: Signal,
        #[serde(default = "zero_signal")]
        tangent_m_s: Signal,
    },
    RiverInflow {
        discharge_m3_s: Signal,
        #[serde(default, deserialize_with = "present")]
        slope: Option<f64>,
    },
    RiverLevel {
        stage_m: Signal,
    },
    NormalDepth {
        slope: f64,
    },
    Periodic {
        bed_offset_m: f64,
    },
}

impl<'de> Deserialize<'de> for Boundary {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(BoundaryVisitor)
    }
}

struct BoundaryVisitor;

impl<'de> de::Visitor<'de> for BoundaryVisitor {
    type Value = Boundary;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a wall or outflow name or a boundary object")
    }

    fn visit_str<E: de::Error>(self, name: &str) -> Result<Boundary, E> {
        match name {
            "wall" => Ok(Boundary::Wall),
            "outflow" => Ok(Boundary::Outflow),
            _ => Err(E::unknown_variant(name, &["wall", "outflow"])),
        }
    }

    fn visit_map<A: de::MapAccess<'de>>(self, map: A) -> Result<Boundary, A::Error> {
        BoundaryObject::deserialize(de::value::MapAccessDeserializer::new(map))
    }
}

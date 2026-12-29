use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

use crate::{
    contract::Count,
    coordinates::{EpsgCode, PixelRegistration, ProjectedCrs, RowOrder, VerticalDatum},
};

impl Serialize for EpsgCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u32(self.get())
    }
}

impl<'de> Deserialize<'de> for EpsgCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = Count::deserialize(deserializer)?;
        Self::new(code.get()).map_err(D::Error::custom)
    }
}

impl JsonSchema for EpsgCode {
    fn schema_name() -> Cow<'static, str> {
        "EpsgCode".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        Count::json_schema(generator)
    }
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(remote = "ProjectedCrs", deny_unknown_fields)]
pub(super) struct ProjectedCrsWire {
    epsg: EpsgCode,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(remote = "PixelRegistration", rename_all = "snake_case")]
pub(super) enum PixelRegistrationWire {
    CellCorner,
    CellCentre,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(remote = "RowOrder", rename_all = "snake_case")]
pub(super) enum RowOrderWire {
    NorthToSouth,
    SouthToNorth,
}

pub(super) mod vertical_datum {
    use super::*;

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
    #[schemars(rename = "VerticalDatum")]
    pub(in crate::study) enum Wire {
        Unknown {},
        Epsg { epsg: EpsgCode },
    }

    pub(in crate::study) fn serialize<S: Serializer>(
        datum: &VerticalDatum,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let wire = match *datum {
            VerticalDatum::Unknown => Wire::Unknown {},
            VerticalDatum::Epsg(epsg) => Wire::Epsg { epsg },
        };
        wire.serialize(serializer)
    }

    pub(in crate::study) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<VerticalDatum, D::Error> {
        Ok(match Wire::deserialize(deserializer)? {
            Wire::Unknown {} => VerticalDatum::Unknown,
            Wire::Epsg { epsg } => VerticalDatum::Epsg(epsg),
        })
    }
}

//! Stable codes for the sentences that a person reads, so that Studio can say them in its language.
//! A sentence is recognised by the very text that writes it, so an archive that only kept the
//! sentence has its code too. Any other sentence has none and is shown as it is.

use std::{collections::BTreeMap, fmt::Display};

use serde::Serialize;
use serde_json::Value;

use crate::{
    draft,
    rivers::{MAXIMUM, NO_SLOPE, SIDES, STAGGERED, TORRENT},
    terrain::MISSING_CELLS,
    worker::hydraulic::{DEADLINE_WARNING, SIGNAL_WARNING, warnings::*},
};

/// A code and the values of its sentence, in their order. A value can be a phrase itself.
#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct Phrase {
    code: &'static str,
    values: Vec<Part>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
#[serde(untagged)]
enum Part {
    Text(String),
    Phrase(Phrase),
}

/// Codes by sentence.
pub type Codes = BTreeMap<String, Phrase>;

/// Codes never change meaning. The first template that fits wins, and `{}` stands for a value.
const PHRASES: &[(&str, &str)] = &[
    ("refused", draft::REFUSED),
    ("draft_changed_on_disk", draft::CHANGED_ON_DISK),
    ("draft_unknown", draft::UNKNOWN),
    ("cells_not_square", draft::NOT_SQUARE),
    ("opening_off_ground", draft::OFF_GROUND),
    ("opening_no_width", draft::NO_WIDTH),
    ("openings_overlap", draft::OVERLAP),
    ("place_outside", draft::OUTSIDE),
    ("places_same_name", draft::SAME_NAME),
    ("places_too_many", draft::TOO_MANY_PLACES),
    ("level_below_ground", draft::BELOW_GROUND),
    ("slope_needs_roughness", draft::SLOPE_NEEDS_ROUGHNESS),
    ("threshold_too_small", draft::SMALL_THRESHOLD),
    (
        "label",
        "expected a nonblank label of at most 160 characters without control codes{}",
    ),
    ("positive_number", "expected a positive finite number"),
    ("positive_number", "expected a positive count"),
    ("positive_number", "invalid type: {}, expected {}"),
    ("positive_number", "invalid value: {}, expected {}"),
    ("terrain_missing_cells", MISSING_CELLS),
    (
        "terrain_date",
        "expected a source date YYYY, YYYY-MM or YYYY-MM-DD{}",
    ),
    (
        "terrain_vertical_missing",
        "terrain is missing a vertical CRS or metre elevation units; \
         supply a source-backed vertical reference",
    ),
    ("terrain_vertical", "terrain vertical reference EPSG:{}"),
    ("terrain_vertical", "GeoKey 4096 {}"),
    ("terrain_vertical", "GeoKey 4099 {}"),
    ("terrain_horizontal", "GeoKey {}"),
    ("terrain_horizontal", "user-defined GeoKey {}"),
    ("terrain_file", "GeoTIFF {}"),
    ("terrain_file", "terrain ZIP{}"),
    (
        "terrain_file",
        "terrain input must be a GeoTIFF or a ZIP containing one GeoTIFF",
    ),
    ("river_no_slope", NO_SLOPE),
    ("river_torrent", TORRENT),
    ("staggered", STAGGERED),
    ("maximum_too_high", MAXIMUM),
    ("no_friction", crate::omissions::NO_FRICTION),
    ("no_scheme", crate::omissions::NO_SCHEME),
    ("no_maximum_maps", crate::omissions::NO_MAPS),
    ("outflow_approximate", APPROXIMATE_OUTFLOW),
    ("outflow_backflow", BACKFLOW),
    ("level_loose", LOOSE_LEVEL),
    ("inlet_torrential", TORRENTIAL_INLET),
    ("faces_meet", MEETING),
    ("faces_meet_trial", TRIAL),
    ("time_limit", DEADLINE_WARNING),
    ("stop_requested", SIGNAL_WARNING),
];

/// Where a river enters or two faces meet.
const PLACES: &[(&str, &str)] = &[
    ("side_part", "{} side, segment {} from the {}"),
    ("side_parts", "{} side, segments {} and {} from the {}"),
    ("side_width", "{} side, {} m wide"),
    ("side", "{} side"),
];

/// Write a sentence from its template.
pub(crate) fn fill(template: &str, values: &[&dyn Display]) -> String {
    let mut parts = template.split("{}");
    let mut text = parts.next().unwrap_or_default().to_owned();
    for (value, part) in values.iter().zip(parts) {
        text += &format!("{value}{part}");
    }
    text
}

fn values<'a>(template: &str, text: &'a str) -> Option<Vec<&'a str>> {
    let mut parts: Vec<_> = template.split("{}").collect();
    let mut rest = text.strip_prefix(parts.remove(0))?;
    let Some(last) = parts.pop() else {
        return rest.is_empty().then(Vec::new);
    };
    let mut values = Vec::new();
    for part in parts {
        let (value, after) = rest.split_once(part)?;
        values.push(value);
        rest = after;
    }
    values.push(rest.strip_suffix(last)?);
    Some(values)
}

fn find(table: &[(&'static str, &str)], text: &str) -> Option<Phrase> {
    // A refusal quotes a sentence without its full stop.
    let text = text.strip_suffix('.').unwrap_or(text);
    table.iter().find_map(|&(code, template)| {
        let found = values(template.strip_suffix('.').unwrap_or(template), text)?;
        let part = |value: &str| {
            let place = find(PLACES, value).filter(|place| match &place.values[0] {
                Part::Text(side) => SIDES.contains(&side.as_str()),
                Part::Phrase(_) => false,
            });
            let inner = || (code == "refused").then(|| find(PHRASES, value))?;
            (place.or_else(inner)).map_or_else(|| Part::Text(value.into()), Part::Phrase)
        };
        Some(Phrase {
            code,
            values: found.into_iter().map(part).collect(),
        })
    })
}

/// Codes of the sentences that have one.
pub fn codes<'a>(sentences: impl IntoIterator<Item = &'a str>) -> Codes {
    let coded = |text: &str| Some((text.to_owned(), find(PHRASES, text)?));
    sentences.into_iter().filter_map(coded).collect()
}

/// The same for every text of a response.
pub fn codes_in(value: &Value) -> Codes {
    match value {
        Value::String(text) => codes([text.as_str()]),
        Value::Array(items) => items.iter().flat_map(codes_in).collect(),
        Value::Object(fields) => fields.values().flat_map(codes_in).collect(),
        _ => Codes::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn read(text: &str) -> Value {
        serde_json::to_value(find(PHRASES, text)).unwrap()
    }

    #[test]
    fn every_template_is_read_back_as_its_own_code() {
        for &(code, template) in PHRASES {
            let text = fill(template, &[&"1", &"2", &"3", &"4"]);
            assert_eq!(read(&text)["code"], code, "{text}");
        }
    }

    #[test]
    fn places_and_refusals_keep_their_values() {
        let place = crate::rivers::place(3, &[2]);
        assert_eq!(
            read(&fill(NO_SLOPE, &[&place])),
            json!({"code": "river_no_slope", "values": [
                {"code": "side_part", "values": ["north", "3", "west"]}
            ]})
        );
        let wide = "west side, 12.5 m wide";
        assert_eq!(
            read(&fill(TORRENT, &[&wide]))["values"][0],
            json!({"code": "side_width", "values": ["west", "12.5"]})
        );
        let refused = fill(draft::REFUSED, &[&"places", &draft::SAME_NAME]);
        assert_eq!(
            read(&refused),
            json!({"code": "refused", "values": ["places", {"code": "places_same_name", "values": []}]})
        );
    }

    #[test]
    fn an_unknown_sentence_has_no_code() {
        let response =
            json!({"message": "Something else.", "name": "north side", "notes": [STAGGERED]});
        let found = codes_in(&response);
        assert_eq!(found.keys().collect::<Vec<_>>(), [STAGGERED]);
    }
}

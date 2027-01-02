//! Stable codes for the sentences that a person reads, so that Studio can say them in its language.
//! A sentence is recognised by the very text that writes it, so an archive that only kept the
//! sentence has its code too. Both sides share one constant, so they cannot drift apart. Any other
//! sentence has none and is shown as it is.

use std::collections::BTreeMap;

pub(crate) use hydroflow_geo::sentences::fill;
use hydroflow_geo::{SOURCE_DATE_RULE, sentences as terrain};
use hydroflow_model::contract::{LABEL_RULE, POSITIVE_COUNT, POSITIVE_NUMBER};
use serde::Serialize;
use serde_json::Value;

use crate::{
    draft,
    export::place::{AT_END, MEAN_AT_END},
    rivers::{
        MAXIMUM, NO_SLOPE, SIDE, SIDE_PART, SIDE_PARTS, SIDE_WIDTH, SIDES, STAGGERED, TORRENT,
    },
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

/// Codes never change meaning. No sentence fits two of them, and `{}` stands for a value.
const PHRASES: &[(&str, &str)] = &[
    ("run_damaged", crate::DAMAGED_RUN),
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
    ("curve_late_start", draft::LATE_START),
    ("curve_not_later", draft::NOT_LATER),
    ("curve_negative", draft::NEGATIVE),
    ("curve_too_many", draft::TOO_MANY_POINTS),
    ("curve_too_short", draft::TOO_SHORT),
    ("level_too_low", draft::LOW_LEVEL),
    ("threshold_too_small", draft::SMALL_THRESHOLD),
    ("whole_seconds", draft::WHOLE_SECONDS),
    ("terrain_too_large", draft::TOO_LARGE),
    ("terrain_too_long", draft::TOO_LONG),
    ("label", LABEL_RULE),
    ("positive_number", POSITIVE_NUMBER),
    ("positive_number", POSITIVE_COUNT),
    ("terrain_missing_cells", MISSING_CELLS),
    ("terrain_date", SOURCE_DATE_RULE),
    ("terrain_vertical_missing", terrain::NO_VERTICAL),
    ("terrain_vertical", terrain::OTHER_VERTICAL),
    ("terrain_vertical", terrain::OTHER_VERTICAL_UNITS),
    ("terrain_horizontal", terrain::NOT_PROJECTED),
    ("terrain_horizontal", terrain::NO_PROJECTION),
    ("terrain_horizontal", terrain::OTHER_PROJECTION),
    ("terrain_file", terrain::NOT_A_TERRAIN_FILE),
    ("terrain_file", terrain::NOT_ONE_MEMBER),
    ("terrain_file", terrain::NOT_ONE_IMAGE),
    ("terrain_file", terrain::NOT_ONE_BAND),
    ("terrain_compression", terrain::COMPRESSION),
    ("zone_outside", terrain::OUTSIDE),
    ("zone_empty", terrain::NO_AREA),
    ("zone_too_small", terrain::NO_WHOLE_CELL),
    ("river_no_slope", NO_SLOPE),
    ("river_torrent", TORRENT),
    ("staggered", STAGGERED),
    ("maximum_too_high", MAXIMUM),
    ("highest_at_end", AT_END),
    ("highest_mean_at_end", MEAN_AT_END),
    ("estimate_unknown", crate::estimate::UNKNOWN),
    ("estimate_too_many_steps", crate::estimate::TOO_MANY_STEPS),
    ("no_friction", crate::omissions::NO_FRICTION),
    ("no_scheme", crate::omissions::NO_SCHEME),
    ("no_maximum_maps", crate::omissions::NO_MAPS),
    ("outflow_approximate", APPROXIMATE_OUTFLOW),
    ("outflow_backflow", BACKFLOW),
    ("level_loose", LOOSE_LEVEL),
    ("inlet_torrential", TORRENTIAL_INLET),
    ("faces_meet", MEETING),
    ("faces_meet_trial", TRIAL),
    ("faces_meet_near", NEAR),
    ("time_limit", DEADLINE_WARNING),
    ("stop_requested", SIGNAL_WARNING),
];

/// Where a river enters or two faces meet.
const PLACES: &[(&str, &str)] = &[
    ("side_part", SIDE_PART),
    ("side_parts", SIDE_PARTS),
    ("side_width", SIDE_WIDTH),
    ("side", SIDE),
];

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
    // A refusal quotes a sentence without its full stop, and JSON adds where it stopped reading.
    let text = text.split(" at line ").next().unwrap_or(text);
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

    /// Whatever their values, two sentences that start differently cannot be confused, so the order
    /// of the table decides nothing. The places all start with a side: they are filled in.
    #[test]
    fn no_sentence_has_two_codes() {
        for (index, &(code, template)) in PHRASES.iter().enumerate() {
            let start = template.split("{}").next().unwrap();
            assert!(!start.is_empty(), "{template}");
            for &(other, rival) in &PHRASES[index + 1..] {
                let rival = rival.split("{}").next().unwrap();
                let apart = !start.starts_with(rival) && !rival.starts_with(start);
                assert!(code == other || apart, "{start} | {rival}");
            }
        }
        for &(code, template) in PLACES {
            let text = fill(template, &[&"north", &"1", &"2", &"west"]);
            let fits = PLACES.iter().filter(|(_, rival)| {
                let found = values(rival, &text);
                found.is_some_and(|found| SIDES.contains(&found[0]))
            });
            assert_eq!(fits.map(|place| place.0).collect::<Vec<_>>(), [code]);
        }
    }

    #[test]
    fn a_rule_of_an_answer_keeps_its_code_inside_json() {
        let error =
            serde_json::from_str::<Vec<hydroflow_model::contract::Label>>("[\" \"]").unwrap_err();
        assert!(error.to_string().contains(" at line "), "{error}");
        assert_eq!(read(&error.to_string())["code"], "label");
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

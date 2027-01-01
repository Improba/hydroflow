//! What a user is told of the rivers that enter with the staggered scheme, before the run.

use hydroflow_engine::solver2d::{RiverEntry, river_entries};
use hydroflow_model::{
    hydraulic::{HydraulicStudy, Scheme},
    study::{Model, Study},
};

use crate::{Error, Result};

const SIDES: [&str; 4] = ["west", "east", "south", "north"];

/// A side and its segments in words. Segments count from 1, as the study orders them along its edge.
pub(crate) fn place(side: usize, parts: &[usize]) -> String {
    let name = SIDES[side];
    let from = if side < 2 { "north" } else { "west" };
    match parts {
        [] => format!("{name} side"),
        [part] => format!("{name} side, segment {} from the {from}", part + 1),
        [first, last, ..] => format!(
            "{name} side, segments {} and {} from the {from}",
            first + 1,
            last + 1
        ),
    }
}

/// Warnings that the rivers of a valid study call for. Each fits in a label.
pub(crate) fn notes(study: &HydraulicStudy) -> Result<Vec<String>> {
    if !matches!(study.scheme, Some(Scheme::Staggered {})) {
        return Ok(Vec::new());
    }
    let rivers = river_entries(study).map_err(Error::invalid)?;
    Ok(rivers.iter().filter_map(note).collect())
}

/// What to tell of the rivers of a valid study before any run.
pub fn river_notes(study: &Study) -> Result<Vec<String>> {
    match study.model {
        Model::Swe2d => notes(&study.hydraulic_study()?),
        _ => Ok(Vec::new()),
    }
}

fn note(river: &RiverEntry) -> Option<String> {
    let place = place(river.side, river.part.as_slice());
    if !river.sloped {
        return Some(format!(
            "No river slope given, {place}: the critical level is used. Too much water may enter \
             by the bed. Give the slope upstream."
        ));
    }
    river.torrent.then(|| {
        format!(
            "Torrent by the river slope given, {place}. Its water enters at the critical depth. \
             Only other schemes take its depth."
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_fit_a_label() {
        for (sloped, torrent, expected) in [
            (false, false, "the critical level is used"),
            (true, true, "at the critical depth"),
        ] {
            let river = RiverEntry {
                side: 3,
                part: Some(99_998),
                sloped,
                torrent,
            };
            let text = note(&river).unwrap();
            assert!(text.contains(expected));
            assert!(text.contains("north side, segment 99999 from the west"));
            hydroflow_model::contract::Label::new(&text).unwrap();
        }
    }
}

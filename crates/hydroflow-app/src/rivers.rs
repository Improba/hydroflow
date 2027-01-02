//! What a user is told of a study with the staggered scheme before its first step: what holds for
//! every such study, then the rivers that enter.

use hydroflow_engine::solver2d::{RiverEntry, river_entries};
use hydroflow_model::{
    hydraulic::{Boundaries, Boundary::*, HydraulicStudy, Scheme, Signal, Stop},
    study::{Numerics, Study},
};

use crate::{Error, Result, fine_cells::short, phrases::fill};

/// S-24 in docs/science/limits.md.
pub(crate) const STAGGERED: &str = "Experimental scheme: maximum levels can be too high where a steep front reflects or meets \
     slow water. A finer grid does not help.";

/// S-24 again, for a maximum read or exported away from the warnings of its run.
pub(crate) const MAXIMUM: &str = "This maximum can be too high where a steep wave is thrown back or meets slow water. \
    Do not rely on it alone at such a place.";

pub(crate) const NO_SLOPE: &str = "No river slope given, {}: its level may be too low. The deepest part may take too much \
     flow. Give the slope upstream.";
pub(crate) const TORRENT: &str = "Torrent by the river slope given, {}. Entry speed is capped at critical, less in deep \
     water. Check the slope.";

pub(crate) const SIDES: [&str; 4] = ["west", "east", "south", "north"];

/// Where a river enters or two faces meet.
pub(crate) const SIDE: &str = "{} side";
pub(crate) const SIDE_PART: &str = "{} side, segment {} from the {}";
pub(crate) const SIDE_PARTS: &str = "{} side, segments {} and {} from the {}";
pub(crate) const SIDE_WIDTH: &str = "{} side, {} m wide";

/// A side and its segments in words. Segments count from 1, as the study orders them along its edge.
pub(crate) fn place(side: usize, parts: &[usize]) -> String {
    let name = SIDES[side];
    let from = if side < 2 { "north" } else { "west" };
    match parts {
        [] => fill(SIDE, &[&name]),
        [part] => fill(SIDE_PART, &[&name, &(part + 1), &from]),
        [first, last, ..] => fill(SIDE_PARTS, &[&name, &(first + 1), &(last + 1), &from]),
    }
}

/// What goes with the maxima of a study with the staggered scheme.
pub(crate) fn maximum_note(study: &Study) -> Option<&'static str> {
    let Numerics::Hydraulic { scheme, .. } = &study.numerics else {
        return None;
    };
    matches!(scheme, Some(Scheme::Staggered {})).then_some(MAXIMUM)
}

/// Warnings of a valid study with the staggered scheme, none otherwise. Each fits in a label.
pub(crate) fn notes(study: &HydraulicStudy) -> Result<Vec<String>> {
    let mut notes = entries(study)?;
    if matches!(study.scheme, Some(Scheme::Staggered {})) {
        notes.push(STAGGERED.into());
    }
    Ok(notes)
}

/// Those of the rivers only, for a verification trace.
pub(crate) fn entries(study: &HydraulicStudy) -> Result<Vec<String>> {
    if !matches!(study.scheme, Some(Scheme::Staggered {})) {
        return Ok(Vec::new());
    }
    let rivers = river_entries(&until_end(study)).map_err(Error::invalid)?;
    let entry = |river: &RiverEntry| match (&rivers[..], &study.boundaries) {
        // Nobody numbers the parts of a side when only one river enters.
        ([_], Some(sides)) => fill(
            SIDE_WIDTH,
            &[&SIDES[river.side], &width(study, sides, river)],
        ),
        _ => place(river.side, river.part.as_slice()),
    };
    Ok((rivers.iter().filter_map(|river| note(river, &entry(river)))).collect())
}

/// A point after the end of the study takes the last value that enters, and calls for no warning.
fn until_end(study: &HydraulicStudy) -> HydraulicStudy {
    let mut study = study.clone();
    if let (Stop::Time(end), Some(sides)) = (&study.stop, &mut study.boundaries) {
        let Boundaries {
            west,
            east,
            south,
            north,
        } = sides;
        for side in [west, east, south, north] {
            let parts = match side {
                Segments { parts, .. } => parts.as_mut_slice(),
                whole => std::slice::from_mut(whole),
            };
            for part in parts {
                if let RiverInflow {
                    discharge_m3_s: q, ..
                } = part
                {
                    let last = q.value_at(*end);
                    if let Signal::Series { samples, .. } = q {
                        let later = samples.iter_mut().filter(|sample| sample.time_s > *end);
                        later.for_each(|sample| sample.value = last);
                    }
                }
            }
        }
    }
    study
}

fn width(study: &HydraulicStudy, sides: &Boundaries, river: &RiverEntry) -> String {
    let side = [&sides.west, &sides.east, &sides.south, &sides.north][river.side];
    let cells = 0..if river.side < 2 { study.ny } else { study.nx };
    let open = cells.filter(|at| side.part_at(*at) == river.part.unwrap_or(0));
    short(open.count() as f64 * study.dx)
}

fn note(river: &RiverEntry, place: &str) -> Option<String> {
    if !river.sloped {
        return Some(fill(NO_SLOPE, &[&place]));
    }
    river.torrent.then(|| fill(TORRENT, &[&place]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_fit_a_label() {
        hydroflow_model::contract::Label::new(STAGGERED).unwrap();
        for (sloped, torrent, expected) in [
            (false, false, "its level may be too low"),
            (true, true, "capped at critical"),
        ] {
            let river = RiverEntry {
                side: 3,
                part: Some(9_999_998),
                sloped,
                torrent,
            };
            let text = note(&river, &place(3, &[9_999_998])).unwrap();
            assert!(text.contains(expected));
            assert!(text.contains("north side, segment 9999999 from the west"));
            hydroflow_model::contract::Label::new(&text).unwrap();
        }
    }
}

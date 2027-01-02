//! `at`: the maxima of a run at one place, for a person and for scripts.

use std::{ffi::OsString, path::Path};

use hydroflow_app::{
    Application,
    export::{Place, PlaceReading, PlaceThreshold},
    model::{
        contract::{Finite, Label},
        manifest::{RunId, RunState},
        study::StudyPoint,
    },
};

use super::{Failure, Result, USAGE_ERROR, json, screen};

pub fn read(root: &Path, id: &RunId, place: &[OsString]) -> Result<u8> {
    let texts: Option<Vec<_>> = place.iter().map(|text| text.to_str()).collect();
    let usage = |error| Failure::new(USAGE_ERROR, error);
    let place = match texts.ok_or_else(Failure::usage)?[..] {
        [probe] => Place::Probe(Label::new(probe).map_err(usage)?),
        [easting, northing] => {
            let metres = |text: &str| {
                let value = text.parse().map_err(|_| Failure::usage())?;
                Finite::new(value).map_err(usage)
            };
            Place::Position(StudyPoint {
                easting_m: metres(easting)?,
                northing_m: metres(northing)?,
            })
        }
        _ => return Err(Failure::usage()),
    };
    let reading = Application::local(root)?.read_place(id, &place)?;
    screen::say(&sentences(&reading));
    json(&reading)
}

fn sentences(at: &PlaceReading) -> String {
    let mut lines = Vec::new();
    let name = (at.probe.as_ref()).map_or(String::new(), |id| format!("{}, ", id.as_str()));
    lines.push(format!(
        "{name}easting {} northing {}: study cell of {} by {} m",
        at.easting_m.get(),
        at.northing_m.get(),
        at.cell.width_m,
        at.cell.height_m
    ));
    if let (Some(depth), Some(time)) = (at.max_depth_m, at.max_depth_time_s) {
        let last = match time == at.elapsed_s {
            true => ", the last instant of the run: it may still have been rising",
            false => "",
        };
        // Three decimals would show a film as no water.
        let depth = match depth {
            0.0005.. => format!("{depth:.3}"),
            _ => format!("{depth:.1e}"),
        };
        lines.push(format!("  maximum depth  {depth} m at {time:.1} s{last}"));
    } else {
        lines.push(format!(
            "  never above the dry depth of {} m",
            at.dry_depth_m
        ));
    }
    if let Some(level) = at.max_level_m {
        let datum = match at.vertical_datum_epsg {
            Some(code) => format!("EPSG:{code}"),
            None => "vertical datum unknown".into(),
        };
        lines.push(format!("  maximum level  {level:.3} m ({datum})"));
    }
    lines.extend(at.maximum_note.map(|note| format!("  {note}")));
    lines.extend(at.thresholds.iter().map(flooded));
    if at.divided_cell {
        lines.push(
            "  Fine zones divide this cell. Its values rest on means over the cell. Its level is the \
             mean of the highest levels of its wet fine cells only. See export refined."
                .into(),
        );
    }
    if at.state != RunState::Completed {
        lines.push(format!(
            "  The run did not complete. These values stop at {:.1} s.",
            at.elapsed_s
        ));
    }
    lines.join("\n")
}

fn flooded(threshold: &PlaceThreshold) -> String {
    let depth = threshold.depth_m;
    let Some(arrival) = threshold.arrival_time_s else {
        return format!("  above {depth} m    never");
    };
    let open = match threshold.open_at_end {
        true => ", still above at the end",
        false => "",
    };
    format!(
        "  above {depth} m    first at {arrival:.1} s, for {:.1} s in all{open}",
        threshold.duration_s
    )
}

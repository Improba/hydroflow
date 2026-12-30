use std::{ffi::OsString, path::Path};

use hydroflow_app::{
    RegisteredTerrainCache,
    model::{contract::Label, study::BedDeclaration},
};
use hydroflow_geo::ign::{AreaPlan, Extent};

use crate::{FAILURE, Failure, Result, USAGE_ERROR, json};

pub fn fetch(args: &[OsString]) -> Result<u8> {
    let [cache, west, south, east, north, cell_size, options @ ..] = args else {
        return Err(Failure::usage());
    };
    let measure = |value: &OsString| {
        value
            .to_str()
            .and_then(|token| token.parse::<f64>().ok())
            .ok_or_else(Failure::usage)
    };
    let requested = Extent {
        min_easting_m: measure(west)?,
        min_northing_m: measure(south)?,
        max_easting_m: measure(east)?,
        max_northing_m: measure(north)?,
    };
    let mut allow_network = false;
    let mut bed = None;
    let mut remaining = options;
    while !remaining.is_empty() {
        remaining = match remaining {
            [flag, rest @ ..] if flag == "--allow-network" && !allow_network => {
                allow_network = true;
                rest
            }
            [flag, value, rest @ ..] if flag == "--bed-assumption" && bed.is_none() => {
                let text = value.to_str().ok_or_else(Failure::usage)?;
                bed = Some(BedDeclaration::Assumption {
                    description: Label::new(text)
                        .map_err(|error| Failure::new(USAGE_ERROR, error))?,
                });
                rest
            }
            _ => return Err(Failure::usage()),
        };
    }

    let plan = AreaPlan::registered(requested, measure(cell_size)?)
        .map_err(|error| Failure::new(FAILURE, error))?;
    let mut cache = RegisteredTerrainCache::open(Path::new(cache), allow_network)?;
    let result = plan
        .read(bed, |tile| cache.read(tile))
        .map_err(|error| Failure::new(FAILURE, error))?;
    json(&result)
}

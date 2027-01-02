//! Grid size that a browser session can hold. The application itself accepts more.

use hydroflow_app::{Error, MAX_STUDIO_CELLS};
use serde::Deserialize;

#[derive(Deserialize)]
struct Outline {
    domain: Domain,
}

#[derive(Deserialize)]
struct Domain {
    grid: Grid,
}

#[derive(Deserialize)]
struct Grid {
    columns: u32,
    rows: u32,
}

/// Refuse a large submitted study before decoding its arrays. Leave documents
/// without a readable grid to the study validation, which names the field.
pub fn check_study(body: &[u8]) -> Result<(), Error> {
    match serde_json::from_slice::<Outline>(body) {
        Ok(Outline {
            domain: Domain { grid },
        }) => check(u64::from(grid.columns) * u64::from(grid.rows)),
        Err(_) => Ok(()),
    }
}

/// Refuse to prepare or display more cells than the browser limit.
pub fn check(cells: u64) -> Result<(), Error> {
    if cells > MAX_STUDIO_CELLS {
        return Err(Error::invalid(format!(
            "Studio handles at most {MAX_STUDIO_CELLS} grid cells and this study has {cells}. \
             Use the hydroflow command line to validate, run and export it."
        )));
    }
    Ok(())
}

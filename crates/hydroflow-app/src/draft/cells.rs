//! What to say about a ground with more cells than a study takes.
use hydroflow_model::study::Grid;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::MAX_STUDIO_CELLS;

/// Cells, their size, the most cells allowed and the larger sizes that fit.
const TOO_LARGE: &str = "This ground makes {} cells of {} m and a study takes {} at most. \
    Choose a smaller area, or average the heights into larger cells. Over this area, these sizes \
    fit: {}. An average lowers dikes and fills narrow river beds.";

#[derive(Clone, Deserialize, Serialize, JsonSchema)]
pub(super) struct LargerCells {
    block_size: u32,
    cell_size_m: f64,
    cells: u64,
}

/// The smallest multiple of these cells that fits, then twice and four times that size.
/// Averaging whole blocks again drops the same partial blocks as one average of larger blocks.
pub(super) fn larger(grid: &Grid, block: u32) -> Vec<LargerCells> {
    if grid.cell_count() <= MAX_STUDIO_CELLS {
        return Vec::new();
    }
    let size = |times: u32| LargerCells {
        block_size: block.saturating_mul(times),
        cell_size_m: grid.cell_width_m.get() * f64::from(times),
        cells: u64::from(grid.columns.get() / times) * u64::from(grid.rows.get() / times),
    };
    let fits = |times: &u32| size(*times).cells <= MAX_STUDIO_CELLS;
    let sizes = (2..).find(fits).into_iter();
    let sizes = sizes.flat_map(|times| [times, 2 * times, 4 * times].map(size));
    sizes.filter(|size| size.cells > 0).collect()
}

pub(super) fn too_large(cells: u64, cell_size_m: f64, larger: &[LargerCells]) -> Option<String> {
    let sizes: Vec<_> = (larger.iter())
        .map(|size| format!("{} m", size.cell_size_m))
        .collect();
    let values = [
        cells.to_string(),
        cell_size_m.to_string(),
        MAX_STUDIO_CELLS.to_string(),
        sizes.join(", "),
    ];
    (cells > MAX_STUDIO_CELLS).then(|| {
        let fill = |text: String, value: &String| text.replacen("{}", value, 1);
        values.iter().fold(TOO_LARGE.to_owned(), fill)
    })
}

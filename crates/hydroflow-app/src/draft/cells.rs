//! Sizes of cells for a chosen ground, and what to say when it has too many.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{MAX_STUDIO_CELLS, phrases::fill};

/// Cells, their size, the most cells allowed and the sizes that fit.
pub(crate) const TOO_LARGE: &str = "This ground makes {} cells of {} m and a study takes {} at most. \
    Choose a smaller area, or average the heights into larger cells. Over this area, these sizes \
    fit: {}. An average lowers dikes and fills narrow river beds.";
/// The most cells allowed, then the cells. No average leaves a whole cell across a narrow strip.
pub(crate) const TOO_LONG: &str =
    "A study takes {} cells at most and this ground makes {}. Choose a smaller area.";

#[derive(Clone, Deserialize, Serialize, JsonSchema)]
pub(super) struct CellSize {
    block_size: u32,
    cell_size_m: f64,
    cells: u64,
}

/// The finest cells that fit over these columns and rows of the file, then twice and four times
/// that size.
pub(super) fn sizes([columns, rows]: [u32; 2], source_cell_m: f64) -> Vec<CellSize> {
    let size = |block: u32| CellSize {
        block_size: block,
        cell_size_m: source_cell_m * f64::from(block),
        cells: u64::from(columns / block) * u64::from(rows / block),
    };
    let finest = (1..).find(|block| size(*block).cells <= MAX_STUDIO_CELLS);
    let sizes = finest
        .into_iter()
        .flat_map(|block| [1, 2, 4].map(|times| size(block * times)));
    sizes.filter(|size| size.cells > 0).collect()
}

pub(super) fn too_large(cells: u64, cell_size_m: f64, fitting: &[CellSize]) -> Option<String> {
    let sizes: Vec<_> = (fitting.iter())
        .map(|size| format!("{} m", size.cell_size_m))
        .collect();
    (cells > MAX_STUDIO_CELLS).then(|| match sizes.join(", ") {
        none if none.is_empty() => fill(TOO_LONG, &[&MAX_STUDIO_CELLS, &cells]),
        sizes => fill(
            TOO_LARGE,
            &[&cells, &cell_size_m, &MAX_STUDIO_CELLS, &sizes],
        ),
    })
}

#[test]
fn a_strip_that_no_average_fits_asks_only_for_a_smaller_area() {
    let sizes = sizes([240_001, 1], 1.0);
    let asked = "A study takes 240000 cells at most and this ground makes 240001. \
        Choose a smaller area.";
    assert_eq!(too_large(240_001, 1.0, &sizes).as_deref(), Some(asked));
}

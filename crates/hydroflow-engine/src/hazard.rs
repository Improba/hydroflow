//! Per-cell maxima, arrival times and durations over the accepted states.
//! docs/contracts/hazard.md defines each quantity.
//!
//! Cells are grouped in short runs of the solver's row order. A run costs no
//! memory until one of its cells is wet.

mod block;

use crate::solver2d::Workers;
pub use block::{Block, Quantity, columns};

/// Cells in a block, except for a shorter last one.
pub const BLOCK: usize = 64;

pub struct HazardCells {
    cells: usize,
    dry_depth: f64,
    thresholds: Vec<f64>,
    blocks: Vec<Option<Block>>,
}

impl HazardCells {
    /// Start empty. The thresholds must not be below the dry depth.
    pub fn new(cells: usize, dry_depth: f64, thresholds: Vec<f64>) -> Self {
        let mut blocks = Vec::new();
        blocks.resize_with(cells.div_ceil(BLOCK), || None);
        Self {
            cells,
            dry_depth,
            thresholds,
            blocks,
        }
    }

    pub fn thresholds(&self) -> &[f64] {
        &self.thresholds
    }

    pub fn dry_depth(&self) -> f64 {
        self.dry_depth
    }

    /// Record one accepted state of finite depths and discharges.
    pub fn observe(&mut self, time: f64, state: [&[f64]; 3], workers: &Workers<'_>) {
        assert!(state.iter().all(|field| field.len() == self.cells));
        let Self {
            dry_depth,
            thresholds,
            blocks,
            ..
        } = self;
        workers.for_each_mut(blocks, |index, entry| {
            let start = index * BLOCK;
            let end = (start + BLOCK).min(state[0].len());
            let cells = state.map(|field| &field[start..end]);
            // Avoid an early exit so that the scan of dry land stays vectorized.
            let wet = cells[0]
                .iter()
                .fold(false, |wet, &h| wet | (h > *dry_depth));
            if wet || entry.as_ref().is_some_and(Block::counting) {
                entry
                    .get_or_insert_with(|| Block::new(end - start, thresholds.len()))
                    .observe(*dry_depth, thresholds, time, cells);
            }
        });
    }

    /// Whether these values can follow from a history that ends at `time` with these depths.
    pub fn agrees(&self, time: f64, depths: &[f64]) -> bool {
        depths.len() == self.cells
            && self
                .blocks
                .iter()
                .zip(depths.chunks(BLOCK))
                .all(|(block, depths)| match block {
                    Some(block) => block.agrees(self.dry_depth, &self.thresholds, time, depths),
                    None => depths.iter().all(|&h| h <= self.dry_depth),
                })
    }

    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }

    /// Blocks with a cell that was wet, with their index.
    pub fn stored(&self) -> impl Iterator<Item = (usize, &Block)> {
        self.blocks
            .iter()
            .enumerate()
            .filter_map(|(index, block)| Some((index, block.as_ref()?)))
    }

    /// Number of cells in a block.
    pub fn cells_in(&self, index: usize) -> usize {
        BLOCK.min(self.cells - index * BLOCK)
    }

    /// Put back a block read from storage, with `cells_in * columns` values.
    pub fn restore(&mut self, index: usize, values: Vec<f64>) {
        let cells = self.cells_in(index);
        assert_eq!(values.len(), cells * columns(self.thresholds.len()));
        self.blocks[index] = Some(Block::from_values(cells, values));
    }

    /// Whether a cell was above a threshold, given by index, in the last observed state.
    pub fn above_at_end(&self, cell: usize, threshold: usize) -> bool {
        (self.blocks[cell / BLOCK].as_ref())
            .is_some_and(|block| block.above_at_end(cell % BLOCK, threshold))
    }

    /// The value in a cell for a history that ends at `end`.
    pub fn value(&self, cell: usize, quantity: Quantity, end: f64) -> Option<f64> {
        self.blocks[cell / BLOCK]
            .as_ref()?
            .value(cell % BLOCK, quantity, end)
    }
}

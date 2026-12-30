use crate::{Error, Result};
use hydroflow_engine::solver2d::Workers;
use hydroflow_model::hydraulic::{Boundary, HydraulicStudy};
use serde::{Deserialize, Serialize};

const BLOCK: usize = 256;

#[derive(Clone, Copy, Default)]
struct Sum {
    total: f64,
    correction: f64,
}

impl Sum {
    fn add(&mut self, v: f64) {
        let next = self.total + v;
        self.correction += if self.total.abs() >= v.abs() {
            (self.total - next) + v
        } else {
            (v - next) + self.total
        };
        self.total = next;
    }

    fn merge(&mut self, block: Self) {
        self.add(block.total);
        self.add(block.correction);
    }

    fn value(self) -> f64 {
        self.total + self.correction
    }
}

#[derive(Clone, Copy)]
struct Block {
    total: Sum,
    affected: Sum,
    min_depth: f64,
}

impl Default for Block {
    fn default() -> Self {
        Self {
            total: Sum::default(),
            affected: Sum::default(),
            min_depth: f64::MAX,
        }
    }
}

fn zero_block(values: &[f64]) -> bool {
    values.iter().fold(0_u64, |bits, v| bits | v.to_bits()) == 0
}

impl Block {
    fn observe(
        study: &HydraulicStudy,
        start: usize,
        [bed_steps, h, qx, qy]: [&[f64]; 4],
        [max_ratio, max_froude]: [&mut [f64]; 2],
        mut previous: Option<&mut Vec<Previous>>,
    ) -> Result<Self> {
        // A whole block of positive zeros leaves both compensated sums
        // and both peak maps untouched. Check discharges too, so no
        // invalid input or signed depth is lost in the shortcut.
        if previous.is_some() && zero_block(h) && zero_block(qx) && zero_block(qy) {
            return Ok(Self {
                min_depth: 0.0,
                ..Self::default()
            });
        }
        let mut block = Self::default();
        for (offset, &depth) in h.iter().enumerate() {
            if !depth.is_finite()
                || depth < 0.0
                || !qx[offset].is_finite()
                || !qy[offset].is_finite()
            {
                let i = start + offset;
                return Err(Error::invalid(format!(
                    "invalid diagnostic state at cell {i}"
                )));
            }
            // An equal depth keeps the earlier cell, including the sign of zero.
            if depth < block.min_depth {
                block.min_depth = depth;
            }
            block.total.add(depth);
            if depth > study.dry_depth {
                let ratio = bed_steps[offset] / depth;
                let speed = (qx[offset] / depth).hypot(qy[offset] / depth);
                let wave_speed = study.gravity.sqrt() * depth.sqrt();
                let froude = speed / wave_speed;
                if !ratio.is_finite() || !froude.is_finite() {
                    let i = start + offset;
                    return Err(Error::invalid(format!(
                        "unrepresentable wet-cell diagnostic at cell {i}"
                    )));
                }
                let old = [max_ratio[offset], max_froude[offset]];
                let next = [old[0].max(ratio), old[1].max(froude)];
                if let Some(previous) = &mut previous
                    && old.map(f64::to_bits) != next.map(f64::to_bits)
                {
                    previous.push(Previous { offset, peaks: old });
                }
                max_ratio[offset] = next[0];
                max_froude[offset] = next[1];
                if ratio > 1.0 {
                    block.affected.add(depth);
                }
            }
        }
        Ok(block)
    }

    fn merge(&mut self, local: Self) {
        self.total.merge(local.total);
        self.affected.merge(local.affected);
        if local.min_depth < self.min_depth {
            self.min_depth = local.min_depth;
        }
    }
}

struct Previous {
    offset: usize,
    peaks: [f64; 2],
}

struct ScratchBlock {
    result: Result<Block>,
    previous: Vec<Previous>,
}

/// Per-integration scratch. The checkpoint contains only accepted diagnostics.
#[derive(Default)]
pub(in crate::worker) struct MapScratch {
    blocks: Vec<ScratchBlock>,
}

impl MapScratch {
    fn prepare(&mut self, cells: usize) -> &mut [ScratchBlock] {
        self.blocks
            .resize_with(cells.div_ceil(BLOCK), || ScratchBlock {
                result: Ok(Block::default()),
                previous: Vec::with_capacity(BLOCK),
            });
        &mut self.blocks
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Maps {
    pub max_bed_step_ratio: Vec<f64>,
    pub max_froude: Vec<f64>,
}

impl Maps {
    pub fn empty(cells: usize) -> Self {
        Self {
            max_bed_step_ratio: vec![0.0; cells],
            max_froude: vec![0.0; cells],
        }
    }

    pub fn covers(&self, maps: &Self) -> bool {
        let covers = |a: &[f64], b: &[f64]| {
            a.len() == b.len() && a.iter().zip(b).all(|(&x, &y)| x.is_finite() && x >= y)
        };
        covers(&self.max_bed_step_ratio, &maps.max_bed_step_ratio)
            && covers(&self.max_froude, &maps.max_froude)
    }

    pub fn observe(
        &mut self,
        study: &HydraulicStudy,
        bed_steps: &[f64],
        [h, qx, qy]: [&[f64]; 3],
        work: Option<(&Workers<'_>, &mut MapScratch)>,
    ) -> Result<State> {
        if [
            h.len(),
            qx.len(),
            qy.len(),
            self.max_bed_step_ratio.len(),
            self.max_froude.len(),
        ]
        .iter()
        .any(|&count| count != bed_steps.len())
        {
            return Err(Error::invalid("diagnostic state and grid sizes differ"));
        }
        let mut summary = Block::default();
        let block_inputs = |start, len| {
            let span = start..start + len;
            [
                &bed_steps[span.clone()],
                &h[span.clone()],
                &qx[span.clone()],
                &qy[span],
            ]
        };
        if let Some((workers, scratch)) = work
            .filter(|(workers, _)| workers.count() > 1 && h.len() >= 4 * BLOCK * workers.count())
        {
            let blocks = scratch.prepare(h.len());
            workers.for_each_chunk_mut(
                BLOCK,
                [&mut self.max_bed_step_ratio, &mut self.max_froude],
                blocks,
                |index, maps, scratch| {
                    let start = index * BLOCK;
                    scratch.previous.clear();
                    scratch.result = Block::observe(
                        study,
                        start,
                        block_inputs(start, maps[0].len()),
                        maps,
                        Some(&mut scratch.previous),
                    );
                },
            );
            for (index, block) in blocks.iter_mut().enumerate() {
                match std::mem::replace(&mut block.result, Ok(Block::default())) {
                    Ok(local) => summary.merge(local),
                    Err(error) => {
                        // Keep the map updates before the first error, as in the serial scan.
                        for (later, block) in blocks.iter().enumerate().skip(index + 1) {
                            for previous in &block.previous {
                                let i = later * BLOCK + previous.offset;
                                self.max_bed_step_ratio[i] = previous.peaks[0];
                                self.max_froude[i] = previous.peaks[1];
                            }
                        }
                        return Err(error);
                    }
                }
            }
        } else {
            for start in (0..h.len()).step_by(BLOCK) {
                let end = (start + BLOCK).min(h.len());
                let local = Block::observe(
                    study,
                    start,
                    block_inputs(start, end - start),
                    [
                        &mut self.max_bed_step_ratio[start..end],
                        &mut self.max_froude[start..end],
                    ],
                    None,
                )?;
                summary.merge(local);
            }
        }
        let total = summary.total.value();
        let volume = total * study.dx * study.dy;
        if !volume.is_finite() || (total > 0.0 && volume == 0.0) {
            return Err(Error::invalid("unrepresentable diagnostic volume"));
        }
        Ok(State {
            volume,
            min_depth: summary.min_depth,
            affected: if total > 0.0 {
                summary.affected.value() / total
            } else {
                0.0
            },
        })
    }
}

pub(super) struct State {
    pub volume: f64,
    pub min_depth: f64,
    pub affected: f64,
}

/// Face neighbours include the opposite cell and bed shift at periodic seams.
pub(super) fn bed_steps(study: &HydraulicStudy) -> Vec<f64> {
    let boundaries = study.boundaries.clone().unwrap_or_default();
    let mut steps = vec![0.0_f64; study.bed.len()];
    for i in 0..steps.len() {
        for (pos, len, stride, side) in [
            (i % study.nx, study.nx, 1, &boundaries.east),
            (i / study.nx, study.ny, study.nx, &boundaries.north),
        ] {
            let (j, shift) = if pos + 1 < len {
                (i + stride, 0.0)
            } else if let Boundary::Periodic { bed_offset_m } = side {
                (i - pos * stride, *bed_offset_m)
            } else {
                continue;
            };
            let jump = ((study.bed[j] - study.bed[i]) + shift).abs();
            steps[i] = steps[i].max(jump);
            steps[j] = steps[j].max(jump);
        }
    }
    steps
}

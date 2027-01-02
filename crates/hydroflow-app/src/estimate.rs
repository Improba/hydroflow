//! Pre-launch workload scenarios. Calibration and scope are documented in study-estimate.md.

mod refinement;

use hydroflow_model::{
    hydraulic::{Boundary, MAX_STEPS, Scheme},
    manifest::{FloatPrecision, Sha256},
    study::{BoundaryCondition, FieldDimensions, Model, Numerics, Study},
};
pub use refinement::RefinementEstimate;
use refinement::{Rates, staggered_rates};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Error, Result, omissions, phrases, resolved_study_sha256, rivers};

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Range<T> {
    pub low: T,
    pub high: T,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StudyEstimate {
    pub model: Model,
    pub resolved_study_sha256: Sha256,
    pub cells: u64,
    pub requested_threads: u32,
    pub frames: u64,
    pub chunks: u64,
    pub reference_steps: u64,
    pub steps: Range<u64>,
    pub reference_exceeds_step_budget: bool,
    pub runtime_limit_ms: Option<u32>,
    pub runtime_s: Range<f64>,
    pub peak_memory_bytes: Range<u64>,
    pub raw_field_bytes: u64,
    pub metadata_bytes: u64,
    pub output_bytes: Range<u64>,
    /// How the fine zones fit the grid and what they cost. Omitted without any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refinement: Option<RefinementEstimate>,
    pub assumptions: Vec<String>,
    /// What to tell a person, outside the document.
    #[serde(skip)]
    pub notes: Vec<String>,
}

struct Work {
    steps: Range<u64>,
    /// The same before clipping to the budget.
    needed: Range<u64>,
    reference_steps: u64,
    exceeds_budget: bool,
    /// Central steps if the fastest water stood in the smallest cells throughout, before any clipping.
    most_reference_steps: u64,
    runtime_s: Range<f64>,
    peak_memory_bytes: Range<u64>,
}

pub(crate) const UNKNOWN: &str = "Steps and time are unknown before this run: the ground starts dry \
    and its sides may bring water. The numbers given are only bounds: one step per saved state, then \
    the step limit of the solver.";

/// Steps allowed, then the fewest and the most that the run could need.
pub(crate) const TOO_MANY_STEPS: &str = "A run stops after {} steps and this one could need {} to {}. \
    It could fail before its end. Shorten its duration or choose larger cells.";

/// Say when the steps cannot be known: the initial water, which gives them, says nothing of them.
pub fn baseless_estimate(study: &Study) -> Option<&'static str> {
    let Numerics::Hydraulic { dry_depth, .. } = study.numerics else {
        return None;
    };
    let fed = study.conditions.boundaries.iter().any(|segment| {
        matches!(
            segment.condition,
            BoundaryCondition::Hydraulic {
                value: Boundary::Level { .. }
                    | Boundary::Discharge { .. }
                    | Boundary::SupercriticalInflow { .. }
                    | Boundary::RiverInflow { .. }
                    | Boundary::RiverLevel { .. }
            }
        )
    });
    let mut depths = (study.conditions.initial.iter()).flat_map(|initial| &initial.depth_m);
    (fed && depths.all(|depth| depth.get() <= dry_depth)).then_some(UNKNOWN)
}

/// Estimate the work for a complete fresh run without advancing the solver.
pub fn estimate(study: &Study) -> Result<StudyEstimate> {
    // The store validates the study before interpreting the schedule or field dimensions.
    let metadata_bytes = hydroflow_store::planned_field_metadata_bytes(study, FloatPrecision::F64)
        .map_err(|why| Error::invalid(why.to_string()))?;
    let cells = study.domain.grid.cell_count();
    let frames = 1 + u64::from(study.conditions.duration_s.get() / study.period_s());
    let divided_level = study.stores_divided_level().then_some(cells);
    let chunks = frames * (study.outputs.fields.len() as u64 + u64::from(divided_level.is_some()));
    let mut bytes_per_frame = 0;
    let mut stored_block_overhead = 0;
    let declared = (study.outputs.fields.iter()).map(|field| match field.dimensions {
        FieldDimensions::HorizontalGrid { .. } => cells,
        FieldDimensions::Scalar {} => 1,
    });
    for samples in declared.chain(divided_level) {
        let bytes = 8 * samples;
        bytes_per_frame += bytes;
        stored_block_overhead += 18 + 5 * bytes.div_ceil(16_384);
    }
    let raw_field_bytes = frames * bytes_per_frame;
    let output_bytes = Range {
        low: metadata_bytes + 20 * chunks,
        high: metadata_bytes + raw_field_bytes + frames * stored_block_overhead,
    };
    let mut assumptions = vec![
        "Fresh run to completion. The initial and final frames are included. \
         Actual costs may fall outside these scenarios.".into(),
        "Output counts Zarr field files only: exact metadata, binary64 payload before compression, \
         then minimal gzip framing or uncompressed 16 KiB blocks. Compare manifest.resources.field_bytes.".into(),
        "Runtime includes small-study launch and publication overhead. Memory models peak worker RSS. \
         Host, build, storage and output cadence affect both.".into(),
        "Calibration and formulas: docs/contracts/study-estimate.md. \
         No solver steps or hardware probes are run by estimate.".into(),
    ];
    let mut report = None;
    let mut notes = Vec::new();
    let work = match study.numerics {
        Numerics::Dummy { .. } => {
            assumptions.push(
                "Exact fixed steps. Scale D1 synthetic end-to-end throughput and RSS; \
                the second scenario adds output costs. Fixed costs use D2 small-study observations."
                    .into(),
            );
            synthetic_work(study, cells, chunks, raw_field_bytes)
        }
        Numerics::Hydraulic {
            gravity,
            cfl,
            dry_depth,
            ref scheme,
            ..
        } => {
            let speeds = || {
                format!(
                    "Use initial interior CFL speeds at half, unchanged and double magnitude, \
                clipping to output times and the {MAX_STEPS}-step solver cap. Boundary forcing, signal knots \
                and later wetting can change the step count."
                )
            };
            assumptions.push(baseless_estimate(study).map_or_else(speeds, String::from));
            let (hydraulic, fit) = study.refined_study()?;
            let rivers = rivers::notes(&hydraulic)?;
            assumptions.extend(rivers.clone());
            notes = omissions::notes(study, rivers);
            let rates = match &fit {
                Some(_) => "rates measured on divided grids, on one thread",
                None => "neighboring measured D1 thread counts for dense wet integration",
            };
            assumptions.push(format!("Use the {rates}. \
                The slower scenario adds archive work at the synthetic reference rate. Different hardware, \
                flow or a deadline can change the outcome."));
            report = fit;
            let mut max_x: f64 = 0.0;
            let mut max_y: f64 = 0.0;
            for ((&h, qx), qy) in hydraulic.h.iter().zip(&hydraulic.qx).zip(&hydraulic.qy) {
                let c = (gravity * h).sqrt();
                let u = if h > dry_depth { qx.abs() / h } else { 0.0 };
                let v = if h > dry_depth { qy.abs() / h } else { 0.0 };
                max_x = max_x.max(u + c);
                max_y = max_y.max(v + c);
            }
            let grid = &study.domain.grid;
            let (width, height) = (grid.cell_width_m.get(), grid.cell_height_m.get());
            let sum = max_x / width + max_y / height;
            let rates = match scheme {
                // The first order keeps waves within half a long cell.
                None | Some(Scheme::FirstOrder {}) => {
                    Rates::same(sum.max(2.0 * (max_x.min(max_y) / width.min(height))))
                }
                Some(Scheme::SecondOrder { .. }) => Rates::same(sum),
                Some(Scheme::Staggered {}) => staggered_rates(&hydraulic),
            };
            let computed = report.as_ref().map(|fit| fit.computed_cells);
            hydraulic_work(
                study,
                computed,
                rates,
                cfl,
                [frames, chunks],
                bytes_per_frame,
            )
        }
    };
    let refinement = match report {
        Some(fit) => Some(RefinementEstimate::new(study, fit, &work)?),
        None => None,
    };
    if work.needed.high > MAX_STEPS {
        let Range { low, high } = work.needed;
        let told = phrases::fill(TOO_MANY_STEPS, &[&MAX_STEPS, &low, &high]);
        assumptions.push(told.clone());
        notes.push(told);
    }
    if let Some(refinement) = &refinement {
        assumptions.extend(refinement.sentences(study, &work.runtime_s));
    }
    Ok(StudyEstimate {
        model: study.model,
        resolved_study_sha256: resolved_study_sha256(study)?,
        cells,
        requested_threads: study.threads(),
        frames,
        chunks,
        reference_steps: work.reference_steps,
        steps: work.steps,
        reference_exceeds_step_budget: work.exceeds_budget,
        runtime_limit_ms: study.runtime_ms(),
        runtime_s: work.runtime_s,
        peak_memory_bytes: work.peak_memory_bytes,
        raw_field_bytes,
        metadata_bytes,
        output_bytes,
        refinement,
        assumptions,
        notes,
    })
}

// A deliberately slow output scenario includes setup, callbacks and verification.
// The reference saved two full-grid frames (256 x 256 x three float64 fields).
fn archive_seconds(raw_bytes: u64) -> f64 {
    raw_bytes as f64 / (2.0 * 65_536.0 * 3.0 * 8.0) * 1.248
}

fn synthetic_work(study: &Study, cells: u64, chunks: u64, raw_bytes: u64) -> Work {
    let count = u64::from(study.step_count());
    let updates = (count * cells) as f64;
    Work {
        reference_steps: count,
        most_reference_steps: count,
        steps: Range {
            low: count,
            high: count,
        },
        needed: Range {
            low: count,
            high: count,
        },
        exceeds_budget: false,
        runtime_s: Range {
            low: 0.052 + updates / 1_779_000.0,
            high: 0.056 * (chunks as f64 / 9.0).max(1.0)
                + updates / 1_600_000.0
                + archive_seconds(raw_bytes),
        },
        peak_memory_bytes: Range {
            low: 6_300_000 + 8 * cells,
            high: 6_600_000 + 108 * cells,
        },
    }
}

// Three measured dense-grid integration samples per worker count, rounded outward.
const RATES: [(u32, f64, f64); 4] = [
    (1, 7_289_000.0, 7_433_000.0),
    (2, 14_360_000.0, 15_229_000.0),
    (8, 47_234_000.0, 52_564_000.0),
    (22, 62_428_000.0, 67_628_000.0),
];

// Second order took 3 times the first-order time on four workers in a mostly dry valley.
const SECOND_ORDER: (f64, f64) = (1.5, 3.0);
// The staggered scheme took 0.84 times the first-order time per step on one worker and 2.8 times
// on six, in a mostly dry valley.
const STAGGERED: (f64, f64) = (0.8, 3.0);
// Cell steps per second on a divided grid, on its one thread: study-estimate.md. The fast end comes
// from runs pinned to a quiet processor, 1.37 to 1.79 million. The slow end comes from runs free to
// move on the same busy machine, 1.02 to 1.45 million, because users do not pin theirs.
const DIVIDED: (f64, f64) = (1_000_000.0, 1_790_000.0);
// More memory per computed cell, least then most, from the peaks of the same runs.
const DIVIDED_BYTES: (u64, u64) = (1_400, 1_900);
// Cell steps per second with every cell enriched, on one worker. More workers gain little.
const ENRICHED_RATE: f64 = 1_200_000.0;

fn hydraulic_work(
    study: &Study,
    divided: Option<u64>,
    rates: Rates,
    cfl: f64,
    [frames, chunks]: [u64; 2],
    frame_bytes: u64,
) -> Work {
    let intervals = frames - 1;
    let unknown = baseless_estimate(study).is_some();
    let project = |rate: f64, multiplier: f64| {
        // A film of water gives a speed too, which says nothing of the steps.
        if unknown {
            return intervals;
        }
        let reference = rate / cfl * f64::from(study.period_s());
        let per_interval = (reference * multiplier).ceil().max(1.0) as u64;
        per_interval.saturating_mul(intervals)
    };
    let reference_steps = project(rates.initial, 1.0);
    let needed = Range {
        low: project(rates.least, 0.5),
        high: project(rates.most, 2.0),
    };
    let steps = Range {
        low: needed.low.min(MAX_STEPS),
        high: if unknown {
            MAX_STEPS
        } else {
            needed.high.min(MAX_STEPS)
        },
    };
    let threads = study.threads();
    let slow = RATES.iter().rev().find(|r| r.0 <= threads).unwrap().1;
    let fast = RATES.iter().find(|r| r.0 >= threads).unwrap_or(&RATES[3]).2;
    let cells = divided.unwrap_or(study.domain.grid.cell_count());
    let (slow, fast) = if divided.is_some() {
        DIVIDED
    } else {
        (slow, fast)
    };
    let scheme = match &study.numerics {
        Numerics::Hydraulic { scheme, .. } => scheme.as_ref(),
        Numerics::Dummy { .. } => None,
    };
    let enriched = scheme.is_some_and(|s| s.enrichment().is_some());
    let ((least, most), buffers) = match scheme {
        Some(Scheme::SecondOrder { .. }) => (SECOND_ORDER, (400, 400)),
        Some(Scheme::Staggered {}) if divided.is_some() => ((1.0, 1.0), DIVIDED_BYTES),
        Some(Scheme::Staggered {}) => (STAGGERED, (424, 424)),
        None | Some(Scheme::FirstOrder {}) => ((1.0, 1.0), (0, 0)),
    };
    let updates = (cells * steps.high) as f64;
    let pressure_s = if enriched {
        updates / ENRICHED_RATE
    } else {
        0.0
    };
    let runtime_s = Range {
        low: 0.058 + (cells * steps.low) as f64 * least / fast,
        high: 0.062 * (chunks as f64 / 9.0).max(1.0)
            + updates * most / slow
            + pressure_s
            + archive_seconds(frames * frame_bytes),
    };
    // Every cell ever wet, held once in memory and once more while writing.
    let hazard = study.outputs.hazard.as_ref().map_or(0, |hazard| {
        2 * (32 + 24 * hazard.depth_thresholds_m.len() as u64)
    });
    let peak_memory_bytes = Range {
        low: 6_500_000 + (32 + buffers.0) * cells,
        high: 6_600_000
            + (216 + 80 + 24 + buffers.1 + hazard + if enriched { 400 } else { 0 }) * cells
            + 3 * frame_bytes
            + 16 * steps.high,
    };
    Work {
        reference_steps: reference_steps.min(MAX_STEPS),
        exceeds_budget: reference_steps > MAX_STEPS,
        most_reference_steps: project(rates.most, 1.0),
        steps,
        needed,
        runtime_s,
        peak_memory_bytes,
    }
}

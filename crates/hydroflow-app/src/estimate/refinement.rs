//! Steps of the staggered scheme on a whole or divided grid, and the cost of fine zones.

use hydroflow_model::{
    hydraulic::{Boundary, HydraulicStudy, MAX_STEPS, parts},
    study::{RefinementReport, Study, ZoneReport},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Range, Work, estimate};
use crate::{
    Result,
    fine_cells::{flooded_at_once, short},
};

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RefinementEstimate {
    pub fit: RefinementReport,
    /// The same study without its zones.
    pub whole_grid_reference_steps: u64,
    pub whole_grid_runtime_s: Range<f64>,
    /// Cell updates over those of the same study without zones, in two scenarios at equal depths and
    /// speeds: the step of that study, and a step shorter by the ratio of cell sides. A run can fall
    /// between them, and other depths or speeds can lead outside.
    pub work_ratio: Range<f64>,
    /// Steps of an extreme scenario, when the solver stops before that many: the fastest initial water
    /// stands in the smallest cells throughout. Omitted otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps_over_budget: Option<u64>,
}

/// What the level of a zone asks for and what is computed there.
fn cells_used(zone: &ZoneReport) -> String {
    let (level, side) = (zone.level, short(zone.cell_side_m));
    if zone.finer_cells == 0 {
        return format!("Level {level} gives cells of {side} m.");
    }
    format!(
        "Level {level} asks for cells of {side} m. A finer zone or a transition divides {} of these \
         study cells further, down to {} m.",
        zone.finer_cells,
        short(zone.smallest_cell_m)
    )
}

/// Times the step shortens at most, at equal depths and speeds. Every limit of the scheme is a
/// speed over a cell side, and all cells share the smallest step.
fn shortening(study: &Study, fit: &RefinementReport) -> f64 {
    study.domain.grid.cell_width_m.get() / fit.smallest_cell_m
}

impl RefinementEstimate {
    pub(super) fn new(study: &Study, fit: RefinementReport, work: &Work) -> Result<Self> {
        let mut whole = study.clone();
        whole.domain.refinement = None;
        let whole = estimate(&whole)?;
        let cells = fit.computed_cells as f64 / fit.starting_cells as f64;
        Ok(Self {
            work_ratio: Range {
                low: cells,
                high: cells * shortening(study, &fit),
            },
            steps_over_budget: (work.most_reference_steps > MAX_STEPS)
                .then_some(work.most_reference_steps),
            whole_grid_reference_steps: whole.reference_steps,
            whole_grid_runtime_s: whole.runtime_s,
            fit,
        })
    }

    /// The same facts in words, for a run that takes `runtime_s`.
    pub(super) fn sentences(&self, study: &Study, runtime_s: &Range<f64>) -> Vec<String> {
        let fit = &self.fit;
        let mut sentences: Vec<_> = (fit.zones.iter())
            .map(|zone| {
                format!(
                    "Zone {:?}: {} m2 drawn, {} m2 refined, because each of the {} study cells that \
                     it touches is divided whole. {}",
                    zone.id.as_str(),
                    short(zone.drawn_area_m2),
                    short(zone.refined_area_m2),
                    zone.refined_cells,
                    cells_used(zone)
                )
            })
            .collect();
        sentences.push(format!(
            "Fine zones: {} study cells ({} m2) are divided further so that neighbours differ by \
             one level at most. {} cells are computed instead of {}.",
            fit.transition_cells,
            short(fit.transition_area_m2),
            fit.computed_cells,
            fit.starting_cells
        ));
        let range = |range: &Range<f64>| format!("{:.2} to {:.2} s", range.low, range.high);
        sentences.push(format!(
            "Fine zones: {low:.2} to {high:.2} times the cell updates of the study without them. These \
             are two scenarios at equal depths and speeds, not guarantees. {low:.2} keeps the time step \
             of that study. {high:.2} makes it {} times shorter, as if the fastest water stood in the \
             smallest cells throughout. Shallow or dry smallest cells can give a cost between the two. \
             Nobody knows before the run where water will go. Deeper or faster water on a finer ground, \
             or thin films, can lead outside this range.",
            short(shortening(study, fit)),
            low = self.work_ratio.low,
            high = self.work_ratio.high,
        ));
        if let Some(steps) = self.steps_over_budget {
            sentences.push(format!(
                "Fine zones: in an extreme scenario, where the fastest initial water stands in the \
                 smallest cells throughout, the run needs {steps} steps. It would then stop at \
                 {MAX_STEPS}, before its end."
            ));
        }
        sentences.push(format!(
            "Fine zones: as an indication only, {} to run against {} without them. The two times come \
             from different measurements. The first covers both scenarios above.",
            range(runtime_s),
            range(&self.whole_grid_runtime_s)
        ));
        sentences.push(format!(
            "Fine zones: {}. The initial volume of water changes by {} m3.",
            match fit.ground_sample_m {
                Some(sample) => format!(
                    "ground samples of {} m, whose mean differs from the study elevation by up to \
                     {} m in a study cell",
                    short(sample),
                    short(fit.largest_ground_gap_m)
                ),
                None => "no finer ground given, so no detail is added to it".into(),
            },
            short(fit.initial_volume_change_m3)
        ));
        sentences.extend(flooded_at_once(fit));
        sentences
    }
}

/// Inverses of the largest step that some water allows. They are equal without fine zones.
#[derive(Clone, Copy)]
pub(super) struct Rates {
    /// The water where it is.
    pub initial: f64,
    /// The same water if only cells of the starting size limited the step.
    pub least: f64,
    /// The same water if the smallest cells limited it.
    pub most: f64,
}

impl Rates {
    pub fn same(rate: f64) -> Self {
        Self {
            initial: rate,
            least: rate,
            most: rate,
        }
    }
}

/// Rates of the initial water, by the rule of the scheme. Waves run along an axis with several
/// cells, or with a level or a normal depth at one of its ends.
pub(super) fn staggered_rates(study: &HydraulicStudy) -> Rates {
    let count = [study.nx, study.ny];
    let pushed = |side: &Boundary| {
        let mut parts = side.parts().iter();
        parts.any(|part| matches!(part, Boundary::Level { .. } | Boundary::NormalDepth { .. }))
    };
    let along = (study.boundaries.as_ref()).map_or([false; 2], |b| {
        [
            pushed(&b.west) || pushed(&b.east),
            pushed(&b.south) || pushed(&b.north),
        ]
    });
    let directions = (0..2).filter(|&d| count[d] > 1 || along[d]).count();
    let fastest = 2.0 * (directions as f64 / 3.0).sqrt();
    let rate = |h: f64, qx: f64, qy: f64, [x, y]: [f64; 2]| {
        let speed = |q: f64| {
            if h > study.dry_depth {
                q.abs() / h
            } else {
                0.0
            }
        };
        let wave = fastest * (study.gravity * h).sqrt() / x.min(y);
        speed(qx) / x + speed(qy) / y + wave
    };
    let size = [study.dx, study.dy];
    let Some(fine) = &study.division else {
        let rates = (0..study.h.len()).map(|k| rate(study.h[k], study.qx[k], study.qy[k], size));
        return Rates::same(rates.fold(0.0, f64::max));
    };
    let starts = fine.starts(count);
    let side = |level: u32| {
        let parts = parts(count, level);
        [0, 1].map(|d| size[d] / parts[d] as f64)
    };
    let smallest = side(fine.levels.iter().max().map_or(0, |level| *level));
    let mut rates = Rates::same(0.0);
    for (k, &level) in fine.levels.iter().enumerate() {
        let own = side(level);
        for f in starts[k]..starts[k + 1] {
            let at = |size| rate(fine.h[f], fine.qx[f], fine.qy[f], size);
            rates.initial = rates.initial.max(at(own));
            rates.least = rates.least.max(at(size));
            rates.most = rates.most.max(at(smallest));
        }
    }
    rates
}

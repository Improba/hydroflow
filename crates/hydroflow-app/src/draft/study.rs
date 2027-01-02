//! What a draft still needs, and the study it makes.
use std::ops::Range;

use hydroflow_geo::{ImportedTerrain, ign::Extent};
use hydroflow_model::{
    contract::{Count, Finite, Positive},
    study::{Edge, Study, Terrain},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{Area, Draft, DraftAnswers, DraftTerrain, Friction, Outflow, Reach, Start};
use crate::{Application, Error, Result, validate_study};

/// Settings that no question asks, by their names in the study. Change them in the finished study.
#[derive(Serialize, JsonSchema)]
pub(super) struct TechnicalValues {
    start_time_utc: &'static str,
    gravity: f64,
    cfl: f64,
    dry_depth: f64,
    threads: u32,
    /// Seconds between two saved states, a divisor of the duration.
    every_steps: Option<u32>,
}

const MAX_SAVED_INTERVALS: u32 = 120;

/// Something to ask the person, with a text they can read.
#[derive(Serialize, JsonSchema)]
pub(super) struct Missing {
    answer: &'static str,
    message: &'static str,
    action: &'static str,
}

/// Every text shown to the person is here, in the order of the questions.
#[rustfmt::skip]
const QUESTIONS: [(&str, &str); 11] = [
    ("name", "Name this study."),
    ("terrain", "Choose the ground the water runs over."),
    ("bed", "Say whether these heights include the river bed, and how you know."),
    ("river", "No water can come in yet. Show where the river enters."),
    ("discharge_m3_s", "Enter the discharge of the river."),
    ("outlet", "No water can leave yet. Show where the water leaves."),
    ("outflow", "Enter the slope after the edge, or say that nothing holds the water back there."),
    ("start", "Say whether the ground is dry at the start, or give the level of the water already there."),
    ("friction", "Enter a roughness and where it comes from, or choose no friction."),
    ("duration_s", "Choose how long to simulate."),
    ("depth_threshold_m", "Choose the depth above which to count the time."),
];
const OFF_GROUND: &str =
    "This place is not on the edge of the ground, or is smaller than a cell. Show it again.";
const OVERLAP: &str = "The river enters where the water leaves. Show two separate places.";
const BELOW_GROUND: &str = "This water level is below all the ground. Correct it, or choose dry.";
const SLOPE_NEEDS_ROUGHNESS: &str =
    "A river given by its slope needs a roughness. Enter one, or remove the slope.";
const RIVER_SLOPE: &str = "Enter the slope of the river before the edge, if you know it.";

fn ask(answer: &'static str, message: &'static str) -> Missing {
    let action = "ask_the_person";
    Missing {
        answer,
        message,
        action,
    }
}

/// Ground of the chosen terrain, to place the river and the outlet.
#[derive(Deserialize, Serialize, JsonSchema)]
pub(super) struct Ground {
    extent: Area,
    columns: Count,
    rows: Count,
    cell_size_m: Positive,
    lowest_m: Option<Finite>,
    highest_m: Option<Finite>,
}

impl DraftTerrain {
    pub(super) fn ground(&self, app: &Application) -> Result<Ground> {
        let report = self.select(app)?.report;
        let grid = report.grid.study_grid()?;
        if grid.cell_width_m != grid.cell_height_m {
            return Err(Error::invalid("its cells must be square"));
        }
        let (easting, northing) = grid.storage_axes()?;
        Ok(Ground {
            extent: Area {
                min_easting_m: Finite::new(easting.edge(0))?,
                min_northing_m: Finite::new(northing.edge(grid.rows.get()))?,
                max_easting_m: Finite::new(easting.edge(grid.columns.get()))?,
                max_northing_m: Finite::new(northing.edge(0))?,
            },
            columns: grid.columns,
            rows: grid.rows,
            cell_size_m: grid.cell_width_m,
            lowest_m: report.quality.min_elevation_m,
            highest_m: report.quality.max_elevation_m,
        })
    }

    fn select(&self, app: &Application) -> Result<ImportedTerrain> {
        let extent = self.requested_extent.as_ref().map(|area| Extent {
            min_easting_m: area.min_easting_m.get(),
            min_northing_m: area.min_northing_m.get(),
            max_easting_m: area.max_easting_m.get(),
            max_northing_m: area.max_northing_m.get(),
        });
        let block = self.block_size.map_or(1, Count::get);
        app.select_terrain(&self.artefact_sha256, extent, block)
    }
}

impl Ground {
    fn length(&self, edge: Edge) -> u32 {
        match edge {
            Edge::North | Edge::South => self.columns.get(),
            Edge::East | Edge::West => self.rows.get(),
        }
    }

    /// Edge cells whose centre is in the reach, from the west or from the north as in a study.
    fn cells(&self, reach: &Reach) -> Option<Range<u32>> {
        let (from, to) = (reach.from_m.get(), reach.to_m.get());
        let inside = |index: &u32| {
            let along = (f64::from(*index) + 0.5) * self.cell_size_m.get();
            let centre = match reach.edge {
                Edge::North | Edge::South => self.extent.min_easting_m.get() + along,
                Edge::East | Edge::West => self.extent.max_northing_m.get() - along,
            };
            (from.min(to)..=from.max(to)).contains(&centre)
        };
        let length = self.length(reach.edge);
        let first = (0..length).find(inside)?;
        let last = (first..length).rev().find(inside)?;
        Some(first..last + 1)
    }
}

impl Draft {
    fn read(&self) -> Result<DraftAnswers> {
        Ok(serde_json::from_value(Value::Object(self.answers.clone()))?)
    }

    /// All that prevents the study, at once.
    pub(super) fn missing(&self) -> Result<Vec<Missing>> {
        let answers = self.read()?;
        let mut missing: Vec<_> = (QUESTIONS.iter())
            .filter(|(answer, _)| !self.answers.contains_key(*answer))
            .map(|&(answer, message)| ask(answer, message))
            .collect();
        if let Some(ground) = &self.ground {
            let places = [("river", &answers.river), ("outlet", &answers.outlet)];
            let [river, outlet] = places.map(|(answer, reach)| {
                let reach = reach.as_ref()?;
                let cells = ground.cells(reach);
                if cells.is_none() {
                    missing.push(ask(answer, OFF_GROUND));
                }
                Some((reach.edge, cells?))
            });
            if let (Some((entry, a)), Some((exit, b))) = (river, outlet)
                && entry == exit
                && a.start.max(b.start) < a.end.min(b.end)
            {
                missing.push(ask("outlet", OVERLAP));
            }
            if let Some(Start::Water { level_m }) = answers.start
                && ground.lowest_m.is_some_and(|lowest| level_m <= lowest)
            {
                missing.push(ask("start", BELOW_GROUND));
            }
        }
        if matches!(answers.friction, Some(Friction::NoFriction {}))
            && (answers.river_slope.is_some()
                || matches!(answers.outflow, Some(Outflow::Slope { .. })))
        {
            missing.push(ask("friction", SLOPE_NEEDS_ROUGHNESS));
        }
        Ok(missing)
    }

    pub(super) fn optional(&self) -> Vec<Missing> {
        let unknown = !self.answers.contains_key("river_slope");
        Vec::from_iter(unknown.then(|| ask("river_slope", RIVER_SLOPE)))
    }

    pub(super) fn technical_values(&self) -> TechnicalValues {
        let duration = self.answers.get("duration_s").and_then(Value::as_u64);
        // As many saved states as allowed that share the duration in whole seconds.
        let period = duration.and_then(|duration| {
            let intervals = (1..=MAX_SAVED_INTERVALS).rev();
            let even = intervals
                .map(u64::from)
                .find(|n| duration.is_multiple_of(*n));
            even.and_then(|n| u32::try_from(duration / n).ok())
        });
        TechnicalValues {
            start_time_utc: "2000-01-01T00:00:00.000Z",
            gravity: 9.81,
            cfl: 0.9,
            dry_depth: 1e-6,
            threads: 1,
            every_steps: period,
        }
    }

    /// The study, or the list of everything missing.
    pub(super) fn study(&self, app: &Application) -> Result<Study> {
        let missing = self.missing()?;
        let mut answers = self.read()?;
        let (Some(ground), Some(chosen), Some(bed), []) = (
            &self.ground,
            answers.terrain.take(),
            answers.bed.take(),
            &missing[..],
        ) else {
            let lines: String = (missing.iter())
                .map(|item| format!("\n- {}: {}", item.answer, item.message))
                .collect();
            return Err(Error::invalid(format!(
                "This draft is not ready. Ask the person, and never choose for them:{lines}"
            )));
        };
        let domain = app.study_domain(chosen.select(app)?, &chosen.artefact_sha256, bed)?;
        let Terrain::Grid { elevation_m } = &domain.terrain else {
            return Err(Error::invalid("the terrain has no elevations"));
        };
        let level = match answers.start {
            Some(Start::Water { level_m }) => level_m.get(),
            _ => f64::NEG_INFINITY,
        };
        let depths: Vec<_> = (elevation_m.iter())
            .map(|bed| (level - bed.get()).max(0.0))
            .collect();
        let still = vec![0.0; depths.len()];
        let technical = self.technical_values();
        let fields = [
            ("depth", "m"),
            ("velocity_east", "m/s"),
            ("velocity_north", "m/s"),
        ];
        let fields = fields.map(|(name, unit)| {
            json!({
                "name": name, "unit": unit,
                "dimensions": {"kind": "horizontal_grid", "vertical": {"kind": "depth_average"}},
            })
        });
        let mut study = json!({
            "schema_version": 1,
            "name": self.answers["name"],
            "model": "swe_2d",
            "domain": domain,
            "conditions": {
                "start_time_utc": technical.start_time_utc,
                "duration_s": self.answers["duration_s"],
                "boundaries": self.edges(ground, &answers),
                "initial": {"depth_m": depths, "qx_m2_s": still, "qy_m2_s": still},
            },
            "numerics": {
                "scheme": {"kind": "staggered"},
                "gravity": technical.gravity,
                "cfl": technical.cfl,
                "dry_depth": technical.dry_depth,
                "threads": technical.threads,
            },
            "outputs": {
                "every_steps": technical.every_steps,
                "fields": fields,
                "hazard": {"depth_thresholds_m": [self.answers["depth_threshold_m"]]},
            },
        });
        if let Some(Friction::Roughness { manning_n, source }) = answers.friction {
            study["numerics"]["manning"] = json!({
                "default": {"n": manning_n, "source": source}, "zones": [], "zone_ids": [],
            });
        }
        validate_study(&serde_json::to_vec(&study)?)
    }

    /// Walls everywhere except where the river enters and where water leaves.
    fn edges(&self, ground: &Ground, answers: &DraftAnswers) -> Vec<Value> {
        let mut river = json!({"discharge_m3_s": {"constant": self.answers["discharge_m3_s"]}});
        if let Some(slope) = answers.river_slope {
            river["slope"] = json!(slope);
        }
        let outflow = match &answers.outflow {
            Some(Outflow::Slope { slope }) => json!({"normal_depth": {"slope": slope}}),
            _ => json!("outflow"),
        };
        let mut openings: Vec<_> = [
            (&answers.river, json!({"river_inflow": river})),
            (&answers.outlet, outflow),
        ]
        .into_iter()
        .filter_map(|(reach, value)| {
            let reach = reach.as_ref()?;
            Some((reach.edge, ground.cells(reach)?, value))
        })
        .collect();
        openings.sort_by_key(|(_, cells, _)| cells.start);
        let mut segments = Vec::new();
        for edge in [Edge::North, Edge::East, Edge::South, Edge::West] {
            let mut push = |start: u32, end: u32, condition: Value| {
                if start < end {
                    segments.push(json!({
                        "edge": edge, "start_index": start, "end_index_exclusive": end,
                        "condition": condition,
                    }));
                }
            };
            let mut next = 0;
            for (_, cells, value) in openings.iter().filter(|opening| opening.0 == edge) {
                push(next, cells.start, json!({"kind": "wall"}));
                push(
                    cells.start,
                    cells.end,
                    json!({"kind": "hydraulic", "value": value}),
                );
                next = cells.end;
            }
            push(next, ground.length(edge), json!({"kind": "wall"}));
        }
        segments
    }
}

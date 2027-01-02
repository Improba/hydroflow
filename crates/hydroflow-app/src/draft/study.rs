//! What a draft still needs, and the study it makes.
use std::{borrow::Cow, collections::BTreeSet, ops::Range};

use hydroflow_geo::{ImportedTerrain, MAX_RASTER_CELLS, ign::Extent};
use hydroflow_model::{
    contract::{Count, Finite, Positive},
    study::{Edge, Probe, Study, StudyPoint, Terrain},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{
    Area, Draft, DraftAnswers, DraftPlace, DraftTerrain, Friction, Outflow, Reach, Start, cells,
    curve::Curve,
};
use crate::{Application, Error, Result, phrases::fill, terrain::MISSING_CELLS, validate_study};

/// Settings that no question asks, by their names in the study. Change them in a copy in Studio.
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
/// The largest allowed, 0.9, lets short waves grow in fast flow: section 6 of
/// docs/science/models/staggered.md.
const CFL: f64 = 0.8;
const DRY_DEPTH_M: f64 = 1e-6;

/// Something to ask the person, with a text they can read.
#[derive(Serialize, JsonSchema)]
pub(super) struct Missing {
    pub(super) answer: &'static str,
    pub(super) message: Cow<'static, str>,
    action: &'static str,
}

/// Every text shown to the person is here, in the order of the questions.
#[rustfmt::skip]
const QUESTIONS: [(&str, &str); 12] = [
    ("name", "Name this study."),
    ("terrain", "Choose the ground the water runs over."),
    ("bed", "Say whether these heights include the river bed, and how you know."),
    ("river", "No water can come in yet. Show where the river enters."),
    ("discharge_m3_s", "Enter the total discharge of the river, in m³/s. Not per metre of width. It can change over time."),
    ("outlet", "No water can leave yet. Show where the water leaves. Everywhere else, the edges are walls."),
    ("outflow", "Enter the slope after the edge, in m/m, or the water level at the edge, or say that nothing holds the water back there."),
    ("start", "Say whether the ground is dry at the start, or give the water level, in metres, in the height reference of the ground. Every hollow lower than this level is filled, even far from the river."),
    ("friction", "Enter a Manning roughness, in s/m^(1/3), and where it comes from, or choose no friction."),
    ("duration_s", "Choose how long to simulate, in whole seconds."),
    ("depth_threshold_m", "Choose the depth above which to count the time, in metres."),
    ("places", "Name the places where you want to know the water, with their coordinates, or say none."),
];
pub(crate) const OFF_GROUND: &str =
    "This place goes past the end of the edge, or is narrower than a cell. Show it again.";
pub(crate) const OUTSIDE: &str = "A place is outside the ground. Correct it or remove it.";
pub(crate) const SAME_NAME: &str = "two places have the same name. Give each its own";
/// Keeps the longest answers within the size of a draft.
const MAX_PLACES: usize = 30;
pub(crate) const TOO_MANY_PLACES: &str =
    "give 30 places at most. Any other can be read after the run";
pub(crate) const OVERLAP: &str =
    "The river enters where the water leaves. Show two separate places.";
pub(crate) const BELOW_GROUND: &str =
    "This water level is below all the ground. Correct it, or choose dry.";
pub(crate) const SLOPE_NEEDS_ROUGHNESS: &str =
    "A river given by its slope needs a roughness. Enter one, or remove the slope.";
pub(crate) const NO_WIDTH: &str = "from_m and to_m are equal, so nothing opens. Show both ends";
pub(crate) const SMALL_THRESHOLD: &str =
    "enter at least 0.000001 m. The ground counts as dry below this depth";
pub(crate) const WHOLE_SECONDS: &str = "enter a whole number of seconds, 1 at least";
pub(crate) const NOT_SQUARE: &str = "its cells must be square";
const RIVER_SLOPE: &str = "Enter the slope of the river before the edge, in m/m, if you know it.";

pub(super) fn ask(answer: &'static str, message: impl Into<Cow<'static, str>>) -> Missing {
    let action = "ask_the_person";
    Missing {
        answer,
        message: message.into(),
        action,
    }
}

/// Ground of the chosen terrain, to place the river and the outlet.
#[derive(Clone, Deserialize, Serialize, JsonSchema)]
pub(super) struct Ground {
    extent: Area,
    columns: Count,
    rows: Count,
    cell_size_m: Positive,
    // Added later, so optional for the types of an earlier client.
    #[schemars(skip_serializing_if = "Option::is_none")]
    cells: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    missing_cells: Option<u64>,
    lowest_m: Option<Finite>,
    highest_m: Option<Finite>,
    /// Lowest ground where the water leaves, read only for a known level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) outlet_bed_m: Option<Finite>,
    /// Some block_size that fit in a study over this area, the finest first. Any larger one fits too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    cell_sizes: Vec<cells::CellSize>,
}

/// Whole cells that open for an answer. Show their width to the person to confirm.
#[derive(Serialize, JsonSchema)]
pub(super) struct Opening {
    answer: &'static str,
    edge: Edge,
    from_m: f64,
    to_m: f64,
    width_m: f64,
}

impl Ground {
    fn new(terrain: &ImportedTerrain, cell_sizes: Vec<cells::CellSize>) -> Result<Self> {
        let report = &terrain.report;
        let grid = report.grid.study_grid()?;
        if grid.cell_width_m != grid.cell_height_m {
            return Err(Error::invalid(NOT_SQUARE));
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
            cells: grid.cell_count(),
            cell_sizes,
            missing_cells: Some(report.quality.missing_cells.get()).filter(|cells| *cells > 0),
            lowest_m: report.quality.min_elevation_m,
            highest_m: report.quality.max_elevation_m,
            outlet_bed_m: None,
        })
    }
}

impl DraftTerrain {
    /// The chosen cells, and the sizes that fit over the same part of the file.
    fn select(&self, app: &Application) -> Result<(ImportedTerrain, Vec<cells::CellSize>)> {
        let extent = self.requested_extent.as_ref().map(|area| Extent {
            min_easting_m: area.min_easting_m.get(),
            min_northing_m: area.min_northing_m.get(),
            max_easting_m: area.max_easting_m.get(),
            max_northing_m: area.max_northing_m.get(),
        });
        let block = self.block_size.map_or(1, Count::get);
        let source = app.read_terrain(&self.artefact_sha256)?;
        let within = source.cells_within(extent);
        let within = within.map_err(|why| Error::invalid(why.to_string()))?;
        let sizes = cells::sizes(within, source.report.grid.cell_width_m.get());
        // A ground too large for a study, or with holes, is shown, so that the person can keep a part.
        let terrain = source.select(extent, block, MAX_RASTER_CELLS as u64);
        let terrain = terrain.map_err(|why| Error::invalid(why.to_string()))?;
        Ok((terrain, sizes))
    }
}

impl Ground {
    pub(super) fn length(&self, edge: Edge) -> u32 {
        match edge {
            Edge::North | Edge::South => self.columns.get(),
            Edge::East | Edge::West => self.rows.get(),
        }
    }

    fn holds(&self, at: &DraftPlace) -> bool {
        let area = &self.extent;
        (area.min_easting_m..=area.max_easting_m).contains(&at.easting_m)
            && (area.min_northing_m..=area.max_northing_m).contains(&at.northing_m)
    }

    /// Edge cells whose centre is in the reach, from the west or from the north as in a study.
    /// The larger end is left out, so a reach of some whole cells opens that many wherever it starts.
    pub(super) fn cells(&self, reach: &Reach) -> Option<Range<u32>> {
        let (from, to) = (reach.from_m.get(), reach.to_m.get());
        let (low, high) = self.ends(reach.edge, &(0..self.length(reach.edge)));
        if from.min(to) < low || from.max(to) > high {
            return None;
        }
        let inside = |index: &u32| {
            let (low, high) = self.ends(reach.edge, &(*index..*index + 1));
            (from.min(to)..from.max(to)).contains(&((low + high) / 2.0))
        };
        let length = self.length(reach.edge);
        let first = (0..length).find(inside)?;
        let last = (first..length).rev().find(inside)?;
        Some(first..last + 1)
    }

    /// Map coordinates of the two ends of some edge cells, the smaller first.
    fn ends(&self, edge: Edge, cells: &Range<u32>) -> (f64, f64) {
        let size = self.cell_size_m.get();
        let (origin, step) = match edge {
            Edge::North | Edge::South => (self.extent.min_easting_m.get(), size),
            Edge::East | Edge::West => (self.extent.max_northing_m.get(), -size),
        };
        let [a, b] = [cells.start, cells.end].map(|index| origin + step * f64::from(index));
        (a.min(b), a.max(b))
    }
}

impl DraftAnswers {
    /// The chosen terrain, verified, and its ground.
    pub(super) fn select(&self, app: &Application) -> Result<Option<(ImportedTerrain, Ground)>> {
        let Some(chosen) = &self.terrain else {
            return Ok(None);
        };
        let (terrain, sizes) = chosen.select(app)?;
        let mut ground = Ground::new(&terrain, sizes)?;
        ground.outlet_bed_m = self.outlet_bed(&ground, &terrain.elevations_m);
        Ok(Some((terrain, ground)))
    }

    /// Limits that need no other answer, so that a later step never refuses an accepted one.
    pub(super) fn check(&self) -> std::result::Result<(), &'static str> {
        let mut reaches = [&self.river, &self.outlet].into_iter().flatten();
        if reaches.any(|reach| reach.from_m == reach.to_m) {
            return Err(NO_WIDTH);
        }
        self.check_curves()?;
        let places = self.places.as_deref().unwrap_or_default();
        if places.len() > MAX_PLACES {
            return Err(TOO_MANY_PLACES);
        }
        let names: BTreeSet<_> = places.iter().map(|place| &place.name).collect();
        if names.len() < places.len() {
            return Err(SAME_NAME);
        }
        match self.depth_threshold_m {
            Some(depth) if depth.get() < DRY_DEPTH_M => Err(SMALL_THRESHOLD),
            _ => Ok(()),
        }
    }

    pub(super) fn openings(&self, ground: Option<&Ground>) -> Vec<Opening> {
        let places = [("river", &self.river), ("outlet", &self.outlet)];
        let open = |(answer, reach): (_, &Option<Reach>)| {
            let (ground, reach) = (ground?, reach.as_ref()?);
            let cells = ground.cells(reach)?;
            let (from_m, to_m) = ground.ends(reach.edge, &cells);
            let width_m = f64::from(cells.end - cells.start) * ground.cell_size_m.get();
            let edge = reach.edge;
            Some(Opening {
                answer,
                edge,
                from_m,
                to_m,
                width_m,
            })
        };
        places.into_iter().filter_map(open).collect()
    }
}

impl Draft {
    pub(super) fn read(&self) -> Result<DraftAnswers> {
        Ok(serde_json::from_value(Value::Object(self.answers.clone()))?)
    }

    /// All that prevents the study, at once.
    pub(super) fn missing(&self, answers: &DraftAnswers, ground: Option<&Ground>) -> Vec<Missing> {
        let mut missing: Vec<_> = (QUESTIONS.iter())
            .filter(|(answer, _)| !self.answers.contains_key(*answer))
            .map(|&(answer, message)| ask(answer, message))
            .collect();
        if let Some(ground) = ground {
            let size = ground.cell_size_m.get();
            let too_large = cells::too_large(ground.cells, size, &ground.cell_sizes);
            // First, because the places depend on it.
            let holes = || Some(fill(MISSING_CELLS, &[&ground.missing_cells?]));
            let wrong = too_large.or_else(holes);
            missing.splice(0..0, wrong.map(|message| ask("terrain", message)));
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
            let mut places = answers.places.iter().flatten();
            if !places.all(|place| ground.holds(place)) {
                missing.push(ask("places", OUTSIDE));
            }
            if let Some(Start::Water { level_m }) = answers.start
                && ground.lowest_m.is_some_and(|lowest| level_m <= lowest)
            {
                missing.push(ask("start", BELOW_GROUND));
            }
        }
        answers.ask_curves(ground, &mut missing);
        if matches!(answers.friction, Some(Friction::NoFriction {}))
            && (answers.river_slope.is_some()
                || matches!(answers.outflow, Some(Outflow::Slope { .. })))
        {
            missing.push(ask("friction", SLOPE_NEEDS_ROUGHNESS));
        }
        missing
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
            cfl: CFL,
            dry_depth: DRY_DEPTH_M,
            threads: 1,
            every_steps: period,
        }
    }

    /// The study and what opens on its edges, or the list of everything missing.
    pub(super) fn study(&self, app: &Application) -> Result<(Study, Vec<Opening>)> {
        let mut answers = self.read()?;
        let selected = answers.select(app)?;
        let missing = self.missing(&answers, selected.as_ref().map(|(_, ground)| ground));
        let (Some((terrain, ground)), Some(chosen), Some(bed), []) = (
            selected,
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
        let mut domain = app.study_domain(terrain, &chosen.artefact_sha256, bed)?;
        let places = answers.places.take().unwrap_or_default();
        let probe = |place: DraftPlace| Probe {
            id: place.name,
            point: StudyPoint {
                easting_m: place.easting_m,
                northing_m: place.northing_m,
            },
        };
        domain.probes = places.into_iter().map(probe).collect();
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
                "boundaries": Self::edges(&ground, &answers),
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
        if let Some(Friction::Roughness { manning_n, source }) = &answers.friction {
            study["numerics"]["manning"] = json!({
                "default": {"n": manning_n, "source": source}, "zones": [], "zone_ids": [],
            });
        }
        let study = validate_study(&serde_json::to_vec(&study)?)?;
        Ok((study, answers.openings(Some(&ground))))
    }

    /// Walls everywhere except where the river enters and where water leaves.
    fn edges(ground: &Ground, answers: &DraftAnswers) -> Vec<Value> {
        let mut river =
            json!({"discharge_m3_s": answers.discharge_m3_s.as_ref().map(Curve::signal)});
        if let Some(slope) = answers.river_slope {
            river["slope"] = json!(slope);
        }
        let outflow = match &answers.outflow {
            Some(Outflow::Slope { slope }) => json!({"normal_depth": {"slope": slope}}),
            Some(Outflow::Level { level_m }) => json!({"level": {"stage_m": level_m.signal()}}),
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

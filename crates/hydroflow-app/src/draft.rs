//! A study in preparation, kept in the run root. Nothing is filled in for the person.
mod cells;
mod curve;
mod study;

use std::{fs::File, io};

use hydroflow_model::{
    contract::{Count, Finite, Label, Positive},
    manifest::{RunId, Sha256},
    study::{BedDeclaration, Edge},
};
use rustix::fs::{OFlags, RenameFlags};
use schemars::{JsonSchema, Schema};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256 as Hasher};

use crate::{
    Application, Error, LaunchPolicy, Result,
    activity::{open_regular, read_bytes},
    decode_json,
    launch::allocate_id,
    phrases::fill,
    studies::publish,
    study_notes,
};
pub(crate) use cells::{TOO_LARGE, TOO_LONG};
use curve::{Curve, CurveFacts};
pub(crate) use curve::{LATE_START, LOW_LEVEL, NEGATIVE, NOT_LATER, TOO_MANY_POINTS, TOO_SHORT};
pub(crate) use study::{
    BELOW_GROUND, NO_WIDTH, NOT_SQUARE, OFF_GROUND, OUTSIDE, OVERLAP, SAME_NAME,
    SLOPE_NEEDS_ROUGHNESS, SMALL_THRESHOLD, TOO_MANY_PLACES, WHOLE_SECONDS,
};
use study::{Ground, Missing, Opening, TechnicalValues};

const DRAFTS: &str = ".study-drafts";
/// Far above the longest answers that a draft accepts.
const MAX_DRAFT_BYTES: u64 = 192 * 1024;

pub(crate) const REFUSED: &str = "Correct {}: {}. Nothing was saved.";
pub(crate) const UNKNOWN: &str = "no draft with ID {}";
pub(crate) const CHANGED_ON_DISK: &str =
    "Draft {} was changed on disk, so its answers are not safe. Start a new one.";

/// Answers about the study. Only the person can give them. Send null to remove one.
#[derive(Default, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
#[schemars(transform = without_defaults)]
struct DraftAnswers {
    name: Option<Label>,
    terrain: Option<DraftTerrain>,
    /// Whether the heights include the river bed, in the words of the person.
    bed: Option<BedDeclaration>,
    /// Where the river comes in.
    river: Option<Reach>,
    /// Total of the river, not per metre of width. One value above zero, or the flood in time.
    discharge_m3_s: Option<Curve>,
    /// Slope of the river before the edge, in m/m. Leave out if unknown.
    river_slope: Option<Positive>,
    /// Where water leaves.
    outlet: Option<Reach>,
    outflow: Option<Outflow>,
    start: Option<Start>,
    friction: Option<Friction>,
    duration_s: Option<Count>,
    /// Count the time above this depth.
    depth_threshold_m: Option<Positive>,
    /// Places to follow, by name. An empty list means none.
    places: Option<Vec<DraftPlace>>,
}

/// A client that fills in a default of null would remove an answer.
fn without_defaults(schema: &mut Schema) {
    let fields = schema.get_mut("properties").and_then(Value::as_object_mut);
    for field in fields.into_iter().flat_map(Map::values_mut) {
        field.as_object_mut().map(|field| field.remove("default"));
    }
}

/// Imported terrain. Large files need an area, larger cells, or both: show the person ground.cell_sizes.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DraftTerrain {
    /// Given by import_terrain.
    artefact_sha256: Sha256,
    requested_extent: Option<Area>,
    /// Average this many cells along each side into one. Tell the person that an average lowers dikes
    /// and fills narrow river beds, and that cells half as large take about 8 times longer.
    block_size: Option<Count>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DraftPlace {
    name: Label,
    easting_m: Finite,
    northing_m: Finite,
}

#[derive(Clone, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Area {
    min_easting_m: Finite,
    min_northing_m: Finite,
    max_easting_m: Finite,
    max_northing_m: Finite,
}

/// Part of an edge of the ground, in map coordinates: easting on north and south, northing on east and west.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Reach {
    edge: Edge,
    from_m: Finite,
    to_m: Finite,
}

#[derive(Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Outflow {
    /// A river goes on beyond the edge with this slope, in m/m.
    Slope { slope: Positive },
    /// Nothing holds the water back beyond the edge.
    Free {},
    /// A level known there, in the height reference of the terrain. Water can come back in.
    Level { level_m: Curve },
}

#[derive(Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Start {
    Dry {},
    /// Still water up to this level, in the height reference of the terrain.
    Water {
        level_m: Finite,
    },
}

#[derive(Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Friction {
    /// Manning coefficient in s/m^(1/3), and where it comes from.
    Roughness {
        manning_n: Positive,
        source: Label,
    },
    NoFriction {},
}

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Draft {
    version: u32,
    /// Checked as [`DraftAnswers`], without nulls.
    answers: Map<String, Value>,
    /// Kept from the answer about the terrain: reading a whole tile takes up to a second.
    /// Finishing reads and verifies the terrain again.
    #[serde(skip_serializing_if = "Option::is_none")]
    ground: Option<Ground>,
}

/// A draft on disk, with the digest of its ID, version and answers.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct SavedDraft {
    sha256: Sha256,
    draft: Draft,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct CreateDraft {
    #[serde(default)]
    #[schemars(with = "DraftAnswers")]
    answers: Map<String, Value>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct AnswerDraft {
    draft_id: RunId,
    /// Version last read. The change is refused if the draft has a newer one.
    version: u32,
    /// Show the draft that these answers would give, and save nothing. A new terrain can leave earlier places
    /// outside: compare missing, and tell the person before you save.
    #[serde(default)]
    preview: bool,
    #[schemars(with = "DraftAnswers")]
    answers: Map<String, Value>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReadDraft {
    draft_id: RunId,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct FinishDraft {
    draft_id: RunId,
    /// Version last read, so that the study holds the answers reviewed.
    version: u32,
}

#[derive(Serialize, JsonSchema)]
pub(crate) struct DraftView {
    draft_id: RunId,
    version: u32,
    #[schemars(with = "Map<String, Value>")]
    answers: Map<String, Value>,
    ground: Option<Ground>,
    openings: Vec<Opening>,
    curves: Vec<CurveFacts>,
    /// Every answer to give or correct before the study can be finished.
    missing: Vec<Missing>,
    /// Answers that help but that the person may not know.
    optional: Vec<Missing>,
    technical_values: TechnicalValues,
}

#[derive(Serialize, JsonSchema)]
pub(crate) struct FinishedDraft {
    /// Send it alone as study_sha256 to estimate, plan and launch this study.
    resolved_study_sha256: Sha256,
    name: Label,
    cells: u64,
    openings: Vec<Opening>,
    technical_values: TechnicalValues,
    notes: Vec<String>,
}

pub(crate) fn create(app: &Application, input: CreateDraft, _: LaunchPolicy) -> Result<DraftView> {
    let _lock = app.lock_drafts()?;
    app.change_draft(
        allocate_id("draft")?,
        Draft::default(),
        input.answers,
        false,
    )
}

pub(crate) fn answer(app: &Application, input: AnswerDraft, _: LaunchPolicy) -> Result<DraftView> {
    let _lock = app.lock_drafts()?;
    let draft = app.read_draft(&input.draft_id, Some(input.version))?;
    app.change_draft(input.draft_id, draft, input.answers, input.preview)
}

pub(crate) fn read(app: &Application, input: ReadDraft, _: LaunchPolicy) -> Result<DraftView> {
    app.read_draft(&input.draft_id, None)?
        .view(app, input.draft_id)
}

/// The draft stays. A later change makes another study.
pub(crate) fn finish(
    app: &Application,
    input: FinishDraft,
    _: LaunchPolicy,
) -> Result<FinishedDraft> {
    let _lock = app.lock_drafts()?;
    let draft = app.read_draft(&input.draft_id, Some(input.version))?;
    let (study, openings) = draft.study(app)?;
    Ok(FinishedDraft {
        resolved_study_sha256: app.save_study(&serde_json::to_vec(&study)?)?,
        technical_values: draft.technical_values(),
        notes: study_notes(&study)?,
        cells: study.domain.grid.cell_count(),
        openings,
        name: study.name,
    })
}

impl Application {
    /// Several hosts can share a root, so the lock is a file.
    fn lock_drafts(&self) -> Result<File> {
        let access = OFlags::RDWR | OFlags::CREATE;
        let lock = open_regular(&self.folder(DRAFTS)?, "lock", access)
            .map_err(|why| Error::Conflict(format!("Cannot use the lock of the drafts: {why}")))?;
        lock.lock()?;
        Ok(lock)
    }

    fn read_draft(&self, id: &RunId, expected: Option<u32>) -> Result<Draft> {
        let id_text = id.as_str();
        let directory = self.folder(DRAFTS)?;
        let read = read_bytes(&directory, &format!("{id_text}.json"), MAX_DRAFT_BYTES);
        if matches!(&read, Err(why) if why.kind() == io::ErrorKind::NotFound) {
            return Err(Error::NotFound(fill(UNKNOWN, &[&id_text])));
        }
        let draft = (read.ok().and_then(|bytes| decode_json(&bytes).ok()))
            .filter(|saved: &SavedDraft| saved.draft.is_intact(id, &saved.sha256))
            .map(|saved| saved.draft)
            .ok_or_else(|| Error::Conflict(fill(CHANGED_ON_DISK, &[&id_text])))?;
        match expected {
            Some(read) if read != draft.version => Err(Error::Conflict(format!(
                "This draft changed since you read it: you read version {read}, it is now version \
                 {}. Nothing was saved. Read it again.",
                draft.version
            ))),
            _ => Ok(draft),
        }
    }

    /// Save all the answers under a new version, or none. A preview saves none.
    fn change_draft(
        &self,
        id: RunId,
        mut draft: Draft,
        answers: Map<String, Value>,
        preview: bool,
    ) -> Result<DraftView> {
        let refused =
            |name: &str, why: &dyn std::fmt::Display| Error::invalid(fill(REFUSED, &[&name, &why]));
        let given: Vec<_> = answers.keys().cloned().collect();
        for (name, value) in answers {
            // Read one at a time so that a refusal names the answer.
            let alone = Value::Object(Map::from_iter([(name.clone(), value.clone())]));
            // Otherwise the refusal would only name the type of the number.
            let seconds = name == "duration_s"
                && value
                    .as_f64()
                    .is_some_and(|seconds| value.is_f64() || seconds < 1.0);
            let read = DraftAnswers::deserialize(alone).map_err(|why| {
                let why: &dyn std::fmt::Display = if seconds { &WHOLE_SECONDS } else { &why };
                refused(&name, why)
            })?;
            read.check().map_err(|why| refused(&name, &why))?;
            if value.is_null() {
                draft.answers.remove(&name);
            } else {
                draft.answers.insert(name, value);
            }
        }
        draft.version += u32::from(!preview);
        if given.iter().any(|name| name == "terrain") {
            draft.ground = None;
        }
        if let Some(ground) = &mut draft.ground
            && given.iter().any(|name| name == "outlet")
        {
            ground.outlet_bed_m = None;
        }
        // The view reads the terrain, so a terrain that cannot serve is never saved.
        let view = draft.view(self, id.clone());
        let view = view.map_err(|why| match why {
            Error::Invalid(_) | Error::NotFound(_) => refused("terrain", &why),
            // The terrain chosen is not at fault.
            _ => why,
        })?;
        // Another terrain can leave an earlier place outside. That one is only asked again.
        let outside = (view.missing.iter()).find(|item| {
            [OFF_GROUND, OUTSIDE].contains(&item.message.as_ref())
                && given.iter().any(|name| name == item.answer)
        });
        if let Some(Missing {
            answer, message, ..
        }) = outside
        {
            return Err(refused(answer, &message.trim_end_matches('.')));
        }
        if preview {
            return Ok(view);
        }
        let sha256 = draft.sha256(&id)?;
        let saved = serde_json::to_vec(&SavedDraft { sha256, draft })?;
        let name = format!("{}.json", id.as_str());
        publish(&self.folder(DRAFTS)?, &name, &saved, RenameFlags::empty())?;
        Ok(view)
    }
}

impl Draft {
    fn sha256(&self, id: &RunId) -> Result<Sha256> {
        let bytes = serde_json::to_vec(&(id, self))?;
        Ok(Sha256::new(&format!("{:x}", Hasher::digest(bytes)))?)
    }

    fn is_intact(&self, id: &RunId, expected: &Sha256) -> bool {
        self.sha256(id).is_ok_and(|found| found == *expected)
            && !self.answers.values().any(Value::is_null)
            && self.read().is_ok_and(|answers| answers.check().is_ok())
    }

    fn view(&mut self, app: &Application, draft_id: RunId) -> Result<DraftView> {
        let answers = self.read()?;
        let bed = self.ground.as_ref().and_then(|ground| ground.outlet_bed_m);
        if self.ground.is_none() || (bed.is_none() && answers.needs_bed()) {
            self.ground = answers.select(app)?.map(|(_, ground)| ground);
        }
        let ground = self.ground.clone();
        Ok(DraftView {
            draft_id,
            version: self.version,
            openings: answers.openings(ground.as_ref()),
            curves: answers.curves(),
            missing: self.missing(&answers, ground.as_ref()),
            optional: self.optional(),
            technical_values: self.technical_values(),
            answers: self.answers.clone(),
            ground,
        })
    }
}

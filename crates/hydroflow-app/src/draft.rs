//! A study in preparation, kept in the run root. Nothing is filled in for the person.
mod study;

use std::fs::{self, File};

use hydroflow_model::{
    contract::{Count, Finite, Label, Positive},
    manifest::{RunId, Sha256},
    study::{BedDeclaration, Edge, Study},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{
    Application, Error, LaunchPolicy, Result, decode_json, launch::allocate_id,
    resolved_study_sha256, study_notes, write_json,
};
use study::{Ground, Missing, TechnicalValues};

const DRAFTS: &str = ".study-drafts";
/// Directory of a run root where Studio lists the saved studies, each under its digest.
pub const SAVED_STUDIES: &str = ".studio-studies";

/// Answers about the study. Only the person can give them. Send null to remove one.
#[derive(Default, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct DraftAnswers {
    name: Option<Label>,
    terrain: Option<DraftTerrain>,
    /// Whether the heights include the river bed, in the words of the person.
    bed: Option<BedDeclaration>,
    /// Where the river comes in.
    river: Option<Reach>,
    discharge_m3_s: Option<Positive>,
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
}

/// Imported terrain. Large files need an extent or blocks of cells.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DraftTerrain {
    /// Given by import_terrain.
    artefact_sha256: Sha256,
    requested_extent: Option<Area>,
    /// Average this many cells along each side into one.
    block_size: Option<Count>,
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
struct Draft {
    version: u32,
    /// Checked as [`DraftAnswers`], without nulls.
    answers: Map<String, Value>,
    ground: Option<Ground>,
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
    /// Every answer to give or correct before the study can be finished.
    missing: Vec<Missing>,
    /// Answers that help but that the person may not know.
    optional: Vec<Missing>,
    technical_values: TechnicalValues,
}

#[derive(Serialize, JsonSchema)]
pub(crate) struct FinishedDraft {
    resolved_study_sha256: Sha256,
    study: Study,
    technical_values: TechnicalValues,
    notes: Vec<String>,
}

pub(crate) fn create(app: &Application, input: CreateDraft, _: LaunchPolicy) -> Result<DraftView> {
    let _lock = app.lock_drafts()?;
    app.change_draft(allocate_id("draft")?, Draft::default(), input.answers)
}

pub(crate) fn answer(app: &Application, input: AnswerDraft, _: LaunchPolicy) -> Result<DraftView> {
    let _lock = app.lock_drafts()?;
    let draft = app.read_draft(&input.draft_id, Some(input.version))?;
    app.change_draft(input.draft_id, draft, input.answers)
}

pub(crate) fn read(app: &Application, input: ReadDraft, _: LaunchPolicy) -> Result<DraftView> {
    app.read_draft(&input.draft_id, None)?.view(input.draft_id)
}

/// The draft stays. A later change makes another study.
pub(crate) fn finish(
    app: &Application,
    input: FinishDraft,
    _: LaunchPolicy,
) -> Result<FinishedDraft> {
    let _lock = app.lock_drafts()?;
    let draft = app.read_draft(&input.draft_id, Some(input.version))?;
    let study = draft.study(app)?;
    let digest = resolved_study_sha256(&study)?;
    let directory = app.root.join(SAVED_STUDIES);
    fs::create_dir_all(&directory)?;
    write_json(&directory.join(format!("{}.json", digest.as_str())), &study)?;
    Ok(FinishedDraft {
        resolved_study_sha256: digest,
        technical_values: draft.technical_values(),
        notes: study_notes(&study)?,
        study,
    })
}

impl Application {
    /// Several hosts can share a root, so the lock is a file.
    fn lock_drafts(&self) -> Result<File> {
        let directory = self.root.join(DRAFTS);
        fs::create_dir_all(&directory)?;
        let lock = File::create(directory.join("lock"))?;
        lock.lock()?;
        Ok(lock)
    }

    fn read_draft(&self, id: &RunId, expected: Option<u32>) -> Result<Draft> {
        let path = self.root.join(DRAFTS).join(format!("{}.json", id.as_str()));
        let bytes = fs::read(path).map_err(|why| match why.kind() {
            std::io::ErrorKind::NotFound => {
                Error::NotFound(format!("no draft with ID {}", id.as_str()))
            }
            _ => why.into(),
        })?;
        let draft: Draft = decode_json(&bytes)?;
        match expected {
            Some(read) if read != draft.version => Err(Error::Conflict(format!(
                "This draft changed since you read it: you read version {read}, it is now version \
                 {}. Nothing was saved. Read it again.",
                draft.version
            ))),
            _ => Ok(draft),
        }
    }

    /// Save all the answers under a new version, or none.
    fn change_draft(
        &self,
        id: RunId,
        mut draft: Draft,
        answers: Map<String, Value>,
    ) -> Result<DraftView> {
        let refused = |name: &str, why: &dyn std::fmt::Display| {
            Error::invalid(format!("Correct {name}: {why}. Nothing was saved."))
        };
        for (name, value) in answers {
            // Read one at a time so that a refusal names the answer.
            let alone = Value::Object(Map::from_iter([(name.clone(), value.clone())]));
            let read = DraftAnswers::deserialize(alone).map_err(|why| refused(&name, &why))?;
            if name == "terrain" {
                let ground = read.terrain.map(|chosen| chosen.ground(self));
                draft.ground = ground.transpose().map_err(|why| refused(&name, &why))?;
            }
            if value.is_null() {
                draft.answers.remove(&name);
            } else {
                draft.answers.insert(name, value);
            }
        }
        draft.version += 1;
        let path = self.root.join(DRAFTS).join(format!("{}.json", id.as_str()));
        write_json(&path, &draft)?;
        draft.view(id)
    }
}

impl Draft {
    fn view(self, draft_id: RunId) -> Result<DraftView> {
        Ok(DraftView {
            draft_id,
            version: self.version,
            missing: self.missing()?,
            optional: self.optional(),
            technical_values: self.technical_values(),
            answers: self.answers,
            ground: self.ground,
        })
    }
}

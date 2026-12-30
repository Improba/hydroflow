use axum::{Json, extract::Path};
use hydroflow_app::{Error, validate_study};
use hydroflow_model::study::{Model, Study};
use serde::Serialize;
use serde_json::{Value, json};

use crate::ApiError;

#[derive(Serialize)]
struct Example {
    id: &'static str,
    name: &'static str,
    model: Model,
    description: &'static str,
    #[serde(skip)]
    source: &'static [u8],
}

const EXAMPLES: &[Example] = &[
    Example {
        id: "fictional-wave",
        name: "Fictional valley: water release",
        model: Model::Swe2d,
        description: "Follow a water release over a small synthetic valley. Offline exercise.",
        source: include_bytes!("../../examples/studio/fictional-valley.json"),
    },
    Example {
        id: "lake-at-rest",
        name: "Synthetic lake at rest",
        model: Model::Swe2d,
        description: "Inspect a stationary water surface over uneven synthetic terrain. Offline example.",
        source: include_bytes!("../../../hydroflow-model/examples/hydraulic.json"),
    },
    Example {
        id: "dummy-signal",
        name: "Synthetic software diagnostic",
        model: Model::Dummy,
        description: "Check the software execution chain with dummy fields. Offline software diagnostic.",
        source: include_bytes!("../../../hydroflow-model/examples/dummy.json"),
    },
];

pub async fn list() -> Json<Value> {
    Json(json!({ "examples": EXAMPLES }))
}

pub async fn open(Path(id): Path<String>) -> Result<Json<Study>, ApiError> {
    let example = EXAMPLES
        .iter()
        .find(|example| example.id == id)
        .ok_or_else(|| Error::NotFound("no example with this ID".into()))?;
    validate_study(example.source)
        .map(Json)
        .map_err(|_| ApiError::internal())
}

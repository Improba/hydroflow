//! Versioned, read-only discovery. Only reviewed repository documents can be requested.
use hydroflow_model::study::Model;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Application, LaunchPolicy, Result, model_label};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ModelsInput {}

#[derive(Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ModelsOutput {
    models: Vec<AvailableModel>,
}

#[derive(Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AvailableModel {
    model: Model,
    label: &'static str,
    documents: Vec<Document>,
}

#[derive(Clone, Copy, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Document {
    Sheet,
    Limits,
    Matrix,
    Report,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocumentInput {
    pub document: Document,
}

#[derive(Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocumentOutput {
    document: Document,
    source: &'static str,
    media_type: &'static str,
    content: &'static str,
}

pub fn available_models() -> ModelsOutput {
    ModelsOutput {
        models: [Model::Dummy, Model::Swe2d]
            .into_iter()
            .map(|model| AvailableModel {
                model,
                label: model_label(model),
                documents: match model {
                    Model::Dummy => Vec::new(),
                    Model::Swe2d => vec![
                        Document::Sheet,
                        Document::Limits,
                        Document::Matrix,
                        Document::Report,
                    ],
                },
            })
            .collect(),
    }
}

impl Document {
    pub fn read(self) -> DocumentOutput {
        macro_rules! embed {
            ($source:literal, $media:literal) => {
                DocumentOutput {
                    document: self,
                    source: $source,
                    media_type: $media,
                    content: include_str!(concat!("../../../", $source)),
                }
            };
        }
        match self {
            Self::Sheet => embed!("docs/science/models/shallow-water-2d.md", "text/markdown"),
            Self::Limits => embed!("docs/science/limits.md", "text/markdown"),
            Self::Matrix => embed!("docs/science/validation.md", "text/markdown"),
            // Use an immutable reviewed snapshot, never a partial local profile.
            Self::Report => embed!(
                "validation/reports/gates/d1/threads/standard.json",
                "application/json"
            ),
        }
    }
}

pub(crate) fn models(_: &Application, _: ModelsInput, _: LaunchPolicy) -> Result<ModelsOutput> {
    Ok(available_models())
}

pub(crate) fn document(
    _: &Application,
    input: DocumentInput,
    _: LaunchPolicy,
) -> Result<DocumentOutput> {
    Ok(input.document.read())
}

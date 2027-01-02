//! Versioned, read-only discovery. Only reviewed repository documents can be requested.
use hydroflow_model::study::Model;
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use crate::{Application, Error, LaunchPolicy, Result, model_label};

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
    /// Sheet of this calculation, `numerics.scheme.kind` of the study. Omit for first order.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "SheetScheme")]
    pub scheme: Option<SheetScheme>,
}

#[derive(Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SheetScheme {
    FirstOrder,
    SecondOrder,
    Staggered,
}

fn present<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Option<SheetScheme>, D::Error> {
    SheetScheme::deserialize(deserializer).map(Some)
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

impl DocumentInput {
    pub fn read(&self) -> Result<DocumentOutput> {
        let document = self.document;
        macro_rules! embed {
            ($source:literal, $media:literal) => {
                DocumentOutput {
                    document,
                    source: $source,
                    media_type: $media,
                    content: include_str!(concat!("../../../", $source)),
                }
            };
        }
        Ok(match (document, self.scheme) {
            (Document::Sheet, None | Some(SheetScheme::FirstOrder)) => {
                embed!("docs/science/models/shallow-water-2d.md", "text/markdown")
            }
            (Document::Sheet, Some(SheetScheme::SecondOrder)) => {
                embed!("docs/science/models/second-order.md", "text/markdown")
            }
            (Document::Sheet, Some(SheetScheme::Staggered)) => {
                embed!("docs/science/models/staggered.md", "text/markdown")
            }
            (_, Some(_)) => return Err(Error::invalid("scheme applies to the sheet only")),
            (Document::Limits, None) => embed!("docs/science/limits.md", "text/markdown"),
            (Document::Matrix, None) => embed!("docs/science/validation.md", "text/markdown"),
            // Use an immutable reviewed snapshot, never a partial local profile.
            (Document::Report, None) => embed!(
                "validation/reports/gates/d1/evidence/etendu.json",
                "application/json"
            ),
        })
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
    input.read()
}

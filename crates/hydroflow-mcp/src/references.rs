//! MCP projections of the shared document and variant results.
use hydroflow_app::{
    Result,
    evidence::Document,
    model::{
        contract::Label,
        manifest::Sha256,
        study::{Model, Study},
    },
    resolved_study_sha256,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256 as Hasher};

#[derive(Deserialize)]
struct EmbeddedDocument {
    document: Document,
    source: String,
    media_type: String,
    content: String,
}

#[derive(JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DocumentReference {
    document: Document,
    source: String,
    media_type: String,
    sha256: Sha256,
}

#[derive(JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct VariantReceipt {
    name: Label,
    model: Model,
    study_sha256: Sha256,
}

pub(crate) fn document(value: Value) -> Result<Value> {
    let doc: EmbeddedDocument = serde_json::from_value(value)?;
    Ok(serde_json::to_value(DocumentReference {
        document: doc.document,
        source: doc.source,
        media_type: doc.media_type,
        sha256: Sha256::new(&format!("{:x}", Hasher::digest(doc.content.as_bytes())))?,
    })?)
}

pub(crate) fn variant(value: Value) -> Result<Value> {
    let study: Study = serde_json::from_value(value)?;
    let study_sha256 = resolved_study_sha256(&study)?;
    Ok(serde_json::to_value(VariantReceipt {
        name: study.name,
        model: study.model,
        study_sha256,
    })?)
}

/// Two series of this many points fit in one reply, whatever their digits.
pub(crate) const PAGE: usize = 400;

/// Takes the first point to read away from the arguments of the shared operation.
pub(crate) fn page(bytes: &[u8]) -> Result<(Vec<u8>, usize)> {
    let mut input: Value = hydroflow_app::decode_json(bytes)?;
    let from = input
        .as_object_mut()
        .and_then(|all| all.remove("from_point"));
    let from = from.map_or(Ok(0), serde_json::from_value)?;
    Ok((serde_json::to_vec(&input)?, from))
}

/// A long series by pages from this point. Without one, the number of points and `curves` are enough to check what
/// the assistant has just sent.
pub(crate) fn draft(mut view: Value, from: Option<usize>) -> Value {
    for path in ["/answers/discharge_m3_s", "/answers/outflow/level_m"] {
        if let Some(curve) = view.pointer_mut(path)
            && let Some(points) = curve["series"].as_array()
        {
            let many = points.len();
            *curve = match from {
                None => json!({"points": many}),
                Some(0) if many <= PAGE => continue,
                Some(from) => {
                    let part: Vec<_> = points.iter().skip(from).take(PAGE).collect();
                    json!({"series": part, "from_point": from, "points": many})
                }
            };
        }
    }
    view
}

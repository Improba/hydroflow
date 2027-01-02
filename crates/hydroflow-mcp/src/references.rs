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
use serde_json::Value;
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

use hydroflow_model::{hydraulic::HydraulicStudy, manifest::RunManifest, study::Study};
use schemars::{JsonSchema, SchemaGenerator};
use std::path::{Path, PathBuf};

fn document<T: JsonSchema>(name: &str) -> (PathBuf, String) {
    let mut schema = SchemaGenerator::default().into_root_schema_for::<T>();
    schema.insert("$id".into(), format!("urn:study-contract:{name}:1").into());
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/contracts")
        .join(format!("{name}.schema.json"));
    let text = serde_json::to_string_pretty(&schema).expect("JSON Schema must be serializable");
    (path, format!("{text}\n"))
}

pub fn documents() -> [(PathBuf, String); 3] {
    [
        document::<Study>("study"),
        document::<RunManifest>("manifest"),
        document::<HydraulicStudy>("hydraulic-study"),
    ]
}

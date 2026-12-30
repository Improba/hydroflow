use super::*;
use sha2::{Digest, Sha256};

#[test]
fn estimates_copies_and_exports_a_study() {
    let workspace = Workspace::new();
    let baseline: Value = serde_json::from_str(DUMMY).unwrap();
    let estimate = output_json(&workspace.execute(&["estimate", "dummy.json"]), 0);
    assert_eq!(estimate["cells"], 12);
    assert_eq!(estimate["reference_steps"], 4);
    assert!(!workspace.0.join("run records").exists());

    let variant = output_json(
        &workspace.execute(&["variant", "dummy.json", "Alternative", "variant.json"]),
        0,
    );
    let mut expected = baseline;
    expected["name"] = json!("Alternative");
    assert_eq!(variant, expected);
    let source = workspace.0.join("dummy.json");
    assert_eq!(fs::read_to_string(&source).unwrap(), DUMMY);
    diagnostic(
        &workspace.execute(&["variant", "dummy.json", "Alternative", "dummy.json"]),
        5,
        "output already exists",
    );
    assert_eq!(fs::read_to_string(source).unwrap(), DUMMY);

    let manifest = output_json(&workspace.in_root(&["run", "variant.json"]), 0);
    let id = run_id(&manifest);
    let estimate = output_json(&workspace.execute(&["estimate", "variant.json"]), 0);
    assert_eq!(
        estimate["resolved_study_sha256"],
        manifest["resolved_study_sha256"]
    );

    let receipt = output_json(
        &workspace.in_root(&["export", "series", id, "series.csv"]),
        0,
    );
    let csv = fs::read(workspace.0.join("series.csv")).unwrap();
    assert_eq!(receipt["sha256"], format!("{:x}", Sha256::digest(csv)));
    assert_eq!(receipt["quality"], "complete");
}

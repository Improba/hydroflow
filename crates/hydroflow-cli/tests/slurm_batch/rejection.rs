use std::fs;

use serde_json::{Value, json};

use super::{CAMPAIGN, PREPARED, Workspace, assert_rejected, digest, fixture, read_json};

pub(super) fn reject_invalid_campaign(workspace: &Workspace) {
    let source = workspace.source("invalid.json");
    let destination = "rejected batch";
    let first = fixture::ENTRIES[0];
    let duplicate = fixture::campaign(&[first, (first.0, fixture::ENTRIES[1].1)]);
    let unsafe_id = fixture::campaign(&[first, ("rougher;bad", fixture::ENTRIES[1].1)]);
    let unsafe_path =
        fixture::campaign(&[first, ("rougher", "studies/rougher.json\n#SBATCH --time=1")]);
    let missing = fixture::campaign(&[first, ("rougher", "studies/missing.json")]);
    let mut zero_cap = fixture::campaign(&fixture::ENTRIES);
    zero_cap["max_parallel"] = json!(0);
    for (label, value) in [
        ("duplicate campaign entry", duplicate),
        ("unsafe entry identifier", unsafe_id),
        ("unsafe study path", unsafe_path),
        ("missing study", missing),
        ("zero array concurrency", zero_cap),
    ] {
        fixture::write_json(&source, &value);
        let output = workspace.batch(&["prepare", "source bundle/invalid.json", destination]);
        assert_rejected(&output, 3, label);
        assert!(!workspace.0.join(destination).exists(), "{label}");
    }

    let study = workspace.source(fixture::ENTRIES[1].1);
    let original = fs::read(&study).unwrap();
    let mut value = read_json(&study);
    for (key, wrong) in [("threads", 65), ("max_runtime_ms", 0)] {
        let saved = value["numerics"][key].clone();
        value["numerics"][key] = json!(wrong);
        fixture::write_json(&study, &value);
        assert_rejected(
            &workspace.batch(&["prepare", CAMPAIGN, destination]),
            3,
            key,
        );
        assert!(!workspace.0.join(destination).exists(), "{key}");
        value["numerics"][key] = saved;
    }
    fs::write(study, original).unwrap();
}

pub(super) fn reject_corrupt_batch(workspace: &Workspace) {
    let directory = workspace.0.join(PREPARED);
    let check = |label| {
        assert_rejected(&workspace.batch(&["verify", PREPARED]), 1, label);
        assert_rejected(&workspace.batch(&["task", PREPARED, "0"]), 1, label);
        assert!(
            !directory.join("runs").exists(),
            "{label} dispatched a worker"
        );
    };
    let source = directory.join("studies/rougher/source.json");
    let outside = workspace.0.join("withheld study");
    fs::rename(&source, &outside).unwrap();
    check("missing staged study");
    fs::rename(&outside, &source).unwrap();

    let script_path = directory.join("array.sh");
    let script = fs::read(&script_path).unwrap();
    let mut changed = script.clone();
    changed[2] ^= 1;
    fs::write(&script_path, changed).unwrap();
    check("changed same-size script bytes");
    fs::write(&script_path, script).unwrap();

    let runner = directory.join("bin/hydroflow-runner");
    let withheld_runner = workspace.0.join("withheld runner");
    fs::rename(&runner, &withheld_runner).unwrap();
    let mut changed = fs::read(&withheld_runner).unwrap();
    changed[0] ^= 1;
    fs::write(&runner, changed).unwrap();
    fs::set_permissions(
        &runner,
        fs::metadata(&withheld_runner).unwrap().permissions(),
    )
    .unwrap();
    check("changed same-size worker bytes");
    fs::rename(withheld_runner, runner).unwrap();

    let mapping = directory.join("tasks.json");
    let inventory = directory.join("inventory.json");
    let original_mapping = fs::read(&mapping).unwrap();
    let original_inventory = fs::read(&inventory).unwrap();
    let mut tasks = read_json(&mapping);
    // Keep both study paths inventoried. Duplicate the scheduler binding only.
    tasks["tasks"][1]["index"] = tasks["tasks"][0]["index"].clone();
    tasks["tasks"][1]["run_id"] = tasks["tasks"][0]["run_id"].clone();
    let duplicated = format!("{tasks}\n");
    fs::write(&mapping, &duplicated).unwrap();
    let mut files = read_json(&inventory);
    let mapping_record = files["files"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|entry| entry["path"] == "tasks.json")
        .unwrap();
    mapping_record["size_bytes"] = json!(duplicated.len());
    mapping_record["sha256"] = Value::String(digest(duplicated.as_bytes()));
    fixture::write_json(&inventory, &files);
    check("duplicate mapped task with updated digest");
    let wrong_map = workspace.batch(&["verify", PREPARED]);
    assert!(String::from_utf8_lossy(&wrong_map.stderr).contains("array task map differs"));
    fs::write(mapping, original_mapping).unwrap();
    fs::write(inventory, original_inventory).unwrap();
}

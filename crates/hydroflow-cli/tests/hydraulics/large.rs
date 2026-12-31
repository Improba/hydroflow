use super::*;

const SIDE: usize = 491;
const CELLS: usize = SIDE * SIDE;

/// A mostly dry bed with a pool, larger than the browser and verification limits.
fn pool() -> Value {
    let mut study: Value = serde_json::from_str(LAKE).unwrap();
    let grid = &mut study["domain"]["grid"];
    grid["columns"] = json!(SIDE);
    grid["rows"] = json!(SIDE);
    grid["cell_width_m"] = json!(10.0);
    grid["cell_height_m"] = json!(10.0);
    study["domain"]["terrain"]["elevation_m"] = json!(vec![0.0; CELLS]);
    let mut depth = vec![0.0; CELLS];
    for row in 0..20 {
        depth[row * SIDE..row * SIDE + 20].fill(0.5);
    }
    study["conditions"]["initial"] = json!({
        "depth_m": depth, "qx_m2_s": vec![0.0; CELLS], "qy_m2_s": vec![0.0; CELLS],
    });
    study["conditions"]["duration_s"] = json!(2);
    study["outputs"]["every_steps"] = json!(1);
    for segment in study["conditions"]["boundaries"].as_array_mut().unwrap() {
        segment["end_index_exclusive"] = json!(SIDE);
    }
    let numerics = &mut study["numerics"];
    numerics["manning"]["zones"] = json!([]);
    numerics["manning"]["zone_ids"] = json!([]);
    numerics["threads"] = json!(2);
    numerics["max_runtime_ms"] = json!(1);
    study
}

#[test]
fn a_grid_beyond_240000_cells_runs_resumes_and_exports() {
    let workspace = Workspace::new();
    fs::write(workspace.0.join("pool.json"), pool().to_string()).unwrap();
    let estimate = output_json(&workspace.execute(&["estimate", "pool.json"]), 0);
    assert_eq!(estimate["cells"], CELLS);

    // The deadline allows one advance, which reaches the first output second.
    let parent = output_json(&workspace.in_root(&["run", "pool.json"]), 130);
    assert_eq!(parent["diagnostics"]["step_count"], 1);
    assert_eq!(
        parent["resolved_study_sha256"],
        estimate["resolved_study_sha256"]
    );
    let resumed = output_json(&workspace.in_root(&["resume", run_id(&parent)]), 0);
    assert_eq!(resumed["resumed_from"], parent["run_id"]);
    assert_eq!(resumed["diagnostics"]["step_count"], 2);
    assert_eq!(resumed["diagnostics"]["final_volume_m3"], 20_000.0);

    let id = run_id(&resumed);
    let export = output_json(
        &workspace.in_root(&["export", "fields", id, "fields.zip"]),
        0,
    );
    assert_eq!(export["quality"], "complete");
    let size = fs::metadata(workspace.0.join("fields.zip")).unwrap().len();
    assert_eq!(export["size_bytes"], size);
}

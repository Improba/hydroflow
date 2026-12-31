use super::*;

const HYDRAULIC: &str = include_str!("../../../hydroflow-model/examples/hydraulic.json");

#[test]
fn exports_hazard_maps_into_a_new_directory() {
    let workspace = Workspace::new();
    let mut study: Value = serde_json::from_str(HYDRAULIC).unwrap();
    fs::write(workspace.0.join("plain.json"), study.to_string()).unwrap();
    study["outputs"]["hazard"] = json!({"depth_thresholds_m": [0.05, 1.0]});
    fs::write(workspace.0.join("hazard.json"), study.to_string()).unwrap();

    let plain = output_json(&workspace.in_root(&["run", "plain.json"]), 0);
    let export = |id: &str| workspace.in_root(&["export", "hazard", id, "maps"]);
    diagnostic(&export(run_id(&plain)), 5, "no outputs.hazard");
    assert!(!workspace.0.join("maps").exists());

    let run = output_json(&workspace.in_root(&["run", "hazard.json"]), 0);
    let index = output_json(&export(run_id(&run)), 0);
    let maps = workspace.0.join("maps");
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(maps.join("hazard.json")).unwrap()).unwrap(),
        index
    );
    assert_eq!(index["quality"], "complete");
    assert_eq!(index["elapsed_s"], 4.0);
    let rasters = index["rasters"].as_array().unwrap();
    let files: Vec<_> = rasters
        .iter()
        .map(|raster| raster["file"].as_str().unwrap())
        .collect();
    assert_eq!(
        files,
        [
            "max_depth.tif",
            "max_level.tif",
            "max_speed.tif",
            "max_depth_speed.tif",
            "max_depth_time.tif",
            "arrival_time_0.05m.tif",
            "duration_0.05m.tif",
            "arrival_time_1m.tif",
            "duration_1m.tif"
        ]
    );
    for raster in rasters {
        let size = fs::metadata(maps.join(raster["file"].as_str().unwrap()))
            .unwrap()
            .len();
        assert_eq!(raster["size_bytes"], size);
    }
    // The lake stays at 1 m deep at most, so nothing rises above that threshold.
    assert_eq!(rasters[6]["cells_with_value"], 6);
    assert_eq!(rasters[7]["cells_with_value"], 0);
    diagnostic(&export(run_id(&run)), 5, "already exists");
    assert_eq!(fs::read_dir(&workspace.0).unwrap().count(), 5);
}

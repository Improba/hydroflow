use super::*;

const IMPORTED: &str = "/api/v1/studio/terrain/domain";
const IGN: &str = "/api/v1/studio/terrain/ign";
const STUDIO_VALIDATE: &str = "/api/v1/studio/validate";
const STUDIO_ESTIMATE: &str = "/api/v1/studio/estimate";
const STUDIO_LAUNCH: &str = "/api/v1/studio/launch";

#[test]
fn studio_resolves_imported_domains_by_digest_and_rejects_missing_cells() {
    let root = TestRoot::new();
    let dist = build_fixture();
    let server = root.start_with(Some(&dist.0));
    let bytes = fixture_artefact().to_string();
    let digest = format!("{:x}", Sha256::digest(bytes.as_bytes()));
    let directory = root.0.join("terrain-imports");
    fs::create_dir(&directory).unwrap();
    let file = directory.join(format!("{digest}.json"));
    fs::write(&file, &bytes).unwrap();

    let mut request = json!({
        "artefact_sha256": digest,
        "bed": {"kind":"bathymetry", "source":"Surveyed fixture elevations"},
    });
    let missing = server.post(IMPORTED, &request.to_string()).json(400);
    assert!(
        missing["message"]
            .as_str()
            .unwrap()
            .contains("missing cells")
    );
    let drawn = server.post("/api/v1/studio/terrain/map", &request.to_string());
    let heights = drawn.json(200)["terrain"]["elevation_m"].to_string();
    assert!(heights.contains("null"), "{heights}");
    request["requested_extent"] = json!({
        "min_easting_m": 700000.75,
        "max_easting_m": 700003.25,
        "min_northing_m": 6599996.75,
        "max_northing_m": 6599999.25,
    });
    request["block_size"] = json!(2);
    let response = server.post(IMPORTED, &request.to_string()).json(200);
    let domain = &response["domain"];
    assert_eq!(domain["terrain"]["elevation_m"], json!([12.0]));
    assert_eq!(domain["grid"]["origin_easting_m"], 700002.0);
    assert_eq!(domain["grid"]["origin_northing_m"], 6599998.0);
    assert_eq!(domain["grid"]["cell_width_m"], 2.0);
    assert_eq!(domain["grid"]["pixel_registration"], "cell_centre");
    assert_eq!(domain["terrain_metadata"]["bed"], request["bed"]);
    assert_eq!(domain["terrain_metadata"]["artefact_sha256"], digest);
    assert_eq!(
        domain["terrain_metadata"]["provenance"][0]["transformations"],
        json!(["map_no_data_to_missing", "clip_to_extent", "block_average"])
    );
    assert_eq!(response["report"]["quality"]["missing_cells"], 0);
    assert_eq!(response["report"]["quality"]["min_elevation_m"], 12.0);
    assert_eq!(fs::read_to_string(&file).unwrap(), bytes);

    let mut invalid = request.clone();
    invalid["requested_extent"]["min_easting_m"] = json!(699999.0);
    server
        .post(IMPORTED, &invalid.to_string())
        .assert_status(400);
    invalid = request.clone();
    invalid.as_object_mut().unwrap().remove("bed");
    server
        .post(IMPORTED, &invalid.to_string())
        .assert_status(400);
    invalid = request.clone();
    invalid["path"] = json!(file);
    server
        .post(IMPORTED, &invalid.to_string())
        .assert_status(400);

    fs::write(&file, format!("{bytes}\n")).unwrap();
    server
        .post(IMPORTED, &request.to_string())
        .assert_status(409);
    fs::remove_file(&file).unwrap();
    let outside = dist.0.join("elsewhere.json");
    fs::write(&outside, bytes).unwrap();
    symlink(outside, &file).unwrap();
    server
        .post(IMPORTED, &request.to_string())
        .assert_status(409);
}

fn fixture_artefact() -> Value {
    let mut grid = serde_json::from_str::<Value>(HYDRAULIC).unwrap()["domain"]["grid"].clone();
    grid.as_object_mut().unwrap().remove("missing_data");
    grid["columns"] = json!(4);
    grid["rows"] = json!(4);
    grid["origin_easting_m"] = json!(700000.5);
    grid["origin_northing_m"] = json!(6599999.5);
    grid["cell_width_m"] = json!(1.0);
    grid["cell_height_m"] = json!(1.0);
    grid["pixel_registration"] = json!("cell_centre");
    let source_hash = "1".repeat(64);
    json!({
        "report": {
            "grid":grid,
            "horizontal_epsg": 2154,
            "vertical_epsg": 5720,
            "provenance": {
                "source": "Fixture survey",
                "licence": "Test fixture",
                "source_date": "2026-01-01",
                "input_sha256": source_hash,
                "raster_sha256": source_hash,
                "horizontal_reference": "epsg_geo_key",
                "transformations": ["map_no_data_to_missing"],
            },
            "quality": {
                "valid_cells": 15,
                "missing_cells": 1,
                "rows_with_missing_cells": 1,
                "missing_extent": {"first_column":0,"last_column":0,"first_row":0,"last_row":0},
                "no_data": {"kind":"value","value":-9999.0},
                "min_elevation_m": 1.0,
                "max_elevation_m": 24.0,
            },
        },
        "elevations_m": [null,2.0,4.0,6.0,1.0,8.0,10.0,12.0,1.0,14.0,16.0,18.0,1.0,20.0,22.0,24.0],
    })
}

#[test]
fn studio_ign_defaults_to_verified_offline_cache() {
    let root = TestRoot::new();
    let dist = build_fixture();
    let server = root.start_with(Some(&dist.0));
    let request = json!({
        "requested_extent":{
            "min_easting_m":1003999.75,"min_northing_m":6274400.25,
            "max_easting_m":1004029.75,"max_northing_m":6274430.25,
        },
        "cell_size_m":5,
        "bed":{"kind":"assumption","description":"Use IGN terrain as the assumed riverbed"},
    });
    let cache = root.0.join("terrain-cache");
    let absent = server.post(IGN, &request.to_string()).json(409);
    assert!(absent["message"].as_str().unwrap().contains("absent"));
    assert!(!cache.exists());

    let mut outside = request.clone();
    outside["requested_extent"]["max_easting_m"] = json!(1100000);
    outside["allow_network"] = json!(true);
    server.post(IGN, &outside.to_string()).assert_status(400);
    let mut oversized = request.clone();
    oversized["requested_extent"]["min_northing_m"] = json!(6273500.25);
    oversized["requested_extent"]["max_easting_m"] = json!(1004999.75);
    oversized["requested_extent"]["max_northing_m"] = json!(6275000.25);
    oversized["cell_size_m"] = json!(0.5);
    oversized["allow_network"] = json!(true);
    let limit = server.post(IGN, &oversized.to_string()).json(400);
    assert!(limit["message"].as_str().unwrap().contains("4000000"));
    let mut bathymetry = request.clone();
    bathymetry["bed"] = json!({"kind":"bathymetry","source":"User survey"});
    bathymetry["allow_network"] = json!(true);
    server.post(IGN, &bathymetry.to_string()).assert_status(400);
    assert!(!cache.exists());

    let tiles = cache.join("ign/lidar-hd-mnt");
    fs::create_dir_all(&tiles).unwrap();
    let tile =
        fs::File::create(tiles.join("LHD_FXX_1004_6275_MNT_O_0M50_LAMB93_IGN69.tif")).unwrap();
    tile.set_len(16_000_513).unwrap();
    let invalid = server.post(IGN, &request.to_string()).json(409);
    assert!(
        invalid["message"]
            .as_str()
            .unwrap()
            .contains("SHA-256 mismatch")
    );
}

#[test]
fn studio_checks_saves_and_launches_a_large_study_with_the_validated_digest() {
    let root = TestRoot::new();
    let dist = build_fixture();
    let server = root.start_with(Some(&dist.0));
    let mut study: Value = serde_json::from_str(HYDRAULIC).unwrap();
    const CELLS: usize = 240_000;
    study["domain"]["grid"]["columns"] = json!(600);
    study["domain"]["grid"]["rows"] = json!(400);
    study["domain"]["terrain"]["elevation_m"] = json!(vec![43.12345678901234; CELLS]);
    study["conditions"]["duration_s"] = json!(1);
    study["outputs"]["every_steps"] = json!(1);
    for boundary in study["conditions"]["boundaries"].as_array_mut().unwrap() {
        let across = matches!(boundary["edge"].as_str().unwrap(), "north" | "south");
        boundary["end_index_exclusive"] = if across { json!(600) } else { json!(400) };
    }
    for field in ["depth_m", "qx_m2_s", "qy_m2_s"] {
        study["conditions"]["initial"][field] = json!(vec![0.0; CELLS]);
    }
    study["numerics"]["manning"] = json!({
        "default":{"n":0.03,"source":"Uniform fixture value"},
        "zones":[],
        "zone_ids":[],
    });
    let body = study.to_string();
    const LOCAL_LIMIT: usize = 2 * 1024 * 1024;
    assert!(body.len() > LOCAL_LIMIT);
    // Send only one byte beyond the limit so the server can reject the
    // request without closing the fixture socket amid the test upload.
    let oversized_prefix = &body[..LOCAL_LIMIT + 1];
    for route in [
        VALIDATE,
        "/api/v1/studies/estimate",
        RUNS,
        "/api/v1/campaigns",
    ] {
        server.post(route, oversized_prefix).assert_status(413);
    }

    let validated = server.post(STUDIO_VALIDATE, &body).json(200);
    let digest = validated["resolved_study_sha256"].as_str().unwrap();
    let estimate = server.post(STUDIO_ESTIMATE, &body).json(200);
    assert_eq!(estimate["cells"], CELLS);
    let saved = server.post(SAVED, &body).json(200);
    assert_eq!(saved["id"], digest);
    let reopened = server.get(&format!("{SAVED}/{digest}")).json(200);
    assert_eq!(reopened, saved);
    assert_eq!(reopened["study"], study);

    server.post(STUDIO_LAUNCH, &body).assert_status(400);
    let launch = |expected: &str| {
        server.request(
            "POST",
            STUDIO_LAUNCH,
            &[
                ("Content-Type", "application/json"),
                ("X-HydroFlow-Study-SHA256", expected),
            ],
            &body,
        )
    };
    launch(&"0".repeat(64)).assert_status(409);
    assert_eq!(server.post(LIST, "{}").json(200)["runs"], json!([]));
    let launched = launch(digest).json(202);
    assert_eq!(launched["resolved_study_sha256"], digest);
    let id = launched["run_id"].as_str().unwrap();
    server
        .get(&format!("{RUNS}/{id}/events"))
        .assert_status(200);
    let manifest = server.get(&format!("{RUNS}/{id}")).json(200);
    assert_eq!(manifest["manifest"]["state"], "completed");
    assert_eq!(manifest["manifest"]["resolved_study_sha256"], digest);
}

/// More cells than Studio and the drafts once took: the engine now sets the only limit.
#[test]
fn studio_takes_any_grid_that_the_engine_takes() {
    let root = TestRoot::new();
    let dist = build_fixture();
    let server = root.start_with(Some(&dist.0));
    const SIDE: usize = 490;
    const CELLS: usize = SIDE * SIDE;
    let mut study: Value = serde_json::from_str(HYDRAULIC).unwrap();
    study["domain"]["grid"]["columns"] = json!(SIDE);
    study["domain"]["grid"]["rows"] = json!(SIDE);
    study["domain"]["terrain"]["elevation_m"] = json!(vec![0; CELLS]);
    study["conditions"]["duration_s"] = json!(1);
    study["outputs"]["every_steps"] = json!(1);
    for boundary in study["conditions"]["boundaries"].as_array_mut().unwrap() {
        boundary["end_index_exclusive"] = json!(SIDE);
    }
    for field in ["depth_m", "qx_m2_s", "qy_m2_s"] {
        study["conditions"]["initial"][field] = json!(vec![0; CELLS]);
    }
    study["numerics"]["manning"]["zones"] = json!([]);
    study["numerics"]["manning"]["zone_ids"] = json!([]);

    let id = server.post(SAVED, &study.to_string()).json(200)["id"].clone();
    for _ in 0..2 {
        assert_eq!(server.get(SAVED).json(200)["studies"][0]["id"], id);
    }
    let digest = json!({"study_sha256": id}).to_string();
    let launched = server.post(RUNS, &digest).json(202);
    let run = launched["run_id"].as_str().unwrap();
    server
        .get(&format!("{RUNS}/{run}/events"))
        .assert_status(200);
    let path = format!("{STUDIO}/runs/{run}");
    assert_eq!(server.get(&path).json(200)["frame_count"], 2);
    let frame = server.get(&format!("{path}/frames/1/depth"));
    assert_eq!(frame.body.len(), 8 * CELLS);
    for _ in 0..2 {
        assert_eq!(server.post(LIST, "{}").json(200)["runs"][0]["run_id"], run);
    }
    // A run kept open is not served once its folder has gone.
    fs::remove_dir_all(root.0.join(run)).unwrap();
    server
        .get(&format!("{path}/frames/1/depth"))
        .assert_status(404);

    study["domain"]["grid"]["rows"] = json!(8_200);
    for route in [STUDIO_VALIDATE, STUDIO_ESTIMATE, SAVED] {
        let error = server.post(route, &study.to_string()).json(400);
        let message = error["message"].as_str().unwrap();
        assert!(message.contains("at most 4000000 grid cells"), "{message}");
    }
}

/// Studio recognises an unknown duration by its code, whichever route it asks.
#[test]
fn an_unknown_duration_has_a_code_on_both_estimate_routes() {
    let mut study: Value = serde_json::from_str(HYDRAULIC).unwrap();
    study["conditions"]["initial"]["depth_m"] = json!([0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    study["conditions"]["boundaries"][3]["condition"] = json!({"kind": "hydraulic", "value":
        {"discharge": {"inflow_m2_s": {"constant": 0.3}}}});
    study["numerics"]["scheme"] = json!({"kind": "staggered"});
    study["domain"]["grid"]["cell_height_m"] = json!(5.0);
    let root = TestRoot::new();
    let dist = build_fixture();
    let server = root.start_with(Some(&dist.0));
    for route in ["/api/v1/studies/estimate", STUDIO_ESTIMATE] {
        let estimate = server.post(route, &study.to_string()).json(200);
        let codes = estimate["codes"].as_object().unwrap();
        assert!(
            codes
                .values()
                .any(|phrase| phrase["code"] == "estimate_unknown")
        );
    }
}

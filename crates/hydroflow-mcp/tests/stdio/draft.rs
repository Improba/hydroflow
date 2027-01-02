//! From imported terrain to a valid study, as an assistant who asks the person.
use super::*;
use hydroflow_app::operations::Operation;
use sha2::{Digest, Sha256};

/// Ground of 80 by 50 cells of 5 m that falls to the east, as the import stores it.
fn terrain(root: &Path) -> String {
    let digest = "1".repeat(64);
    let heights: Vec<_> = (0..4000).map(|k| 10.0 - 0.05 * f64::from(k % 80)).collect();
    let artefact = json!({
        "report": {
            "grid": {
                "columns": 80, "rows": 50, "origin_easting_m": 700000, "origin_northing_m": 6600250,
                "origin_corner": "north_west", "pixel_registration": "cell_corner",
                "axis_order": "easting_northing", "row_order": "north_to_south",
                "cell_width_m": 5, "cell_height_m": 5
            },
            "horizontal_epsg": 2154, "vertical_epsg": 5720,
            "provenance": {
                "source": "Fixture", "licence": "Test fixture", "source_date": "2026-01-01",
                "input_sha256": digest, "raster_sha256": digest,
                "horizontal_reference": "epsg_geo_key", "transformations": []
            },
            "quality": {
                "valid_cells": 4000, "missing_cells": 0, "rows_with_missing_cells": 0,
                "no_data": {"kind": "value", "value": -9999.0},
                "min_elevation_m": 6.05, "max_elevation_m": 10.0
            }
        },
        "elevations_m": heights,
    })
    .to_string();
    let digest = format!("{:x}", Sha256::digest(&artefact));
    fs::create_dir_all(root.join("terrain-imports")).unwrap();
    fs::write(
        root.join(format!("terrain-imports/{digest}.json")),
        artefact,
    )
    .unwrap();
    digest
}

fn asked(view: &Value) -> Vec<&str> {
    let missing = view["missing"].as_array().unwrap();
    assert!(
        missing
            .iter()
            .all(|item| item["action"] == "ask_the_person")
    );
    (missing.iter().map(|item| item["answer"].as_str().unwrap())).collect()
}

#[test]
fn a_draft_asks_for_the_roughness_then_runs_by_its_digest() {
    let mut client = Session::start("draft");
    let artefact = terrain(&client.root);
    let empty = plans::structured(client.call("draft_create", "{}"));
    assert_eq!(asked(&empty).len(), 12);
    assert_eq!(empty["answers"], json!({}));

    let id = &empty["draft_id"];
    let send = |version: u32, answers: Value| {
        json!({"draft_id": id, "version": version, "answers": answers}).to_string()
    };
    let answers = json!({
        "name": "Village", "terrain": {"artefact_sha256": artefact},
        "bed": {"kind": "assumption", "description": "Heights without the river bed"},
        "river": {"edge": "west", "from_m": 6600005, "to_m": 6600015},
        "discharge_m3_s": 2, "outlet": {"edge": "east", "from_m": 6600000, "to_m": 6600025},
        "outflow": {"kind": "slope", "slope": 0.01}, "start": {"kind": "dry"},
        "duration_s": 600, "depth_threshold_m": 0.5,
    });
    let view = plans::structured(client.call("draft_answer", &send(1, answers)));
    assert_eq!(asked(&view), ["friction", "places"]);
    assert!(view["answers"].get("friction").is_none());
    let finish = |version| json!({"draft_id": id, "version": version}).to_string();
    let refused = plans::assert_tool_error(client.call("draft_finish", &finish(2)));
    assert!(
        refused.contains("Ask the person")
            && refused.contains("- friction: Enter a Manning roughness")
    );

    // A change based on an older reading, here by the person, never erases the newer one.
    let stale = plans::assert_tool_error(
        client.call("draft_answer", &send(1, json!({"discharge_m3_s": 30}))),
    );
    assert!(
        stale.contains("you read version 1, it is now version 2"),
        "{stale}"
    );
    let bad = json!({"duration_s": 900, "discharge_m3_s": -1});
    let bad = plans::assert_tool_error(client.call("draft_answer", &send(2, bad)));
    assert!(bad.contains("Correct discharge_m3_s"), "{bad}");
    let wrong = json!({"friction": {"kind": "no_friction"},
        "outlet": {"edge": "west", "from_m": 6600010, "to_m": 6600025}, "places": []});
    let view = plans::structured(client.call("draft_answer", &send(2, wrong)));
    assert_eq!(asked(&view), ["outlet", "friction"]);
    assert_eq!(view["answers"]["discharge_m3_s"], 2);
    assert_eq!(view["answers"]["duration_s"], 600);

    let point = json!({"easting_m": 700002.5, "northing_m": 6600012.5});
    let mut mill = point.clone();
    mill["name"] = json!("Mill");
    let twice = json!({"places": [mill, mill]});
    let twice = plans::assert_tool_error(client.call("draft_answer", &send(3, twice)));
    assert!(twice.contains("same name"), "{twice}");
    let right = json!({
        "friction": {"kind": "roughness", "manning_n": 0.035, "source": "Given by the person"},
        "outlet": {"edge": "east", "from_m": 6600025, "to_m": 6600000},
        "places": [mill],
    });
    let view = plans::structured(client.call("draft_answer", &send(3, right)));
    assert_eq!(asked(&view), [""; 0]);
    let read = plans::structured(client.call("draft_read", &json!({"draft_id": id}).to_string()));
    assert_eq!(read, view);
    let done = plans::structured(client.call("draft_finish", &finish(4)));
    let digest = done["resolved_study_sha256"].as_str().unwrap();
    let saved = (client.root).join(format!(".studio-studies/{digest}.json"));
    let study: Value = serde_json::from_slice(&fs::read(&saved).unwrap()).unwrap();
    assert_eq!(study["numerics"]["scheme"]["kind"], "staggered");
    assert_eq!(study["numerics"]["cfl"], 0.8);
    assert_eq!(done["technical_values"]["cfl"], 0.8);
    assert_eq!(
        study["domain"]["probes"],
        json!([{"id": "Mill", "point": point}])
    );
    let note = "No river slope given, west side, 10 m wide: its level may be too low.";
    assert!(done["notes"][0].as_str().unwrap().starts_with(note));
    assert_eq!(done["openings"], view["openings"]);
    assert_eq!(study["numerics"]["manning"]["default"]["n"], 0.035);
    assert_eq!(
        study["outputs"]["every_steps"],
        done["technical_values"]["every_steps"]
    );
    let river = json!({"edge": "west", "start_index": 47, "end_index_exclusive": 49, "condition":
        {"kind": "hydraulic", "value": {"river_inflow": {"discharge_m3_s": {"constant": 2.0}}}}});
    assert!(
        study["conditions"]["boundaries"]
            .as_array()
            .unwrap()
            .contains(&river),
        "{study}"
    );

    // From here the assistant holds only the digest: the study is too large for a reply.
    assert!(done.get("study").is_none());
    assert_eq!(done["cells"], 4000);
    let reference = json!({"study_sha256": digest});
    for tool in ["validate", "estimate"] {
        let reply = plans::structured(client.call(tool, &reference.to_string()));
        assert_eq!(reply["resolved_study_sha256"], digest);
    }
    let started = plans::structured(client.planned("launch", &reference));
    assert_eq!(started["resolved_study_sha256"], digest);
    let run = json!({"run_id": started["run_id"]}).to_string();
    assert!((0..800).any(|_| {
        thread::sleep(Duration::from_millis(10));
        plans::structured(client.call("monitor", &run))["state"] == "completed"
    }));

    // The same answer as the command, at a named place and anywhere else.
    let id = started["run_id"].as_str().unwrap();
    for (place, words) in [
        (json!({"probe": "Mill"}), &["Mill"][..]),
        (
            json!({"position": {"easting_m": 700200, "northing_m": 6600010}}),
            &["700200", "6600010"],
        ),
    ] {
        let input = json!({"run_id": id, "place": place}).to_string();
        let read = plans::structured(client.call("read_place", &input));
        assert!(read["max_depth_m"].as_f64().unwrap() > 0.0, "{read}");
        assert!(read["maximum_note"].as_str().unwrap().contains("too high"));
        assert_eq!(read["thresholds"][0]["depth_m"], 0.5);
        // Built beside this host for its own tests.
        let cli = Path::new(env!("CARGO_BIN_EXE_hydroflow-mcp")).with_file_name("hydroflow");
        let root = client.root.to_str().unwrap();
        let said = Command::new(cli)
            .args(["--root", root, "at", id])
            .args(words)
            .output()
            .unwrap();
        assert_eq!(read, serde_json::from_slice::<Value>(&said.stdout).unwrap());
    }

    let mut refused = |tool: &str, arguments: Value| {
        plans::assert_tool_error(client.call(tool, &arguments.to_string()))
    };
    let far = json!({"position": {"easting_m": 0, "northing_m": 0}});
    let far = refused("read_place", json!({"run_id": id, "place": far}));
    assert!(far.contains("outside the grid"), "{far}");
    let both = json!({"study_sha256": digest, "name": "Village"});
    assert!(refused("estimate", both).contains("not both"));
    let unknown = plans::plan_args("launch", &json!({"study_sha256": "0".repeat(64)}));
    assert!(refused("plan", unknown).contains("No saved study 000"));
    fs::write(&saved, study.to_string().replace("Village", "Town")).unwrap();
    let altered = refused("plan", plans::plan_args("launch", &reference));
    assert!(altered.contains("was changed on disk"), "{altered}");
}

#[test]
fn a_draft_shows_the_width_that_opens_and_refuses_what_cannot_serve() {
    let mut client = Session::start("draft-width");
    let artefact = terrain(&client.root);
    let river = |from: f64, to: f64| json!({"edge": "west", "from_m": from, "to_m": to});
    // 15 m from one cell centre to another open 15 m, not the four cells they touch.
    let answers = json!({"terrain": {"artefact_sha256": artefact},
        "river": river(6600002.5, 6600017.5)});
    let created = client.call("draft_create", &json!({"answers": answers}).to_string());
    let view = plans::structured(created);
    let opening = json!({"answer": "river", "edge": "west", "from_m": 6600000.0,
        "to_m": 6600015.0, "width_m": 15.0});
    assert_eq!(view["openings"], json!([opening]));
    let mut send = |version: u32, answers: Value| {
        let change = json!({"draft_id": view["draft_id"], "version": version, "answers": answers});
        client.call("draft_answer", &change.to_string())
    };
    for (answers, why) in [
        (
            json!({"river": river(6600002.5, 6600002.5)}),
            "Correct river: from_m and to_m are equal",
        ),
        (
            json!({"depth_threshold_m": 1e-7}),
            "Correct depth_threshold_m: enter at least 0.000001 m",
        ),
        (
            json!({"river": river(6600000.0, 6600250.000001)}),
            "Correct river: This place goes past the end of the edge",
        ),
        (
            json!({"places": [{"name": "Far", "easting_m": 1, "northing_m": 1}]}),
            "Correct places: A place is outside the ground",
        ),
    ] {
        let refused = plans::assert_tool_error(send(1, answers));
        assert!(refused.contains(why), "{refused}");
    }
    let smaller = json!({"artefact_sha256": artefact, "requested_extent": {
        "min_easting_m": 700000, "min_northing_m": 6600100,
        "max_easting_m": 700400, "max_northing_m": 6600250}});
    let outside = plans::structured(send(1, json!({"terrain": smaller})));
    assert_eq!(outside["openings"], json!([]));
    let missing = outside["missing"].to_string();
    assert!(
        missing.contains("goes past the end of the edge"),
        "{missing}"
    );
}

#[test]
fn drafts_refuse_links_and_answers_changed_on_disk() {
    let mut client = Session::start("draft-disk");
    let answers = json!({"answers": {"start": {"kind": "dry"}}}).to_string();
    let draft = plans::structured(client.call("draft_create", &answers));
    let id = draft["draft_id"].as_str().unwrap();
    let folder = client.root.join(".study-drafts");
    let (file, lock) = (folder.join(format!("{id}.json")), folder.join("lock"));
    let outside = client.root.join("outside.json");
    let original = fs::read_to_string(&file).unwrap();
    let read = json!({"draft_id": id}).to_string();

    let altered = original.replace(r#"{"kind":"dry"}"#, "null");
    assert_ne!(altered, original);
    fs::write(&file, altered).unwrap();
    let refused = plans::assert_tool_error(client.call("draft_read", &read));
    assert!(refused.contains("was changed on disk"), "{refused}");

    fs::write(&outside, &original).unwrap();
    for linked in [&file, &lock] {
        fs::remove_file(linked).unwrap();
        std::os::unix::fs::symlink(&outside, linked).unwrap();
    }
    plans::assert_tool_error(client.call("draft_read", &read));
    let change = json!({"draft_id": id, "version": 1, "answers": {"name": "Village"}}).to_string();
    plans::assert_tool_error(client.call("draft_answer", &change));
    plans::assert_tool_error(client.call("draft_create", &answers));
    assert_eq!(fs::read_to_string(&outside).unwrap(), original);
}

#[test]
fn two_readers_share_one_terrain() {
    let mut client = Session::start("draft-readers");
    let answers = json!({"answers": {"terrain": {"artefact_sha256": terrain(&client.root)}}});
    let draft = plans::structured(client.call("draft_create", &answers.to_string()));
    let app = hydroflow_app::Application::local(&client.root).unwrap();
    let input = json!({"draft_id": draft["draft_id"]}).to_string();
    let read = || {
        for _ in 0..20 {
            let policy = hydroflow_app::LaunchPolicy::Fresh;
            let view = Operation::DraftRead.invoke(&app, input.as_bytes(), policy);
            assert_eq!(view.unwrap(), draft);
        }
    };
    thread::scope(|scope| {
        scope.spawn(read);
        scope.spawn(read);
    });
}

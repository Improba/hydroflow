//! From imported terrain to a valid study, as an assistant who asks the person.
use super::*;
use sha2::{Digest, Sha256};

/// Ground of 8 by 5 cells of 5 m that falls to the east, as the import stores it.
fn terrain(root: &Path) -> String {
    let digest = "1".repeat(64);
    let heights: Vec<_> = (0..40).map(|k| 10.0 - 0.05 * f64::from(k % 8)).collect();
    let artefact = json!({
        "report": {
            "grid": {
                "columns": 8, "rows": 5, "origin_easting_m": 700000, "origin_northing_m": 6600025,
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
                "valid_cells": 40, "missing_cells": 0, "rows_with_missing_cells": 0,
                "no_data": {"kind": "value", "value": -9999.0},
                "min_elevation_m": 9.65, "max_elevation_m": 10.0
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
fn a_draft_asks_for_the_roughness_then_makes_a_valid_study() {
    let mut client = Session::start("draft");
    let artefact = terrain(&client.root);
    let empty = plans::structured(client.call("draft_create", "{}"));
    assert_eq!(asked(&empty).len(), 11);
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
    assert_eq!(asked(&view), ["friction"]);
    assert!(view["answers"].get("friction").is_none());
    let finish = |version| json!({"draft_id": id, "version": version}).to_string();
    let refused = plans::assert_tool_error(client.call("draft_finish", &finish(2)));
    assert!(
        refused.contains("Ask the person") && refused.contains("- friction: Enter a roughness")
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
        "outlet": {"edge": "west", "from_m": 6600010, "to_m": 6600025}});
    let view = plans::structured(client.call("draft_answer", &send(2, wrong)));
    assert_eq!(asked(&view), ["outlet", "friction"]);
    assert_eq!(view["answers"]["discharge_m3_s"], 2);
    assert_eq!(view["answers"]["duration_s"], 600);

    let right = json!({
        "friction": {"kind": "roughness", "manning_n": 0.035, "source": "Given by the person"},
        "outlet": {"edge": "east", "from_m": 6600025, "to_m": 6600000},
    });
    let view = plans::structured(client.call("draft_answer", &send(3, right)));
    assert_eq!(asked(&view), [""; 0]);
    let read = plans::structured(client.call("draft_read", &json!({"draft_id": id}).to_string()));
    assert_eq!(read, view);
    let done = plans::structured(client.call("draft_finish", &finish(4)));
    let study = &done["study"];
    assert_eq!(study["numerics"]["scheme"]["kind"], "staggered");
    assert_eq!(study["numerics"]["manning"]["default"]["n"], 0.035);
    assert_eq!(
        study["outputs"]["every_steps"],
        done["technical_values"]["every_steps"]
    );
    let river = json!({"edge": "west", "start_index": 2, "end_index_exclusive": 4, "condition":
        {"kind": "hydraulic", "value": {"river_inflow": {"discharge_m3_s": {"constant": 2.0}}}}});
    assert!(
        study["conditions"]["boundaries"]
            .as_array()
            .unwrap()
            .contains(&river),
        "{study}"
    );
    for tool in ["validate", "estimate"] {
        let reply = plans::structured(client.call(tool, &study.to_string()));
        assert_eq!(
            reply["resolved_study_sha256"],
            done["resolved_study_sha256"]
        );
    }
}

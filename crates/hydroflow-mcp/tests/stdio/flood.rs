//! A river that rises and falls, and a level known where the water leaves.
use super::{
    draft::{asked, terrain},
    *,
};

#[test]
fn a_flood_enters_with_its_exact_volume_and_every_wrong_series_is_refused() {
    let mut client = Session::start("flood");
    let artefact = terrain(&client.root);
    // 1,400, 1,500 then 600 m³. The study stops before the last point, which alone would be a torrent.
    let flood = json!([[0, 2], [200, 12], [400, 3], [600, 3], [900, 50000]]);
    let stage = json!([[0, 6.5], [300, 7], [500, 6.5]]);
    let answers = json!({
        "name": "Flood", "terrain": {"artefact_sha256": artefact},
        "bed": {"kind": "assumption", "description": "Fixture"},
        "river": {"edge": "west", "from_m": 6600100, "to_m": 6600150},
        "discharge_m3_s": {"series": flood}, "river_slope": 0.01,
        "outlet": {"edge": "east", "from_m": 6600000, "to_m": 6600250},
        "outflow": {"kind": "level", "level_m": {"series": stage}}, "start": {"kind": "dry"},
        "friction": {"kind": "roughness", "manning_n": 0.05, "source": "Fixture"},
        "duration_s": 600, "depth_threshold_m": 0.5, "places": [],
    });
    let created = client.call("draft_create", &json!({"answers": answers}).to_string());
    let view = plans::structured(created);
    assert_eq!(
        view["curves"],
        json!([
            {"answer": "discharge_m3_s", "lowest": 2.0, "highest": 12.0, "highest_time_s": 200.0, "volume_m3": 3500.0},
            {"answer": "outflow", "lowest": 6.5, "highest": 7.0, "highest_time_s": 300.0}
        ])
    );
    assert_eq!(view["answers"]["discharge_m3_s"], json!({"points": 5}));
    let whole = json!({"draft_id": view["draft_id"]}).to_string();
    let whole = plans::structured(client.call("draft_read", &whole));
    assert_eq!(whole["answers"]["discharge_m3_s"], json!({"series": flood}));
    let mut version = 1;
    let id = view["draft_id"].clone();
    let mut send = |client: &mut Session, answers: Value| {
        let change = json!({"draft_id": id, "version": version, "answers": answers});
        let reply = client.call("draft_answer", &change.to_string());
        version += u32::from(reply["result"]["isError"] != true);
        (version, reply)
    };
    // The series is never prolonged, and a level below the bed of the outlet holds nothing.
    assert_eq!(asked(&view), ["outflow"]);
    let short = "These values stop after 500 s and the study lasts 600 s.";
    assert!(view["missing"].to_string().contains(short), "{view}");
    let level = |value: Value| json!({"outflow": {"kind": "level", "level_m": value}});
    let low = plans::structured(send(&mut client, level(json!(6))).1);
    let bed = "goes down to 6 m, but the lowest ground there is at 6.05 m";
    assert_eq!(asked(&low), ["outflow"]);
    assert!(low["missing"].to_string().contains(bed), "{low}");

    let many: Vec<_> = (0..1001).map(|time| [time, 1]).collect();
    let points = |points: Value| json!({"discharge_m3_s": {"series": points}});
    let late = json!({"series": [[1, 7]]});
    for (wrong, why) in [
        (json!({"discharge_m3_s": 0}), "positive finite number"),
        (level(late), "Correct outflow: the first time must be 0"),
        (points(json!([])), "first time must be 0"),
        (points(json!([[60, 2], [900, 3]])), "first time must be 0"),
        (points(json!([[0, 2], [60, 3], [60, 4]])), "must be later"),
        (points(json!([[0, 2], [900, -1]])), "cannot be below zero"),
        (points(json!([[0, 2, 5]])), "Correct discharge_m3_s"),
        (points(json!(many)), "1000 points at most"),
    ] {
        let refused = plans::assert_tool_error(send(&mut client, wrong).1);
        assert!(refused.contains(why), "{refused}");
    }
    let held = json!({"series": [[0, 6.5], [300, 7], [600, 6.5]]});
    let slope = json!({"outflow": {"kind": "slope", "slope": 0.01}});
    let mut done = [level(held), slope].map(|outflow| {
        let (version, reply) = send(&mut client, outflow);
        assert_eq!(asked(&plans::structured(reply)), [""; 0]);
        let finish = json!({"draft_id": view["draft_id"], "version": version}).to_string();
        let mut finished = plans::structured(client.call("draft_finish", &finish));
        assert!(!finished["notes"].to_string().contains("Torrent"));
        finished["resolved_study_sha256"].take()
    });
    // The same signals as a study file that holds these points.
    let digest = done[0].as_str().unwrap();
    let saved = client.root.join(format!(".studio-studies/{digest}.json"));
    let study: Value = serde_json::from_slice(&fs::read(saved).unwrap()).unwrap();
    let signal = |points: Value| {
        let sample =
            |point: &Value| json!({"time_s": point[0].as_f64(), "value": point[1].as_f64()});
        let samples: Vec<_> = points.as_array().unwrap().iter().map(sample).collect();
        json!({"series": {"interpolation": "linear", "samples": samples}})
    };
    let sides = study["conditions"]["boundaries"].as_array().unwrap();
    let values: Vec<_> = sides
        .iter()
        .map(|side| &side["condition"]["value"])
        .collect();
    let found = |name: &str, field: &str| values.iter().find_map(|value| value[name].get(field));
    assert_eq!(
        found("river_inflow", "discharge_m3_s"),
        Some(&signal(flood))
    );
    let held = json!([[0, 6.5], [300, 7], [600, 6.5]]);
    assert_eq!(found("level", "stage_m"), Some(&signal(held)));

    // A level could let water in, so the volume is checked with the slope.
    let started = client.planned("launch", &json!({"study_sha256": done[1].take()}));
    let run = json!({"run_id": plans::structured(started)["run_id"]}).to_string();
    assert!((0..800).any(|_| {
        thread::sleep(Duration::from_millis(10));
        plans::structured(client.call("monitor", &run))["state"] == "completed"
    }));
    let result = plans::structured(client.call("inspect", &run));
    let inflow = &result["manifest"]["diagnostics"]["inflow_m3"];
    assert!((inflow.as_f64().unwrap() - 3500.0).abs() < 1e-8, "{inflow}");
}

#[test]
fn a_draft_saved_before_series_existed_reads_the_same() {
    let mut client = Session::start("draft-before");
    let plain = json!({"discharge_m3_s": 2, "duration_s": 600, "outflow": {"kind": "slope", "slope": 0.01}});
    let made = plans::structured(client.call("draft_create", "{}"));
    // Written on 2027-01-02 by the version before.
    let saved = r#"{"sha256":"e9c318e047c72402d86ee8deba6ac8adb664adc3660f4030f3db6614ef8c6adb","draft":{"version":1,"answers":{"discharge_m3_s":2,"duration_s":600,"outflow":{"kind":"slope","slope":0.01}}}}"#;
    let id = "draft-18f6fd6954f14d23-3e1f89-0";
    let file = client.root.join(format!(".study-drafts/{id}.json"));
    fs::write(&file, saved).unwrap();
    let read = plans::structured(client.call("draft_read", &json!({"draft_id": id}).to_string()));
    assert_eq!(read["answers"], plain);
    assert_eq!(read["curves"][0]["volume_m3"], 1200.0);
    assert_eq!(made["curves"], json!([]));
    assert_eq!(fs::read_to_string(&file).unwrap(), saved);
}

#[test]
fn every_point_of_the_longest_series_can_be_read_page_by_page() {
    let mut client = Session::start("draft-pages");
    let point = |at| [f64::from(at) / 7.0, 1.234_567_890_123_456_7];
    let long = json!({"series": (0..1000).map(point).collect::<Vec<_>>()});
    let level = json!({"kind": "level", "level_m": long});
    let create = json!({"answers": {"discharge_m3_s": long, "outflow": level}}).to_string();
    let id = plans::structured(client.call("draft_create", &create))["draft_id"].take();
    let mut all = [vec![], vec![]];
    for from in [0, 400, 800] {
        let read = json!({"draft_id": id, "from_point": from}).to_string();
        let mut answers = plans::structured(client.call("draft_read", &read))["answers"].take();
        // A page sent back would lose the other points.
        let page = json!({"discharge_m3_s": answers["discharge_m3_s"]});
        let back = json!({"draft_id": id, "version": 1, "answers": page}).to_string();
        plans::assert_tool_error(client.call("draft_answer", &back));
        for (path, points) in ["/discharge_m3_s", "/outflow/level_m"].iter().zip(&mut all) {
            points.append(
                answers.pointer_mut(path).unwrap()["series"]
                    .as_array_mut()
                    .unwrap(),
            );
        }
    }
    assert_eq!(json!(all), json!([long["series"], long["series"]]));
}

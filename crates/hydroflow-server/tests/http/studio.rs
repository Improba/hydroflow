use std::{net::Ipv4Addr, os::unix::fs::symlink};

use super::*;

const STUDIO: &str = "/api/v1/studio";
const SAVED: &str = "/api/v1/studio/studies";

fn build_fixture() -> TestRoot {
    let dist = TestRoot::new();
    fs::create_dir(dist.0.join("assets")).unwrap();
    fs::write(
        dist.0.join("index.html"),
        r#"<script type="module" src="/assets/studio.js"></script>"#,
    )
    .unwrap();
    fs::write(dist.0.join("assets/studio.js"), "export const test = true;").unwrap();
    fs::write(
        dist.0.join("THIRD-PARTY-NOTICES.md"),
        "# Third-party notices\n",
    )
    .unwrap();
    dist
}

#[test]
fn studio_is_optional_and_serves_only_local_distribution_assets() {
    let root = TestRoot::new();
    let api = root.start();
    api.get("/").assert_status(404);
    api.get(&format!("{STUDIO}/examples")).assert_status(404);
    drop(api);

    let dist = build_fixture();
    let private = root.0.join("probe.js");
    fs::write(&private, "private content").unwrap();
    symlink(&private, dist.0.join("assets/linked.js")).unwrap();
    fs::hard_link(&private, dist.0.join("assets/hard.js")).unwrap();
    fs::write(dist.0.join("assets/.hidden.js"), "hidden").unwrap();
    fs::write(dist.0.join("assets/studio.js.map"), "source map").unwrap();
    let server = root.start_with(Some(&dist.0));

    let index = server.get("/?example=fictional-wave");
    index.assert_status(200);
    assert_eq!(
        index.header("content-type"),
        Some("text/html; charset=utf-8")
    );
    assert_eq!(index.header("cache-control"), Some("no-store"));
    assert_eq!(index.header("referrer-policy"), Some("no-referrer"));
    assert_eq!(index.header("x-content-type-options"), Some("nosniff"));
    let csp = index.header("content-security-policy").unwrap();
    assert!(csp.contains("default-src 'none'"));
    assert!(csp.contains("frame-ancestors 'none'"));
    assert!(csp.contains("connect-src 'self' https://data.geopf.fr/wms-r;"));

    let script = server.get("/assets/studio.js");
    script.assert_status(200);
    assert_eq!(
        script.header("content-type"),
        Some("text/javascript; charset=utf-8")
    );
    assert_eq!(script.body, b"export const test = true;");
    let head = server.request("HEAD", "/assets/studio.js", &[], "");
    head.assert_status(200);
    assert!(head.body.is_empty());
    let notices = server.get("/THIRD-PARTY-NOTICES.md");
    notices.assert_status(200);
    assert_eq!(
        notices.header("content-type"),
        Some("text/plain; charset=utf-8")
    );
    assert_eq!(notices.body, b"# Third-party notices\n");
    fs::remove_file(dist.0.join("THIRD-PARTY-NOTICES.md")).unwrap();
    symlink(&private, dist.0.join("THIRD-PARTY-NOTICES.md")).unwrap();
    server.get("/THIRD-PARTY-NOTICES.md").assert_status(404);
    for path in [
        "/probe.js",
        "/assets/THIRD-PARTY-NOTICES.md",
        "/assets/%2e%2e%2fprobe.js",
        "/assets/%2ftmp%2fprobe.js",
        "/assets/..%5cprobe.js",
        "/assets/linked.js",
        "/assets/hard.js",
        "/assets/.hidden.js",
        "/assets/studio.js.map",
        "/.index.redb",
        "/.studio-studies",
        "/api/v1/not-found",
    ] {
        server.get(path).assert_status(404);
    }
}

#[test]
fn studio_shares_the_loopback_host_and_origin_checks() {
    let root = TestRoot::new();
    let dist = build_fixture();
    let server = root.start_with(Some(&dist.0));
    let address = server.address.unwrap();
    let other_interface = SocketAddr::from((Ipv4Addr::new(127, 0, 0, 2), address.port()));
    assert!(TcpStream::connect_timeout(&other_interface, Duration::from_secs(1)).is_err());
    let origin = format!("http://{address}");
    for path in ["/", "/assets/studio.js", SAVED] {
        server
            .request("GET", path, &[("Origin", &origin)], "")
            .assert_status(200);
        server
            .request("GET", path, &[("Host", "example.test")], "")
            .assert_status(403);
        for foreign in ["https://example.test", "null", "http://127.0.0.1:1"] {
            let denied = server.request("GET", path, &[("Origin", foreign)], "");
            denied.assert_status(403);
            assert!(denied.header("access-control-allow-origin").is_none());
        }
    }
    let wrong = [
        ("Origin", "https://example.test"),
        ("Content-Type", "application/json"),
    ];
    server
        .request("POST", SAVED, &wrong, HYDRAULIC)
        .assert_status(403);
    server
        .request("POST", SAVED, &[], HYDRAULIC)
        .assert_status(415);
    server
        .request("OPTIONS", SAVED, &wrong, "")
        .assert_status(403);
    assert_eq!(server.get(SAVED).json(200), json!({"studies":[]}));
}

#[test]
fn saves_reopens_and_verifies_studies_across_restart() {
    let root = TestRoot::new();
    let dist = build_fixture();
    let server = root.start_with(Some(&dist.0));
    let rejected = HYDRAULIC.replace("\"columns\": 3", "\"columns\": 3.0");
    server.post(SAVED, &rejected).assert_status(400);
    assert_eq!(server.get(SAVED).json(200), json!({"studies":[]}));
    let result = thread::scope(|scope| {
        let first = scope.spawn(|| server.post(SAVED, HYDRAULIC).json(200));
        let second = server.post(SAVED, &format!("\n{HYDRAULIC}")).json(200);
        assert_eq!(first.join().unwrap(), second);
        second
    });
    let id = result["id"].as_str().unwrap();
    let reopened = format!("{SAVED}/{id}");
    assert_eq!(result["resolved_study_sha256"], id);
    assert_eq!(
        server.post(VALIDATE, HYDRAULIC).json(200)["resolved_study_sha256"],
        id
    );
    assert_eq!(server.get(&reopened).json(200), result);
    drop(server);

    let server = root.start_with(Some(&dist.0));
    assert_eq!(server.get(&reopened).json(200), result);
    assert_eq!(
        server.get(SAVED).json(200),
        json!({"studies":[{"id":id, "name":result["study"]["name"], "model":"swe_2d"}]})
    );
    server
        .get(&format!("{SAVED}/{}", "0".repeat(64)))
        .assert_status(404);
    server
        .get(&format!("{SAVED}/%2e%2e%2fprobe.json"))
        .assert_status(400);
    let stored = root.0.join(".studio-studies").join(format!("{id}.json"));
    let written = fs::metadata(&stored).unwrap().modified().unwrap();
    fs::write(&stored, STUDY).unwrap();
    let file = fs::File::options().write(true).open(&stored).unwrap();
    file.set_modified(written).unwrap();
    server.get(SAVED).assert_status(409);
    server.get(&reopened).assert_status(409);
    server.post(SAVED, HYDRAULIC).assert_status(409);
    let outside = dist.0.join("outside.json");
    fs::write(&outside, HYDRAULIC).unwrap();
    fs::remove_file(&stored).unwrap();
    symlink(&outside, &stored).unwrap();
    server.get(&reopened).assert_status(409);
}

#[test]
fn saves_named_variant_from_a_full_size_studio_request() {
    let root = TestRoot::new();
    let dist = build_fixture();
    let server = root.start_with(Some(&dist.0));
    let original = server.post(SAVED, HYDRAULIC).json(200);
    let source = original["study"].clone();
    let variant_route = format!("{SAVED}/variant");
    let original_name = source["name"].as_str().unwrap();
    let unchanged = json!({"study": source, "name": format!(" {original_name} ")});
    server
        .post(&variant_route, &unchanged.to_string())
        .assert_status(400);

    let name = "Reduced inflow";
    let compact = source.to_string();
    let padding = " ".repeat(32 * 1024 * 1024 - compact.len());
    let request = format!("{{\"study\":{padding}{compact},\"name\":\"{name}\"}}");
    let result = server.post(&variant_route, &request).json(200);
    let mut expected = source;
    expected["name"] = json!(name);
    assert_eq!(result["study"], expected);
    let original_id = original["id"].as_str().unwrap();
    let variant_id = result["id"].as_str().unwrap();
    assert_ne!(original_id, variant_id);
    assert_eq!(
        server.post(VALIDATE, &expected.to_string()).json(200)["resolved_study_sha256"],
        variant_id
    );
    assert_eq!(
        server.get(&format!("{SAVED}/{variant_id}")).json(200),
        result
    );
    assert_eq!(
        server.get(&format!("{SAVED}/{original_id}")).json(200),
        original
    );
    assert_eq!(
        fs::read_to_string(
            root.0
                .join(".studio-studies")
                .join(format!("{original_id}.json"))
        )
        .unwrap(),
        HYDRAULIC
    );
    assert_eq!(server.post(LIST, "{}").json(200)["runs"], json!([]));
}

#[test]
fn published_example_frames_preserve_geometry_units_and_verified_values() {
    let root = TestRoot::new();
    let dist = build_fixture();
    let server = root.start_with(Some(&dist.0));
    let examples = server.get(&format!("{STUDIO}/examples")).json(200);
    assert_eq!(examples["examples"].as_array().unwrap().len(), 3);
    for example in examples["examples"].as_array().unwrap() {
        let id = example["id"].as_str().unwrap();
        let study = server.get(&format!("{STUDIO}/examples/{id}")).json(200);
        assert_eq!(study["model"], example["model"]);
        server.post(VALIDATE, &study.to_string()).assert_status(200);
    }
    server
        .get(&format!("{STUDIO}/examples/unlisted"))
        .assert_status(404);

    let study = server
        .get(&format!("{STUDIO}/examples/fictional-wave"))
        .json(200);
    let launch = server.post(RUNS, &study.to_string()).json(202);
    let id = launch["run_id"].as_str().unwrap();
    server
        .get(&format!("{RUNS}/{id}/events"))
        .assert_status(200);
    let path = format!("{STUDIO}/runs/{id}");
    let metadata = server.get(&path).json(200);
    assert_eq!(metadata["study"], study);
    assert_eq!(metadata["manifest"]["state"], "completed");
    assert_eq!(metadata["frame_count"], 21);
    assert_eq!(metadata["period_s"], 2);
    assert_eq!(metadata["study"]["domain"]["projected_crs"]["epsg"], 2154);
    assert_eq!(
        metadata["study"]["domain"]["grid"]["row_order"],
        "north_to_south"
    );
    assert_eq!(metadata["study"]["outputs"]["fields"][0]["unit"], "m");
    let frame = server.get(&format!("{path}/frames/0/depth"));
    frame.assert_status(200);
    assert_eq!(
        frame.header("content-type"),
        Some("application/octet-stream")
    );
    assert!(frame.header("content-encoding").is_none());
    assert_eq!(
        frame.header("etag"),
        Some(format!("\"{:x}\"", Sha256::digest(&frame.body)).as_str())
    );
    let depths = |payload: &[u8]| {
        let (values, remainder) = payload.as_chunks::<8>();
        assert!(remainder.is_empty());
        values
            .iter()
            .copied()
            .map(f64::from_le_bytes)
            .collect::<Vec<_>>()
    };
    let initial: Vec<f64> =
        serde_json::from_value(study["conditions"]["initial"]["depth_m"].clone()).unwrap();
    assert_eq!(depths(&frame.body), initial);
    let later = server.get(&format!("{path}/frames/20/depth"));
    later.assert_status(200);
    let final_depths = depths(&later.body);
    assert!(
        initial
            .iter()
            .zip(final_depths)
            .any(|(before, after)| *before == 0.0 && after > 0.0)
    );
    for suffix in ["21/depth", "-1/depth", "0/dummy_signal", "0/..%2fzarr.json"] {
        server
            .get(&format!("{path}/frames/{suffix}"))
            .assert_status(404);
    }

    // A failed opening also ends the readings of the run opened before.
    let inputs = root.0.join(id).join("study.resolved.json");
    let kept = fs::read(&inputs).unwrap();
    fs::write(&inputs, "{}").unwrap();
    server.get(&path).assert_status(409);
    for reading in ["frames/0/depth", "peaks/depth"] {
        server.get(&format!("{path}/{reading}")).assert_status(409);
    }
    fs::write(&inputs, kept).unwrap();
    server.get(&path).assert_status(200);

    let chunk = root.0.join(id).join("fields/depth/c/0/0/0");
    let mut bytes = fs::read(&chunk).unwrap();
    bytes[0] ^= 1;
    fs::write(&chunk, bytes).unwrap();
    server.get(&path).assert_status(409);
    server
        .get(&format!("{path}/frames/0/depth"))
        .assert_status(409);
}

#[path = "studio/prepare.rs"]
mod prepare;

#[test]
fn studio_samples_exact_recorded_frames_and_rejects_bad_selections() {
    let root = TestRoot::new();
    let dist = build_fixture();
    let server = root.start_with(Some(&dist.0));
    let study = server
        .get(&format!("{STUDIO}/examples/fictional-wave"))
        .json(200);
    let launch = server.post(RUNS, &study.to_string()).json(202);
    let id = launch["run_id"].as_str().unwrap();
    server
        .get(&format!("{RUNS}/{id}/events"))
        .assert_status(200);
    let path = format!("{STUDIO}/runs/{id}");
    assert_eq!(server.get(&path).json(200)["quality"], "complete");
    let start = serde_json::json!({"easting_m":700010.25,"northing_m":6599990.75});
    let end = serde_json::json!({"easting_m":700080.25,"northing_m":6599960.75});
    let point = serde_json::json!({"target":"point","point":start});
    let series = server
        .post(&format!("{path}/series"), &point.to_string())
        .json(200);
    assert_eq!(series["source"]["stored_frames"], 21);
    assert_eq!(series["data"]["applicability"]["reason"], "missing_mask");
    assert_eq!(series["data"]["samples"][1]["elapsed_s"], 2);
    let line = serde_json::json!({"target":"segment","start":start,"end":end,"frame_index":1});
    let profile = server
        .post(&format!("{path}/profile"), &line.to_string())
        .json(200);
    assert_eq!(profile["elapsed_s"], 2);
    assert!(profile["spans"].as_array().unwrap().len() > 1);
    server
        .post(&format!("{path}/profile"), &point.to_string())
        .assert_status(400);
    server
        .post(&format!("{path}/series"), &line.to_string())
        .assert_status(400);
    server
        .post(&format!("{path}/series"), &"x".repeat(16385))
        .assert_status(413);
    server
        .get(&format!("{path}/peaks/momentum"))
        .assert_status(404);
    for quantity in ["depth", "speed"] {
        let response = server.get(&format!("{path}/peaks/{quantity}"));
        response.assert_status(200);
        let len = u32::from_le_bytes(response.body[..4].try_into().unwrap()) as usize;
        let meta: serde_json::Value = serde_json::from_slice(&response.body[4..4 + len]).unwrap();
        assert_eq!(meta["field"], quantity);
        assert_eq!(meta["sampled_frame_count"], 21);
        assert_eq!(response.body.len(), 4 + len + 9 * 30 * 12);
    }
}

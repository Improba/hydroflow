//! Compare a recorded session with a fixed, independent call sequence after host restart.
use super::*;

const STUDY: &str = include_str!("../../../hydroflow-model/examples/dummy.json");
const EXPECTED: &[(&str, Option<&str>, &str)] = &[
    ("validate", None, "ok"),
    ("estimate", None, "ok"),
    ("plan", Some("launch"), "ok"),
    ("launch", None, "error"),
    ("variant", None, "ok"),
];

fn sequence(page: &Value) -> Vec<(&str, Option<&str>, &str)> {
    page["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|record| {
            (
                record["tool"].as_str().unwrap(),
                record["planned_tool"].as_str(),
                record["outcome"].as_str().unwrap(),
            )
        })
        .collect()
}

fn read(client: &mut Session, digest: &Value) -> Value {
    plans::structured(client.call(
        "study_activity",
        &json!({"study_sha256":digest}).to_string(),
    ))
}

#[test]
fn activity_replay_matches_independent_sequence_after_restart() {
    let mut study: Value = serde_json::from_str(STUDY).unwrap();
    study["name"] = json!("private-study-name-control");
    let mut client = Session::start("activity-replay");
    let result = plans::structured(client.call("validate", &study.to_string()));
    let digest = &result["resolved_study_sha256"];
    plans::structured(client.call("estimate", &study.to_string()));
    let plan = plans::plan_args("launch", &study);
    plans::structured(client.call("plan", &plan.to_string()));
    let failed = json!({"plan_id":"private-plan-secret-control", "arguments":study});
    plans::assert_tool_error(client.call("launch", &failed.to_string()));
    let variant = json!({"name":"private-variant-name-control", "study":study});
    let variant = plans::structured(client.call("variant", &variant.to_string()));
    let variant_digest = &variant["study_sha256"];
    assert_ne!(digest, variant_digest);
    plans::structured(client.call("models", "{}"));

    client.child.kill().unwrap();
    client.child.wait().unwrap();
    (client.child, client.replies) = Session::connect(&client.root);
    client.initialize();

    let page = read(&mut client, digest);
    let actual = sequence(&page);
    assert_eq!(actual, EXPECTED);
    assert_eq!(read(&mut client, digest), page, "readback adds no activity");
    assert_eq!(
        sequence(&read(&mut client, variant_digest)),
        [("variant", None, "ok")]
    );
    let mut other = Session::start("activity-other-root");
    assert!(sequence(&read(&mut other, digest)).is_empty());

    let file = client
        .root
        .join(".study-activity")
        .join(format!("{}.jsonl", digest.as_str().unwrap()));
    let mut stored = fs::read_to_string(&file).unwrap();
    assert!(!stored.contains("private-"));
    assert!(!page.to_string().contains("private-"));
    for record in page["entries"].as_array().unwrap() {
        assert_eq!(record["schema_version"], 1);
        assert_eq!(record["study_sha256"], *digest);
        assert!(record["recorded_at"].as_str().unwrap().ends_with('Z'));
    }
    let last = stored.trim_end().rfind('\n').unwrap();
    stored.truncate(last + 1);
    fs::write(file, stored).unwrap();
    let shortened = read(&mut client, digest);
    assert_eq!(sequence(&shortened), EXPECTED[..EXPECTED.len() - 1]);
    assert_ne!(sequence(&shortened), EXPECTED);

    println!("<!-- activity-evidence -->");
    println!("# Study activity replay\n");
    println!(
        "The test fixed the expected sequence before executing the calls. \
         It restarted stdio before readback.\n"
    );
    println!("| Expected call | Expected outcome | Readback call | Readback outcome |");
    println!("|---|---|---|---|");
    for ((tool, plan, outcome), (read_tool, read_plan, read_outcome)) in EXPECTED.iter().zip(actual)
    {
        let call = |tool: &str, target: Option<&str>| {
            target.map_or_else(
                || format!("`{tool}`"),
                |target| format!("`{tool}` for `{target}`"),
            )
        };
        println!(
            "| {} | `{outcome}` | {} | `{read_outcome}` |",
            call(tool, *plan),
            call(read_tool, read_plan)
        );
    }
    println!(
        "\nThe variant digest returned one `variant` entry. The separate root returned zero entries \
         for the original digest. Repeated reads returned the same page. Neither stored records nor \
         readback contained the private test markers. Removing the final entry shortened readback \
         from {} to {} entries and caused the sequence comparison to fail.",
        EXPECTED.len(),
        sequence(&shortened).len()
    );
    println!("<!-- /activity-evidence -->");
}

#[path = "../examples/support/mod.rs"]
mod support;

fn matches(path: &std::path::Path, expected: &str) -> bool {
    std::fs::read_to_string(path).is_ok_and(|text| text == expected)
}

#[test]
fn generated_contracts_are_current_and_reject_drift() {
    for (path, expected) in support::documents() {
        assert!(
            matches(&path, &expected),
            "update {} with cargo run --locked -p hydroflow-model --example schemas",
            path.display()
        );
        let stale = expected.replace("\"schema_version\"", "\"renamed_version\"");
        assert_ne!(expected, stale);
        assert!(
            !matches(&path, &stale),
            "changed contract accepted as current"
        );
    }
}

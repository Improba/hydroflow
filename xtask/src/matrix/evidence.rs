//! Read the archived D1 evidence selected for the generated matrix.

use crate::discover::Loaded;
use crate::fields::{hex, valid_sha256};
use crate::model::{CLASSES, Case, profile_rank};
use crate::{lock, output, report};
use serde::Deserialize;
use serde::de::IgnoredAny;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(super) const REPORT_PATH: &str = "validation/reports/gates/d1/evidence/etendu.json";
const PROFILE: &str = "etendu";

pub(super) struct Evidence {
    pub commit: String,
    pub verdicts: BTreeMap<String, Verdict>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Verdict {
    Pass,
    Fail,
    DraftNotCounted,
    ExecutionError,
}

impl Verdict {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::ExecutionError => "execution-error",
            Self::DraftNotCounted => "draft-not-counted",
        }
    }
}

#[derive(Deserialize)]
struct GateReport {
    format: u32,
    profile: String,
    mode: String,
    scientific_evidence: bool,
    #[serde(rename = "filter")]
    _filter: (),
    commit: String,
    worktree_dirty: bool,
    lock_sha256: String,
    xtask_build_inputs_sha256: String,
    xtask_build_inputs_verified: bool,
    engine_sha256: String,
    cli_sha256: String,
    cli_capabilities: BTreeSet<String>,
    #[serde(rename = "control_capabilities")]
    _control_capabilities: (),
    #[serde(rename = "control_setup")]
    _control_setup: (),
    cases: Vec<ReportCase>,
}

#[derive(Deserialize)]
struct ReportCase {
    id: String,
    status: String,
    // Format 1 omits class. The case lock binds the class of each ready case.
    class: Option<String>,
    verdict: Verdict,
    metrics: Vec<Measurement>,
    missing_capabilities: Vec<IgnoredAny>,
    reason: Option<String>,
    runs: Vec<ReportRun>,
}

#[derive(Deserialize)]
struct ReportRun {
    execution_error: Option<String>,
}

#[derive(Deserialize)]
struct Measurement {
    name: String,
    value: f64,
    comparisons: Vec<Comparison>,
}

#[derive(Deserialize)]
struct Comparison {
    config: String,
    kind: String,
    threshold: f64,
    passed: bool,
}

pub(super) fn load(root: &Path, cases: &[Loaded]) -> Result<Option<Evidence>, String> {
    let Some(text) = output::read(root, REPORT_PATH)? else {
        return Ok(None);
    };
    let lock = output::read(root, lock::LOCK_PATH)?
        .ok_or_else(|| format!("{} is missing", lock::LOCK_PATH))?;
    parse(&text, &hex(&Sha256::digest(lock.as_bytes())), cases)
        .map_err(|error| format!("{REPORT_PATH}: {error}"))
}

fn parse(text: &str, lock_sha256: &str, cases: &[Loaded]) -> Result<Option<Evidence>, String> {
    let gate: GateReport = serde_json::from_str(text).map_err(|error| {
        format!(
            "invalid gate report at line {}, column {}",
            error.line(),
            error.column()
        )
    })?;
    if gate.format != report::REPORT_FORMAT
        || gate.profile != PROFILE
        || gate.mode != "scientific"
        || !gate.scientific_evidence
        || gate.worktree_dirty
        || !gate.xtask_build_inputs_verified
        || !valid_commit(&gate.commit)
        || ![
            &gate.lock_sha256,
            &gate.xtask_build_inputs_sha256,
            &gate.engine_sha256,
            &gate.cli_sha256,
        ]
        .into_iter()
        .all(|digest| valid_sha256(digest))
    {
        return Err("expected a clean, verified full scientific etendu report".into());
    }
    // An archive can outlive the case lock. Its verdicts cannot describe the new corpus.
    if gate.lock_sha256 != lock_sha256 {
        return Ok(None);
    }
    let mut expected: BTreeMap<_, _> = crate::in_profile(
        cases,
        profile_rank(PROFILE).expect("the gate profile is defined"),
    )
    .into_iter()
    .map(|loaded| (loaded.case.id.as_str(), &loaded.case))
    .collect();
    let mut verdicts = BTreeMap::new();
    for result in gate.cases {
        let case = expected
            .remove(result.id.as_str())
            .ok_or("unexpected or duplicate case ID")?;
        if result.status != case.status
            || !CLASSES.contains(&case.class.as_str())
            || result
                .class
                .as_ref()
                .is_some_and(|class| *class != case.class)
            || !result.missing_capabilities.is_empty()
            || !result.matches_case(case, &gate.cli_capabilities)
        {
            return Err(format!("invalid gate entry for {}", case.id));
        }
        verdicts.insert(result.id, result.verdict);
    }
    if let Some((id, _)) = expected.first_key_value() {
        return Err(format!("missing gate entry for {id}"));
    }
    if verdicts
        .values()
        .all(|v| matches!(v, Verdict::DraftNotCounted))
    {
        return Err("gate report has no executed cases".into());
    }
    Ok(Some(Evidence {
        commit: gate.commit,
        verdicts,
    }))
}

fn valid_commit(commit: &str) -> bool {
    matches!(commit.len(), 40 | 64)
        && commit
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

impl ReportCase {
    fn matches_case(&self, case: &Case, capabilities: &BTreeSet<String>) -> bool {
        if case.status == "draft" {
            return matches!(self.verdict, Verdict::DraftNotCounted)
                && self.metrics.is_empty()
                && self.runs.is_empty();
        }
        if case.status != "ready"
            || matches!(self.verdict, Verdict::DraftNotCounted)
            || self.runs.is_empty()
            || !case.requires.iter().all(|cap| capabilities.contains(cap))
        {
            return false;
        }
        let errors = self
            .runs
            .iter()
            .filter_map(|run| run.execution_error.as_deref());
        if matches!(self.verdict, Verdict::ExecutionError) {
            // Display unsuccessful registered attempts without assigning a numerical score.
            let Some(reason) = self.reason.as_deref() else {
                return false;
            };
            let mut messages = errors.peekable();
            return case.class == "pre-registered"
                && self.metrics.is_empty()
                && messages.peek().is_some()
                && messages.all(|message| !message.trim().is_empty() && reason.contains(message));
        }
        if errors.count() != 0 {
            return false;
        }
        if self.metrics.is_empty() {
            // A completed experiment can fail its convergence requirement before scoring.
            return matches!(self.verdict, Verdict::Fail)
                && case.class == "pre-registered"
                && self
                    .reason
                    .as_ref()
                    .is_some_and(|reason| !reason.trim().is_empty());
        }
        let mut metrics: BTreeMap<_, _> =
            case.metric.iter().map(|m| (m.name.as_str(), m)).collect();
        let mut passed = true;
        for measured in &self.metrics {
            let Some(metric) = metrics.remove(measured.name.as_str()) else {
                return false;
            };
            let mut thresholds: BTreeMap<_, _> = metric
                .threshold
                .iter()
                .filter(|t| t.config == "order1")
                .map(|t| (t.kind.as_str(), t))
                .collect();
            for cmp in &measured.comparisons {
                let Some(t) = thresholds.remove(cmp.kind.as_str()) else {
                    return false;
                };
                if cmp.config != "order1"
                    || t.value != cmp.threshold
                    || !crate::execution::Comparison::new(measured.value, t)
                        .is_ok_and(|computed| computed.passed == cmp.passed)
                {
                    return false;
                }
                passed &= cmp.passed;
            }
            if !measured.value.is_finite() || !thresholds.is_empty() {
                return false;
            }
        }
        metrics.is_empty() && passed == matches!(self.verdict, Verdict::Pass)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matrix::tests::{CASE, loaded};
    use serde_json::{Value, json};
    use std::{fs, path::PathBuf};

    const ID: &str = "a01-essai";
    const DRAFT: &str = "a02-essai";
    const LOCK_TEXT: &str = "frozen cases\n";
    const COMMIT: &str = "1e54e90be6cd9dcf87db8dc8ec4bf1b88f5b4bc7";

    fn lock_digest() -> String {
        hex(&Sha256::digest(LOCK_TEXT.as_bytes()))
    }

    fn cases() -> Vec<Loaded> {
        vec![
            loaded(&CASE.replace("\"draft\"", "\"ready\"")),
            loaded(&CASE.replace(ID, DRAFT)),
        ]
    }

    fn gate() -> Value {
        json!({
            "format": 1,
            "profile": "etendu",
            "mode": "scientific",
            "scientific_evidence": true,
            "filter": null,
            "commit": COMMIT,
            "worktree_dirty": false,
            "lock_sha256": lock_digest(),
            "xtask_build_inputs_sha256": "a".repeat(64),
            "xtask_build_inputs_verified": true,
            "engine_sha256": "b".repeat(64),
            "cli_sha256": "c".repeat(64),
            "cli_capabilities": ["swe-2d"],
            "control_capabilities": null,
            "control_setup": null,
            "cases": [
                {
                    "id": ID,
                    "status": "ready",
                    "verdict": "pass",
                    "metrics": [{"name": "ecart", "value": 0.0,
                        "comparisons": [{"config": "order1", "kind": "max",
                            "threshold": 1e-12, "passed": true}]}],
                    "missing_capabilities": [],
                    "runs": [{"run_id": "test"}],
                    "reason": null
                },
                {
                    "id": DRAFT,
                    "status": "draft",
                    "verdict": "draft-not-counted",
                    "metrics": [],
                    "missing_capabilities": [],
                    "runs": [],
                    "reason": null
                }
            ]
        })
    }

    fn scratch(name: &str) -> PathBuf {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/unit-tmp");
        let dir = base.join(format!("matrix-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn ignores_local_and_stale_reports() {
        let root = scratch("stale");
        let mut report = gate();
        output::write(&root, "validation/reports/etendu.json", &report.to_string()).unwrap();
        assert!(load(&root, &cases()).unwrap().is_none());
        report["lock_sha256"] = json!("0".repeat(64));
        output::write(&root, REPORT_PATH, &report.to_string()).unwrap();
        output::write(&root, lock::LOCK_PATH, LOCK_TEXT).unwrap();
        assert!(load(&root, &cases()).unwrap().is_none());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[cfg(unix)]
    fn refuses_unsafe_report_paths() {
        let root = scratch("unsafe");
        output::write(&root, "validation/reports/etendu.json", &gate().to_string()).unwrap();
        let target = root.join(REPORT_PATH);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(root.join("validation/reports/etendu.json"), target).unwrap();
        assert!(load(&root, &cases()).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn renders_a_gate_failure_with_provenance() {
        let root = scratch("accepted");
        let mut report = gate();
        report["cases"][0]["verdict"] = json!("fail");
        report["cases"][0]["metrics"][0]["value"] = json!(1.0);
        report["cases"][0]["metrics"][0]["comparisons"][0]["passed"] = json!(false);
        output::write(&root, REPORT_PATH, &report.to_string()).unwrap();
        output::write(&root, lock::LOCK_PATH, LOCK_TEXT).unwrap();
        let text = crate::matrix::generate(&root, &cases()).unwrap();
        assert!(text.contains("| ready | fail |"), "{text}");
        assert!(text.contains("| draft | draft-not-counted |"), "{text}");
        assert!(text.contains(&format!("](../../{REPORT_PATH}) for commit `{COMMIT}`.")));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn retains_a_pre_registered_failure_before_aggregate_scoring() {
        let mut cases = cases();
        cases[0].case.class = "pre-registered".into();
        let mut report = gate();
        report["cases"][0]["verdict"] = json!("fail");
        report["cases"][0]["metrics"] = json!([]);
        report["cases"][0]["reason"] = json!("One experiment did not converge.");
        let evidence = parse(&report.to_string(), &lock_digest(), &cases)
            .unwrap()
            .unwrap();
        assert_eq!(evidence.verdicts[ID].label(), "fail");
    }

    #[test]
    fn preserves_an_interrupted_experiment_without_reporting_a_score() {
        let mut cases = cases();
        let mut report = gate();
        let result = &mut report["cases"][0];
        result["verdict"] = json!("execution-error");
        result["reason"] = json!("run 8: incompatible trace");
        result["metrics"] = json!([]);
        result["runs"][0]["execution_error"] = json!("incompatible trace");
        assert!(parse(&report.to_string(), &lock_digest(), &cases).is_err());
        cases[0].case.class = "pre-registered".into();
        let evidence = parse(&report.to_string(), &lock_digest(), &cases)
            .unwrap()
            .unwrap();
        assert_eq!(evidence.verdicts[ID].label(), "execution-error");
        for (field, invalid) in [
            ("verdict", json!("fail")),
            ("reason", json!("unrelated failure")),
            ("metrics", gate()["cases"][0]["metrics"].clone()),
            ("runs", json!([{}])),
        ] {
            let mut altered = report.clone();
            altered["cases"][0][field] = invalid;
            assert!(parse(&altered.to_string(), &lock_digest(), &cases).is_err());
        }
    }

    #[test]
    fn refuses_non_gate_provenance() {
        for (field, invalid) in [
            ("format", json!(2)),
            ("profile", json!("standard")),
            ("mode", json!("negative-control")),
            ("scientific_evidence", json!(false)),
            ("filter", json!({"case": ID})),
            ("commit", json!("unknown [[unsafe]]")),
            ("worktree_dirty", json!(true)),
            ("worktree_dirty", Value::Null),
            ("xtask_build_inputs_verified", json!(false)),
            ("xtask_build_inputs_sha256", Value::Null),
            ("engine_sha256", Value::Null),
            ("cli_sha256", Value::Null),
            ("control_capabilities", json!(["swe-2d"])),
            ("control_setup", json!({})),
        ] {
            let mut report = gate();
            report[field] = invalid;
            assert!(
                parse(&report.to_string(), &lock_digest(), &cases()).is_err(),
                "{field}"
            );
        }
        let mut report = gate();
        report.as_object_mut().unwrap().remove("filter");
        assert!(parse(&report.to_string(), &lock_digest(), &cases()).is_err());
    }

    #[test]
    fn refuses_missing_duplicate_and_unexpected_case_ids() {
        let report = gate();
        let ready = &report["cases"][0];
        let draft = &report["cases"][1];
        let mut unknown = draft.clone();
        unknown["id"] = json!("unknown-case");
        for entries in [
            json!([ready]),
            json!([ready, ready]),
            json!([ready, &unknown]),
        ] {
            let mut report = report.clone();
            report["cases"] = entries;
            assert!(parse(&report.to_string(), &lock_digest(), &cases()).is_err());
        }
    }

    #[test]
    fn rejects_measurements_inconsistent_with_a_successful_comparison() {
        let mut report = gate();
        report["cases"][0]["metrics"][0]["value"] = json!(2e-12);
        assert!(parse(&report.to_string(), &lock_digest(), &cases()).is_err());
    }

    #[test]
    fn refuses_inconsistent_case_entries() {
        for (field, invalid) in [
            ("status", json!("draft")),
            ("class", json!("pre-registered")),
            ("verdict", json!("draft-not-counted")),
            ("verdict", json!("pass | unsafe")),
            ("verdict", json!("skipped")),
            ("verdict", json!("fail")),
            ("metrics", json!([])),
            ("missing_capabilities", json!(["swe-2d"])),
        ] {
            let mut report = gate();
            report["cases"][0][field] = invalid;
            assert!(
                parse(&report.to_string(), &lock_digest(), &cases()).is_err(),
                "{field}"
            );
        }
    }
}

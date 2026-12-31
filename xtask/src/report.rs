//! Rapport de `run` et sortie JSON de `list`. Le JSON est écrit à la main.

use crate::{
    discover::Loaded,
    execution::{self, Cli, Outcome},
};
use hydroflow_model::hydraulic::Scheme;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub const REPORT_FORMAT: u32 = 1;
pub const BUILD_INPUTS_SHA256: Option<&str> = option_env!("HYDROFLOW_XTASK_BUILD_INPUTS_SHA256");

/// Chaîne JSON échappée, guillemets compris.
pub fn js(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Nombre JSON : les valeurs non finies, refusées par `check`, deviennent `null`.
fn jnum(v: f64) -> String {
    if v.is_finite() {
        format!("{v:?}")
    } else {
        "null".to_string()
    }
}

/// Liste des cas en JSON, pour `xtask list --json`.
pub fn list_json(cases: &[&Loaded]) -> String {
    let items: Vec<String> = cases
        .iter()
        .map(|l| {
            let c = &l.case;
            format!(
                "  {{\"id\": {}, \"title\": {}, \"family\": {}, \"class\": {}, \
                 \"profile\": {}, \"status\": {}}}",
                js(&c.id),
                js(&c.title),
                js(&c.family),
                js(&c.class),
                js(&c.profile),
                js(&c.status)
            )
        })
        .collect();
    if items.is_empty() {
        "[]\n".to_string()
    } else {
        format!("[\n{}\n]\n", items.join(",\n"))
    }
}

/// Contexte de l'exécution : commit, outils, machine, date.
pub struct Context {
    pub commit: String,
    /// Arbre de travail modifié par rapport au commit ; `None` hors git.
    pub dirty: Option<bool>,
    /// Empreinte de `validation/cases.lock` au moment du rejeu.
    pub lock_sha256: Option<String>,
    pub engine_sha256: Option<String>,
    pub toolchain: String,
    pub cpu: String,
    pub threads: usize,
    pub date_utc: String,
}

impl Context {
    pub fn collect(root: &Path, git: bool) -> Result<Context, String> {
        let threads = std::thread::available_parallelism().map_or(0, |n| n.get());
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        Ok(Context {
            commit: if git {
                crate::git::head(root)
            } else {
                "unknown".into()
            },
            dirty: if git { crate::git::dirty(root) } else { None },
            lock_sha256: crate::output::read(root, crate::lock::LOCK_PATH)
                .ok()
                .flatten()
                .map(|t| crate::fields::hex(&Sha256::digest(t.as_bytes()))),
            engine_sha256: execution::engine_source_sha256(root)?,
            toolchain: run_text(root, "rustc", &["--version"]),
            cpu: cpu_model(),
            threads,
            date_utc: utc_iso(secs),
        })
    }
}

fn run_text(root: &Path, program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .current_dir(root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn cpu_model() -> String {
    std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|t| {
            t.lines()
                .find(|l| l.starts_with("model name"))
                .and_then(|l| l.split_once(':'))
                .map(|(_, v)| v.trim().to_string())
        })
        .unwrap_or_else(|| "unknown".to_string())
}

/// Date UTC au format ISO 8601, sans dépendance (algorithme des jours civils).
pub fn utc_iso(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// A matrix entry has not been executed.
pub fn verdict(status: &str) -> &'static str {
    if status == "ready" {
        "waiting-engine"
    } else {
        "draft-not-counted"
    }
}

/// Report a profile, optionally limited to a case or running negative controls.
/// What sets a run apart from the whole profile with the reference scheme.
fn filter(only: Option<&str>, scheme: Option<&Scheme>) -> String {
    let case = only.map(|id| format!("\"case\": {}", js(id)));
    let scheme = scheme.map(|scheme| format!("\"scheme\": {}", serde_json::json!(scheme)));
    match [case, scheme].into_iter().flatten().collect::<Vec<_>>() {
        parts if parts.is_empty() => "null".into(),
        parts => format!("{{{}}}", parts.join(", ")),
    }
}

pub fn run_report(
    profile: &str,
    only: Option<&str>,
    ctx: &Context,
    cases: &[&Loaded],
    outcomes: &[Outcome],
    cli: Option<&Cli>,
    control: Option<&BTreeSet<String>>,
) -> String {
    let mut items = Vec::new();
    for (l, result) in cases.iter().zip(outcomes) {
        let c = &l.case;
        let mut thresholds = Vec::new();
        for m in &c.metric {
            for t in &m.threshold {
                thresholds.push(format!(
                    "{{\"metric\": {}, \"config\": {}, \"kind\": {}, \"value\": {}, \"basis\": {}}}",
                    js(&m.name),
                    js(&t.config),
                    js(&t.kind),
                    jnum(t.value),
                    js(&t.basis)
                ));
            }
        }
        let replay = result
            .input_replay
            .as_ref()
            .map_or_else(String::new, |replay| {
                format!(",\n      \"input_replay\": {}", serde_json::json!(replay))
            });
        items.push(format!(
            "    {{\n      \"id\": {},\n      \"status\": {},\n      \"verdict\": {},\n      \
             \"metrics\": {},\n      \"thresholds\": [{}],\n      \"duration_s\": {},\n      \
             \"reason\": {},\n      \"missing_capabilities\": {},\n      \"runs\": {},\n      \
             \"trace_controls\": {}{replay}\n    }}",
            js(&c.id),
            js(&c.status),
            js(result.verdict),
            serde_json::json!(result.metrics),
            thresholds.join(", "),
            serde_json::json!(result.duration_s),
            serde_json::json!(result.reason),
            serde_json::json!(result.missing_capabilities),
            serde_json::json!(result.runs),
            serde_json::json!(result.trace_controls),
        ));
    }
    let cases_json = if items.is_empty() {
        "[]".to_string()
    } else {
        format!("[\n{}\n  ]", items.join(",\n"))
    };
    let inputs_verified = BUILD_INPUTS_SHA256.is_some_and(|built| {
        std::env::var("HYDROFLOW_XTASK_VALIDATED_INPUTS_SHA256")
            .is_ok_and(|expected| built == expected)
    });
    let mode = if control.is_some() {
        "negative-control"
    } else {
        "scientific"
    };
    let scientific_evidence = control.is_none()
        && outcomes.iter().any(|outcome| {
            matches!(outcome.verdict, "pass" | "fail") && !outcome.metrics.is_empty()
        });
    let control_setup = control.map(|_| {
        serde_json::json!({
            "reference": "exact zero, dimensionless synthetic signal",
            "geometry": "single row, 4 columns except for the frozen counts in order metrics",
            "time": "one 1 s dummy step with initial and final frames",
            "threshold_use": "first-order numeric comparator only",
            "trace_source": "separate synthetic accepted-update fixtures"
        })
    });
    format!(
        "{{\n  \"format\": {REPORT_FORMAT},\n  \"profile\": {},\n  \"mode\": {},\n  \
         \"scientific_evidence\": {scientific_evidence},\n  \"filter\": {},\n  \"commit\": {},\n  \
         \"worktree_dirty\": {},\n  \"lock_sha256\": {},\n  \"xtask_build_inputs_sha256\": {},\n  \
         \"xtask_build_inputs_verified\": {inputs_verified},\n  \"engine_sha256\": {},\n  \
         \"cli_sha256\": {},\n  \
         \"cli_capabilities\": {},\n  \"control_capabilities\": {},\n  \"control_setup\": {},\n  \
         \"toolchain\": {},\n  \"machine\": {{\"cpu\": {}, \"threads\": {}}},\n  \"date_utc\": {},\n  \
         \"cases\": {cases_json}\n}}\n",
        js(profile),
        js(mode),
        filter(only, cli.and_then(|cli| cli.scheme.as_ref())),
        js(&ctx.commit),
        ctx.dirty.map_or("null".to_string(), |d| d.to_string()),
        ctx.lock_sha256.as_deref().map_or("null".to_string(), js),
        BUILD_INPUTS_SHA256.map_or("null".to_string(), js),
        serde_json::json!(ctx.engine_sha256),
        serde_json::json!(cli.map(|cli| &cli.sha256)),
        serde_json::json!(cli.map(|cli| &cli.capabilities)),
        serde_json::json!(control),
        serde_json::json!(control_setup),
        js(&ctx.toolchain),
        js(&ctx.cpu),
        ctx.threads,
        js(&ctx.date_utc)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echappe_le_json() {
        assert_eq!(js("a\"b\\c\nd\u{1}"), "\"a\\\"b\\\\c\\nd\\u0001\"");
        assert_eq!(jnum(f64::NAN), "null");
        assert_eq!(jnum(0.5), "0.5");
    }

    #[test]
    fn convertit_les_dates() {
        assert_eq!(utc_iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc_iso(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(utc_iso(1_798_502_400 + 3_661), "2026-12-29T01:01:01Z");
    }

    #[test]
    fn rapport_sans_cas() {
        let ctx = Context {
            commit: "unknown".into(),
            dirty: Some(true),
            lock_sha256: None,
            engine_sha256: None,
            toolchain: "rustc".into(),
            cpu: "cpu".into(),
            threads: 1,
            date_utc: utc_iso(0),
        };
        let text = run_report("smoke", None, &ctx, &[], &[], None, None);
        assert!(text.contains("\"cases\": []") && text.contains("\"engine_sha256\": null"));
        assert!(text.contains("\"filter\": null"));
        assert!(
            text.contains("\"worktree_dirty\": true") && text.contains("\"lock_sha256\": null")
        );
        let partial = run_report("smoke", Some("a01-x"), &ctx, &[], &[], None, None);
        assert!(
            partial.contains("\"filter\": {\"case\": \"a01-x\"}"),
            "{partial}"
        );
    }
}

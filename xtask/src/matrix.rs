//! Generation of the matrix `docs/science/validation.md`.
//!
//! Deterministic output sorted by case ID, with no dates or absolute paths.

mod evidence;

use crate::discover::Loaded;
use crate::model::{Case, PROFILES};
use evidence::Evidence;
use std::path::Path;

pub const MATRIX_PATH: &str = "docs/science/validation.md";

/// Render the complete matrix using the archived gate report when it matches the case lock.
pub fn generate(root: &Path, cases: &[Loaded]) -> Result<String, String> {
    let evidence = evidence::load(root, cases)?;
    Ok(render(cases, evidence.as_ref()))
}

fn render(cases: &[Loaded], evidence: Option<&Evidence>) -> String {
    let mut out = String::new();
    out.push_str("# Validation matrix\n\n");
    out.push_str(
        "> Generated file. To regenerate it, run \
         `cargo run --locked --offline --manifest-path xtask/Cargo.toml -- matrix` \
         from the repository root. The command `xtask matrix --check` detects \
         a stale matrix.\n\n",
    );
    out.push_str(
        "The matrix groups cases by their minimum profile. Each case runs in that profile and in \
         each later profile in the sequence smoke, rapide, standard, etendu, campagne. \
         See the [protocol](protocol.md) for case format and threshold rules.\n",
    );
    if let Some(evidence) = evidence {
        out.push_str(&format!(
            "\nLatest verdicts are from the [D1 gate report (`etendu`)](../../{}) \
             for commit `{}`.\n",
            evidence::REPORT_PATH,
            evidence.commit
        ));
    }
    let active: Vec<&Case> = cases
        .iter()
        .map(|l| &l.case)
        .filter(|c| c.status != "retired")
        .collect();
    for profile in PROFILES {
        out.push_str(&format!("\n## Profile `{profile}`\n\n"));
        let rows: Vec<&&Case> = active.iter().filter(|c| c.profile == *profile).collect();
        if rows.is_empty() {
            out.push_str("No cases.\n");
            continue;
        }
        out.push_str(
            "| ID | Title | What it checks | Family | Class | Reference \
             | `order1` metrics and thresholds | Status | Latest verdict |\n",
        );
        out.push_str("|---|---|---|---|---|---|---|---|---|\n");
        for c in rows {
            let verdict = evidence
                .and_then(|report| report.verdicts.get(&c.id).copied())
                .map_or_else(
                    || crate::report::verdict(&c.status),
                    |verdict| verdict.label(),
                );
            out.push_str(&row(c, verdict));
        }
    }
    let others: Vec<&&Case> = active
        .iter()
        .filter(|c| !PROFILES.contains(&c.profile.as_str()))
        .collect();
    if !others.is_empty() {
        out.push_str("\n## Unknown profile\n\nCases rejected by `xtask check`\n\n");
        for c in others {
            out.push_str(&format!("- `{}` : profile {}.\n", c.id, cell(&c.profile)));
        }
    }
    out.push_str("\n## Retired cases\n\n");
    let retired: Vec<&Case> = cases
        .iter()
        .map(|l| &l.case)
        .filter(|c| c.status == "retired")
        .collect();
    if retired.is_empty() {
        out.push_str("No retired cases.\n");
    }
    for c in retired {
        let reason = c.retired_reason.as_deref().unwrap_or("reason unavailable");
        out.push_str(&format!(
            "- `{}`, {} : {}\n",
            c.id,
            cell(&c.title),
            cell(reason)
        ));
    }
    out
}

fn row(c: &Case, verdict: &str) -> String {
    let reference = match &c.reference.source {
        Some(s) => format!("{}, `{}`", c.reference.kind, s),
        None => c.reference.kind.clone(),
    };
    format!(
        "| `{}` | {} | {} | {} | {} | {} | {} | {} | {verdict} |\n",
        c.id,
        cell(&c.title),
        cell(&c.proves),
        c.family,
        c.class,
        reference,
        metrics(c),
        c.status
    )
}

fn metrics(c: &Case) -> String {
    let parts: Vec<String> = c
        .metric
        .iter()
        .map(|m| {
            let thresholds: Vec<String> = m
                .threshold
                .iter()
                .filter(|t| t.config == "order1" && c.status == "ready")
                .map(|t| format!("{} {:?} ({})", t.kind, t.value, t.basis))
                .collect();
            let shown = if thresholds.is_empty() {
                "pending".to_string()
            } else {
                thresholds.join(", ")
            };
            format!("`{}` [{}] : {}", cell(&m.name), cell(&m.unit), shown)
        })
        .collect();
    if parts.is_empty() {
        "none".to_string()
    } else {
        parts.join("<br>")
    }
}

/// Render literal, single-line text for a Markdown table cell
/// without markup, HTML or autolinks.
fn cell(s: &str) -> String {
    let text = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut escaped = String::new();
    let autolink = text.contains("://") || text.contains("www.") || text.contains('@');
    for ch in text.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '\\' | '|' => {
                escaped.push('\\');
                escaped.push(ch);
            }
            ':' | '.' | '@' if autolink => {
                use std::fmt::Write;
                write!(escaped, "&#{};", ch as u32).unwrap();
            }
            '[' | ']' | '(' | ')' | '!' | '_' | '*' | '`' | '~' => {
                use std::fmt::Write;
                write!(escaped, "&#{};", ch as u32).unwrap();
            }
            _ => escaped.push(ch),
        }
    }
    escaped
}

/// Number of unescaped pipes in a table row.
#[cfg(test)]
fn columns(line: &str) -> usize {
    let (mut count, mut backslashes) = (0, 0);
    for ch in line.chars() {
        if ch == '\\' {
            backslashes += 1;
            continue;
        }
        if ch == '|' && backslashes % 2 == 0 {
            count += 1;
        }
        backslashes = 0;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::parse_case;

    pub(super) fn loaded(text: &str) -> Loaded {
        let case = parse_case(text).unwrap();
        Loaded {
            dir_name: case.id.clone(),
            rel_path: String::new(),
            text: text.to_string(),
            case,
        }
    }

    pub(super) const CASE: &str = r#"
schema = 1
id = "a01-essai"
title = "Title | with pipe \\\\| <!-- & -->"
proves = "A proof."
family = "exact-invariant"
class = "non-negotiable"
profile = "rapide"
status = "draft"
model = "docs/m.md"
requires = ["swe-2d"]
[reference]
kind = "exact"
[[metric]]
name = "ecart"
description = "d"
unit = "m"
kind = "norm"
quantity = "surface"
norm = "linf"
[[metric.threshold]]
config = "order1"
kind = "max"
value = 1e-12
justification = "j"
basis = "floating-point"
"#;

    #[test]
    fn a_draft_shows_pending_even_if_it_has_a_threshold() {
        let text = render(&[loaded(CASE)], None);
        assert!(text.contains("`ecart` [m] : pending"), "{text}");
        assert!(text.contains("Title \\| with pipe"));
        assert!(text.contains("| draft | draft-not-counted |"));
        assert!(
            text.contains("&lt;&#33;-- &amp; --&gt;") && !text.contains("<!--"),
            "{text}"
        );
        assert!(text.contains("## Profile `smoke`\n\nNo cases."));
    }

    #[test]
    fn a_ready_case_displays_the_order1_threshold() {
        let text = render(&[loaded(&CASE.replace("\"draft\"", "\"ready\""))], None);
        assert!(text.contains("max 1e-12 (floating-point)"), "{text}");
    }

    #[test]
    fn retired_cases_are_listed_separately() {
        let retired = CASE.replace(
            "status = \"draft\"",
            "status = \"retired\"\nretired_reason = \"Obsolete.\"",
        );
        let text = render(&[loaded(&retired)], None);
        assert!(
            text.contains(
                "- `a01-essai`, Title \\| with pipe \\\\\\\\\\| &lt;&#33;-- &amp; --&gt; : Obsolete."
            ),
            "{text}"
        );
        assert!(!text.contains("| `a01-essai` |"));
    }

    #[test]
    fn each_row_has_the_same_column_count_as_the_header() {
        let text = render(&[loaded(&CASE.replace("\"draft\"", "\"ready\""))], None);
        let rows: Vec<&str> = text.lines().filter(|l| l.starts_with('|')).collect();
        assert_eq!(rows.len(), 3, "{text}");
        for row in &rows {
            assert_eq!(columns(row), columns(rows[0]), "{row}");
        }
    }

    #[test]
    fn free_text_does_not_render_links_or_images() {
        let text = cell("![title](image.png) and [link](https://example.invalid)");
        assert_eq!(
            text,
            "&#33;&#91;title&#93;&#40;image&#46;png&#41; and &#91;link&#93;&#40;https&#58;//example&#46;invalid&#41;"
        );
    }

    #[test]
    fn rendering_is_stable() {
        assert_eq!(render(&[loaded(CASE)], None), render(&[loaded(CASE)], None));
    }
}

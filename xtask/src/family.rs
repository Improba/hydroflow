//! Cohérence entre la famille de preuve, la nature de la référence et les seuils.
//!
//! Ces règles valent pour tout seuil présent, quel que soit l'état du cas.

use crate::model::{Case, FAMILIES};

/// Règle d'une famille : natures de référence permises, bases permises, et sorte de
/// seuil imposée (`Some("max")`) ou libre (`None`).
struct Rule {
    refs: &'static [&'static str],
    bases: &'static [&'static str],
    only: Option<&'static str>,
}

fn rule(family: &str) -> Option<Rule> {
    Some(match family {
        "exact-invariant" => Rule {
            refs: &["exact"],
            bases: &["floating-point"],
            only: Some("max"),
        },
        "convergence-order" => Rule {
            refs: &["analytic", "exact"],
            bases: &["theory", "oracle", "third-party"],
            only: None,
        },
        "error-level" => Rule {
            refs: &["analytic", "oracle", "third-party"],
            bases: &["oracle", "third-party"],
            only: Some("max"),
        },
        "measurement" => Rule {
            refs: &["measurement"],
            bases: &["measurement-uncertainty", "intercode-spread"],
            only: None,
        },
        "intercode-envelope" => Rule {
            refs: &["third-party"],
            bases: &["intercode-spread"],
            only: None,
        },
        "regression" => Rule {
            refs: &["engine-archive"],
            bases: &["engine-archive"],
            only: None,
        },
        _ => return None,
    })
}

pub fn check_family(e: &mut Vec<String>, c: &Case, ready: bool) {
    if !FAMILIES.contains(&c.family.as_str()) {
        return;
    }
    let Some(r) = rule(&c.family) else { return };
    let fam = &c.family;
    if !r.refs.contains(&c.reference.kind.as_str()) {
        e.push(format!(
            "champ `reference.kind` : la famille {fam} exige une référence parmi {}, pas {}",
            r.refs.join(", "),
            c.reference.kind
        ));
    }
    for m in &c.metric {
        for t in &m.threshold {
            if !r.bases.contains(&t.basis.as_str()) {
                e.push(format!(
                    "metric « {} » : base {} refusée pour la famille {fam} ; bases permises : {}",
                    m.name,
                    t.basis,
                    r.bases.join(", ")
                ));
            }
            if let Some(only) = r.only.filter(|o| *o != t.kind) {
                e.push(format!(
                    "metric « {} » : seuil {} refusé, la famille {fam} n'admet que des seuils {only}",
                    m.name, t.kind
                ));
            }
        }
    }
    if fam == "intercode-envelope" && !c.metric.iter().any(|m| m.kind == "envelope") {
        e.push("la famille intercode-envelope exige au moins une métrique de type envelope".into());
    }
    if fam == "convergence-order" {
        let orders: Vec<_> = c.metric.iter().filter(|m| m.kind == "order").collect();
        if orders.is_empty() {
            e.push("la famille convergence-order exige au moins une métrique de type order".into());
        } else if ready
            && !orders.iter().any(|m| {
                m.threshold
                    .iter()
                    .any(|t| t.kind == "min" && t.config == "order1" && t.basis == "theory")
            })
        {
            e.push(
                "la famille convergence-order exige, pour un cas prêt, un seuil min order1 de base theory sur une \
                 métrique de type order"
                    .into(),
            );
        }
    }
}

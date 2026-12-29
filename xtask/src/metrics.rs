//! Contrôle des métriques (type et champs propres) et de leurs seuils.

use crate::fields::*;
use crate::model::*;
use crate::refs;
use std::collections::BTreeMap;

/// Champs (obligatoires, facultatifs) de chaque type de métrique.
fn kind_fields(kind: &str) -> Option<(&'static [&'static str], &'static [&'static str])> {
    Some(match kind {
        "norm" => (&["quantity", "norm"], &[]),
        "order" => (&["quantity", "norm", "grids"], &[]),
        "scalar" => (&["observable"], &["target"]),
        "probe" => (&["probe", "quantity", "column", "uncertainty"], &[]),
        "envelope" => (&["quantity", "lower", "upper"], &[]),
        _ => return None,
    })
}

pub fn check_metrics(e: &mut Vec<String>, c: &Case, ready: bool) {
    if c.metric.is_empty() {
        e.push("aucune métrique : ajoutez au moins un bloc [[metric]]".into());
    }
    let mut names = BTreeMap::new();
    for m in &c.metric {
        let at = format!("metric « {} »", m.name);
        if !valid_name(&m.name) {
            e.push(format!(
                "{at} : `name` doit suivre la forme d'un identifiant (minuscules, chiffres, tirets)"
            ));
        }
        if *names
            .entry(m.name.as_str())
            .and_modify(|n| *n += 1)
            .or_insert(1)
            == 2
        {
            e.push(format!(
                "{at} : nom déjà employé dans ce cas, chaque métrique a un nom unique"
            ));
        }
        one_line(e, "metric.description", &m.description);
        one_line(e, "metric.unit", &m.unit);
        if one_of(e, "metric.kind", &m.kind, METRIC_KINDS) {
            check_kind_fields(e, c, m, &at);
        }
        check_thresholds(e, m, &at, ready);
    }
}

fn check_kind_fields(e: &mut Vec<String>, c: &Case, m: &Metric, at: &str) {
    let (required, optional) = kind_fields(&m.kind).unwrap_or((&[], &[]));
    let present = m.kind_fields();
    for f in &present {
        if !required.contains(f) && !optional.contains(f) {
            e.push(format!(
                "{at} : champ `{f}` interdit pour une métrique de type {} ; champs permis : {}",
                m.kind,
                [required, optional].concat().join(", ")
            ));
        }
    }
    for f in required.iter().filter(|f| !present.contains(f)) {
        e.push(format!(
            "{at} : champ `{f}` absent, obligatoire pour une métrique de type {}",
            m.kind
        ));
    }
    if let Some(q) = &m.quantity {
        one_of(e, "metric.quantity", q, QUANTITIES);
    }
    if let Some(n) = &m.norm {
        one_of(e, "metric.norm", n, NORMS);
    }
    if let Some(g) = &m.grids
        && (g.len() < 2 || g[0] <= 0 || g.windows(2).any(|w| w[0] >= w[1]))
    {
        e.push(format!(
            "{at} : `grids` attend au moins deux entiers positifs strictement croissants"
        ));
    }
    for (field, value) in [("observable", &m.observable), ("probe", &m.probe)] {
        if let Some(v) = value.as_deref().filter(|v| !valid_name(v)) {
            e.push(format!(
                "{at} : `{field}` « {v} » doit être un identifiant (minuscules, chiffres, tirets)"
            ));
        }
    }
    if let Some(t) = m.target.filter(|t| !t.is_finite()) {
        e.push(format!("{at} : `target` {t} n'est pas un nombre fini"));
    }
    if let Some(col) = &m.column {
        one_line(e, "metric.column", col);
    }
    if let Some(u) = m.uncertainty.filter(|u| !(u.is_finite() && *u > 0.0)) {
        e.push(format!(
            "{at} : `uncertainty` {u} doit être un nombre positif"
        ));
    }
    let paths = refs::file_paths(c);
    for (field, value) in [("lower", &m.lower), ("upper", &m.upper)] {
        if let Some(p) = value.as_deref().filter(|p| !paths.contains(p)) {
            e.push(format!(
                "{at} : `{field}` {p} doit figurer dans reference.files"
            ));
        }
    }
}

fn check_thresholds(e: &mut Vec<String>, m: &Metric, at: &str, ready: bool) {
    let mut seen: BTreeMap<(&str, &str), f64> = BTreeMap::new();
    for t in &m.threshold {
        let ok_cfg = one_of(e, "metric.threshold.config", &t.config, CONFIGS);
        let ok_kind = one_of(e, "metric.threshold.kind", &t.kind, THRESHOLD_KINDS);
        one_of(e, "metric.threshold.basis", &t.basis, BASES);
        one_line(e, "metric.threshold.justification", &t.justification);
        if !t.value.is_finite() {
            e.push(format!(
                "{at} : seuil {} non fini, donnez un nombre",
                t.config
            ));
        } else if t.kind == "max" && t.value < 0.0 {
            e.push(format!(
                "{at} : seuil max {} négatif, impossible pour un écart",
                t.value
            ));
        }
        if m.kind == "order" && t.kind == "max" {
            e.push(format!(
                "{at} : une métrique de type order porte un seuil min (ordre observé minimal), pas max"
            ));
        }
        if ok_cfg && ok_kind && seen.insert((&t.config, &t.kind), t.value).is_some() {
            e.push(format!(
                "{at} : deux seuils {} {} ; gardez-en un seul",
                t.config, t.kind
            ));
        }
    }
    for cfg in CONFIGS {
        if let (Some(min), Some(max)) = (seen.get(&(cfg, "min")), seen.get(&(cfg, "max")))
            && min > max
        {
            e.push(format!(
                "{at} : seuils {cfg} incompatibles, min {min} supérieur à max {max}"
            ));
        }
    }
    if ready && !m.threshold.iter().any(|t| t.config == "order1") {
        e.push(format!(
            "{at} : aucun seuil order1 ; un cas prêt exige au moins un seuil order1 justifié par métrique"
        ));
    }
}

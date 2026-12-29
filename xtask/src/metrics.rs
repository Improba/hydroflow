//! Contrôle des métriques (type et champs propres) et de leurs seuils.

use crate::csv::{self, Table};
use crate::fields::*;
use crate::model::*;
use crate::refs;
use std::collections::BTreeMap;
use std::path::Path;

/// Champs (obligatoires, facultatifs) de chaque type de métrique.
fn kind_fields(kind: &str) -> Option<(&'static [&'static str], &'static [&'static str])> {
    Some(match kind {
        "norm" => (&["quantity", "norm"], &[]),
        "order" => (&["quantity", "norm", "grids"], &[]),
        "scalar" => (&["observable"], &["target"]),
        "probe" => (&["probe", "quantity", "file", "column", "uncertainty"], &[]),
        "envelope" => (&["quantity", "lower", "upper"], &[]),
        _ => return None,
    })
}

pub fn check_metrics(e: &mut Vec<String>, root: &Path, c: &Case, ready: bool) {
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
            check_order(e, m, &at);
            check_metric_data(e, root, c, m, &at, ready);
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
        && (g.len() < crate::order::MIN_GRIDS || g[0] <= 0 || g.windows(2).any(|w| w[0] >= w[1]))
    {
        e.push(format!(
            "{at} : `grids` attend au moins trois entiers positifs strictement croissants"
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
    if m.lower.is_some() && m.lower == m.upper {
        e.push(format!("{at} : `lower` et `upper` désignent le même fichier ; une enveloppe a deux bornes distinctes"));
    }
    for (field, value) in [("lower", &m.lower), ("upper", &m.upper), ("file", &m.file)] {
        if let Some(p) = value {
            match paths.iter().filter(|path| *path == p).count() {
                0 => e.push(format!(
                    "{at} : `{field}` {p} doit figurer dans reference.files"
                )),
                1 => {}
                _ => e.push(format!(
                    "{at} : `{field}` {p} doit désigner une entrée unique de reference.files"
                )),
            }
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

/// Une métrique `order` atteste une convergence : seuil `min` strictement positif,
/// unité sans dimension (`1`), base `theory`.
fn check_order(e: &mut Vec<String>, m: &Metric, at: &str) {
    if m.kind != "order" {
        return;
    }
    if m.unit != "1" {
        e.push(format!(
            "{at} : un ordre de convergence est sans dimension, écrivez unit = \"1\""
        ));
    }
    for t in &m.threshold {
        if t.kind == "min" && (t.value.is_nan() || t.value <= 0.0) {
            e.push(format!(
                "{at} : seuil min {} : un ordre observé minimal est strictement positif",
                t.value
            ));
        }
        if t.basis != "theory" {
            e.push(format!(
                "{at} : base {} refusée pour un ordre de convergence ; base exigée : theory",
                t.basis
            ));
        }
    }
}

/// Les feuilles locales sont contrôlées directement. Pour le cache, la porte
/// conserve le contrôle des données avec l'empreinte du manifeste.
fn check_metric_data(
    e: &mut Vec<String>,
    root: &Path,
    c: &Case,
    m: &Metric,
    at: &str,
    ready: bool,
) {
    let local = refs::local_paths(c);
    let load = |file: &str| {
        if !file.to_ascii_lowercase().ends_with(".csv") {
            return Err(format!(
                "{file} : un fichier local de sonde ou de borne doit être un CSV"
            ));
        }
        Table::read(root, file)
    };
    let result = if let (Some(file), Some(column)) = (m.file.as_deref(), m.column.as_deref())
        && local.contains(&file)
        && (ready || root.join(file).is_file())
    {
        load(file).and_then(|table| table.check_probe(file, column))
    } else if ready && let (Some(lo), Some(hi)) = (m.lower.as_deref(), m.upper.as_deref()) {
        match (local.contains(&lo), local.contains(&hi)) {
            (true, true) => load(lo)
                .and_then(|lower| load(hi).and_then(|upper| csv::check_envelope(&lower, &upper))),
            (true, false) => load(lo).map(|_| ()),
            (false, true) => load(hi).map(|_| ()),
            (false, false) => Ok(()),
        }
    } else {
        Ok(())
    };
    if let Err(msg) = result {
        e.push(format!("{at} : {msg}"));
    }
}

//! Contrôle des cas : format (section 2 du cahier des charges) et états (section 3).
//!
//! Chaque message dit quel champ corriger ; `check_all` le préfixe du fichier.

use crate::discover::{Discovery, Loaded};
use crate::fields::*;
use crate::model::*;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

/// Contrôle tous les cas découverts. Rend la liste des erreurs, vide si tout passe.
pub fn check_all(root: &Path, found: &Discovery) -> Vec<String> {
    let manifest_exists = root.join("data/manifest.toml").is_file();
    let mut errors: Vec<String> = found
        .unreadable
        .iter()
        .map(|u| format!("{} : {}", u.rel_path, u.message))
        .collect();
    let mut seen: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for loaded in &found.cases {
        seen.entry(loaded.case.id.as_str())
            .or_default()
            .push(&loaded.rel_path);
        for e in check_case(root, loaded, manifest_exists) {
            errors.push(format!("{} : {e}", loaded.rel_path));
        }
    }
    for (id, files) in seen.iter().filter(|(_, f)| f.len() > 1) {
        errors.push(format!(
            "identifiant « {id} » utilisé par plusieurs cas ({}) : donnez à chacun un identifiant unique",
            files.join(", ")
        ));
    }
    errors
}

/// Contrôle un cas. Les messages ne portent pas le nom du fichier.
pub fn check_case(root: &Path, loaded: &Loaded, manifest_exists: bool) -> Vec<String> {
    let c = &loaded.case;
    let mut e = Vec::new();
    if c.schema != 1 {
        e.push(format!(
            "champ `schema` : valeur {} refusée, seule la valeur 1 existe",
            c.schema
        ));
    }
    if !valid_id(&c.id) {
        e.push(format!(
            "champ `id` : « {} » ne suit pas la forme ^[a-z0-9][a-z0-9-]{{2,63}}$ \
             (minuscules, chiffres et tirets)",
            c.id
        ));
    }
    if c.id != loaded.dir_name {
        e.push(format!(
            "champ `id` : « {} » diffère du nom du dossier « {} » : renommez l'un ou l'autre",
            c.id, loaded.dir_name
        ));
    }
    let texts = [("title", &c.title), ("proves", &c.proves)];
    for (field, value) in texts {
        not_empty(&mut e, field, value);
    }
    let families_ok = one_of(&mut e, "family", &c.family, FAMILIES);
    let class_ok = one_of(&mut e, "class", &c.class, CLASSES);
    one_of(&mut e, "profile", &c.profile, PROFILES);
    let status_ok = one_of(&mut e, "status", &c.status, STATUSES);
    if families_ok
        && class_ok
        && let Some(needed) = required_class(&c.family)
        && c.class != needed
    {
        e.push(format!(
            "champ `class` : la famille {} exige la classe {needed}, pas {}",
            c.family, c.class
        ));
    }
    let ready = status_ok && c.status == "ready";
    match (&c.retired_reason, status_ok && c.status == "retired") {
        (None, true) => e.push("champ `retired_reason` absent : un cas retiré dit pourquoi".into()),
        (Some(r), true) => not_empty(&mut e, "retired_reason", r),
        (Some(_), false) => e.push(
            "champ `retired_reason` présent alors que le cas n'est pas retiré : retirez-le".into(),
        ),
        (None, false) => {}
    }
    if let Some(msg) = path_problem(&c.model) {
        e.push(format!("champ `model` : {msg}"));
    } else if ready && !root.join(&c.model).is_file() {
        e.push(format!(
            "champ `model` : la fiche {} n'existe pas ; un cas prêt exige sa fiche de modèle",
            c.model
        ));
    }
    if c.requires.is_empty() {
        e.push("champ `requires` vide : nommez au moins une capacité du moteur".into());
    }
    for r in c.requires.iter().filter(|r| !valid_capability(r)) {
        e.push(format!(
            "champ `requires` : « {r} » doit être en minuscules et tirets (ex. swe-2d)"
        ));
    }
    check_reference(&mut e, root, c, ready, manifest_exists);
    check_metrics(&mut e, c, ready);
    check_verification(&mut e, c, ready);
    for (field, value) in all_texts(c) {
        if value.contains('\u{2014}') {
            e.push(format!(
                "champ `{field}` : remplacez le tiret cadratin par une virgule ou deux points"
            ));
        }
    }
    e
}

fn check_reference(e: &mut Vec<String>, root: &Path, c: &Case, ready: bool, manifest: bool) {
    let r = &c.reference;
    if one_of(e, "reference.kind", &r.kind, REF_KINDS)
        && r.kind == "engine-archive"
        && c.family != "regression"
    {
        e.push(
            "champ `reference.kind` : engine-archive n'est permis qu'avec family = \"regression\""
                .into(),
        );
    }
    for (field, value) in [("reference.source", &r.source), ("reference.note", &r.note)] {
        if let Some(v) = value {
            not_empty(e, field, v);
        }
    }
    if ready && r.kind != "exact" && r.files.is_empty() {
        e.push(format!(
            "champ `reference.files` vide : une référence {} prête exige au moins un fichier",
            r.kind
        ));
    }
    for (i, f) in r.files.iter().enumerate() {
        let at = format!("reference.files[{}]", i + 1);
        match (&f.path, &f.manifest) {
            (Some(path), None) => check_file(e, root, &at, path, f.sha256.as_deref(), ready),
            (None, Some(key)) => {
                if f.sha256.is_some() {
                    e.push(format!("`{at}` : l'empreinte d'une entrée manifest est dans data/manifest.toml, retirez sha256"));
                }
                if !valid_manifest_key(key) {
                    e.push(format!("`{at}` : clé manifest « {key} » invalide (minuscules, chiffres, - _ . /)"));
                } else if ready && manifest {
                    e.push(format!(
                        "`{at}` : data/manifest.toml existe mais son contrôle n'est pas encore écrit \
                         dans xtask ; complétez xtask avant de passer ce cas à ready"
                    ));
                }
            }
            _ => e.push(format!("`{at}` : donnez soit {{ path, sha256 }}, soit {{ manifest }}, pas les deux ni aucun")),
        }
    }
}

fn check_file(
    e: &mut Vec<String>,
    root: &Path,
    at: &str,
    path: &str,
    sha: Option<&str>,
    ready: bool,
) {
    if let Some(msg) = path_problem(path) {
        e.push(format!("`{at}.path` : {msg}"));
        return;
    }
    if let Some(s) = sha
        && !valid_sha256(s)
    {
        e.push(format!(
            "`{at}.sha256` : attendu 64 caractères hexadécimaux en minuscules"
        ));
        return;
    }
    if !ready {
        return;
    }
    let Some(expected) = sha else {
        e.push(format!(
            "`{at}.sha256` absent : un cas prêt donne l'empreinte de {path} (sha256sum)"
        ));
        return;
    };
    match std::fs::read(root.join(path)) {
        Err(_) => e.push(format!(
            "`{at}.path` : le fichier {path} n'existe pas ou ne se lit pas"
        )),
        Ok(bytes) => {
            let actual = hex(&Sha256::digest(&bytes));
            if actual != expected {
                e.push(format!(
                    "`{at}.sha256` : empreinte fausse pour {path} (attendue {expected}, calculée {actual}) ; \
                     le fichier a changé ou l'empreinte est mal recopiée"
                ));
            }
        }
    }
}

fn check_metrics(e: &mut Vec<String>, c: &Case, ready: bool) {
    if c.metric.is_empty() {
        e.push("aucune métrique : ajoutez au moins un bloc [[metric]]".into());
    }
    let mut names = BTreeMap::new();
    for m in &c.metric {
        let at = format!("metric « {} »", m.name);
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
        for (field, value) in [
            ("name", &m.name),
            ("description", &m.description),
            ("unit", &m.unit),
        ] {
            not_empty(e, &format!("metric.{field}"), value);
        }
        let mut pairs = BTreeMap::new();
        for t in &m.threshold {
            let ok_cfg = one_of(e, "metric.threshold.config", &t.config, CONFIGS);
            let ok_kind = one_of(e, "metric.threshold.kind", &t.kind, THRESHOLD_KINDS);
            one_of(e, "metric.threshold.basis", &t.basis, BASES);
            if !t.value.is_finite() {
                e.push(format!(
                    "{at} : seuil {} non fini, donnez un nombre",
                    t.config
                ));
            }
            not_empty(e, "metric.threshold.justification", &t.justification);
            if ok_cfg
                && ok_kind
                && pairs
                    .insert((t.config.as_str(), t.kind.as_str()), ())
                    .is_some()
            {
                e.push(format!(
                    "{at} : deux seuils {} {} ; gardez-en un seul",
                    t.config, t.kind
                ));
            }
        }
        if ready && !m.threshold.iter().any(|t| t.config == "order1") {
            e.push(format!(
                "{at} : aucun seuil order1 ; un cas prêt exige au moins un seuil order1 justifié par métrique"
            ));
        }
    }
}

fn check_verification(e: &mut Vec<String>, c: &Case, ready: bool) {
    let v = c.verification.clone().unwrap_or_default();
    if ready && c.verification.is_none() {
        e.push("bloc [verification] absent : un cas prêt porte by, model, date et scope".into());
        return;
    }
    let fields = [
        ("by", &v.by),
        ("model", &v.model),
        ("date", &v.date),
        ("scope", &v.scope),
    ];
    for (field, value) in fields {
        match value {
            Some(s) if s.trim().is_empty() => {
                e.push(format!("champ `verification.{field}` vide : remplissez-le"))
            }
            None if ready => e.push(format!(
                "champ `verification.{field}` absent : un cas prêt le remplit"
            )),
            _ => {}
        }
    }
    if let Some(d) = v
        .date
        .as_deref()
        .filter(|d| !d.trim().is_empty() && !valid_date(d))
    {
        e.push(format!(
            "champ `verification.date` : « {d} » n'est pas une date AAAA-MM-JJ valide"
        ));
    }
}

fn all_texts(c: &Case) -> Vec<(&'static str, &str)> {
    let mut out = vec![("title", c.title.as_str()), ("proves", c.proves.as_str())];
    out.extend(c.retired_reason.as_deref().map(|s| ("retired_reason", s)));
    out.extend(c.reference.note.as_deref().map(|s| ("reference.note", s)));
    for m in &c.metric {
        out.push(("metric.description", m.description.as_str()));
        out.extend(
            m.threshold
                .iter()
                .map(|t| ("metric.threshold.justification", t.justification.as_str())),
        );
    }
    if let Some(v) = &c.verification {
        out.extend(v.scope.as_deref().map(|s| ("verification.scope", s)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::parse_case;

    const DRAFT: &str = "schema = 1\nid = \"a01-essai\"\ntitle = \"T\"\nproves = \"P\"\n\
        family = \"exact-invariant\"\nclass = \"non-negotiable\"\nprofile = \"smoke\"\n\
        status = \"draft\"\nmodel = \"docs/absente.md\"\nrequires = [\"swe-2d\"]\n\
        [reference]\nkind = \"exact\"\n[[metric]]\nname = \"m\"\ndescription = \"d\"\nunit = \"m\"\n";

    fn errors(text: &str, dir_name: &str) -> Vec<String> {
        let case = parse_case(text).unwrap();
        let loaded = Loaded {
            dir_name: dir_name.into(),
            rel_path: String::new(),
            case,
        };
        check_case(Path::new("/nonexistent"), &loaded, false)
    }

    #[test]
    fn un_brouillon_n_exige_ni_fiche_ni_verification() {
        assert!(errors(DRAFT, "a01-essai").is_empty());
    }

    #[test]
    fn le_meme_cas_pret_est_refuse() {
        let found = errors(&DRAFT.replace("\"draft\"", "\"ready\""), "a01-essai");
        assert!(
            found.iter().any(|e| e.contains("fiche docs/absente.md")),
            "{found:?}"
        );
        assert!(found.iter().any(|e| e.contains("[verification] absent")));
        assert!(found.iter().any(|e| e.contains("aucun seuil order1")));
    }
}

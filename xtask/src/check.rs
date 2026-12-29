//! Contrôle des cas : format, états, cohérence par famille et verrou des preuves.
//!
//! Chaque message dit quel champ corriger ; `check_all` le préfixe du fichier.

use crate::discover::{Discovery, Loaded};
use crate::fields::*;
use crate::fsguard::{self, Probe};
use crate::manifest::{self, Manifest};
use crate::model::*;
use crate::{family, lock, metrics, refs};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Contexte commun aux cas : racine, manifeste des données et bibliographie.
pub struct Env<'a> {
    pub root: &'a Path,
    pub manifest: Option<Result<Manifest, String>>,
    pub bibliography: Result<String, String>,
}

impl<'a> Env<'a> {
    pub fn load(root: &'a Path) -> Env<'a> {
        let bibliography = fsguard::read_confined(root, refs::BIBLIOGRAPHY)
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .map_err(|m| {
                format!(
                    "{m} ; un cas prêt cite sa source dans {}",
                    refs::BIBLIOGRAPHY
                )
            });
        Env {
            root,
            manifest: manifest::load(root),
            bibliography,
        }
    }
}

/// Contrôle tous les cas découverts ; `with_lock` ajoute la comparaison au verrou.
/// Dans un worktree git (`git`), les pièces des cas prêts doivent être suivies.
/// Rend la liste des erreurs, vide si tout passe.
pub fn check_all(root: &Path, git: bool, found: &Discovery, with_lock: bool) -> Vec<String> {
    let env = Env::load(root);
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
        for e in check_case(&env, loaded) {
            errors.push(format!("{} : {e}", loaded.rel_path));
        }
    }
    for (id, files) in seen.iter().filter(|(_, f)| f.len() > 1) {
        errors.push(format!(
            "identifiant « {id} » utilisé par plusieurs cas ({}) : donnez à chacun un identifiant unique",
            files.join(", ")
        ));
    }
    if let Some(Err(m)) = &env.manifest {
        errors.push(m.clone());
    }
    if with_lock {
        errors.extend(lock::compare(root, found));
    }
    if git {
        errors.extend(untracked(root, found, with_lock));
    }
    errors
}

/// Pièces d'un cas prêt qui ne sont pas suivies par git : `case.toml`, références
/// locales, fiche de modèle, bibliographie, manifeste référencé et verrou contrôlé.
fn untracked(root: &Path, found: &Discovery, with_lock: bool) -> Vec<String> {
    let mut paths = BTreeSet::new();
    if with_lock {
        paths.insert(lock::LOCK_PATH.to_string());
    }
    for l in found.cases.iter().filter(|l| l.case.status == "ready") {
        paths.insert(l.rel_path.clone());
        paths.extend(refs::local_paths(&l.case).into_iter().map(String::from));
        if path_problem(&l.case.model).is_none() {
            paths.insert(l.case.model.clone());
        }
        paths.insert(refs::BIBLIOGRAPHY.to_string());
        if !refs::manifest_entries(&l.case).is_empty() {
            paths.insert(manifest::MANIFEST_PATH.to_string());
        }
    }
    match crate::git::untracked(root, &paths) {
        Err(m) => vec![m],
        Ok(list) => list
            .into_iter()
            .map(|p| format!("{p} n'est pas suivi par git : ajoutez-le à l'index avec git add"))
            .collect(),
    }
}

/// Contrôle un cas. Les messages ne portent pas le nom du fichier.
pub fn check_case(env: &Env, loaded: &Loaded) -> Vec<String> {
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
    one_line(&mut e, "title", &c.title);
    one_line(&mut e, "proves", &c.proves);
    let family_ok = one_of(&mut e, "family", &c.family, FAMILIES);
    let class_ok = one_of(&mut e, "class", &c.class, CLASSES);
    one_of(&mut e, "profile", &c.profile, PROFILES);
    let status_ok = one_of(&mut e, "status", &c.status, STATUSES);
    if let (true, true, Some(needed)) = (family_ok, class_ok, required_class(&c.family))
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
        (Some(r), true) => one_line(&mut e, "retired_reason", r),
        (Some(_), false) => e.push(
            "champ `retired_reason` présent alors que le cas n'est pas retiré : retirez-le".into(),
        ),
        (None, false) => {}
    }
    check_model(&mut e, env.root, &c.model, ready);
    if c.requires.is_empty() {
        e.push("champ `requires` vide : nommez au moins une capacité du moteur".into());
    }
    for r in c.requires.iter().filter(|r| !valid_capability(r)) {
        e.push(format!(
            "champ `requires` : « {r} » doit être en minuscules et tirets (ex. swe-2d)"
        ));
    }
    check_setup(&mut e, c, ready);
    refs::check_reference(&mut e, env, c, ready);
    metrics::check_metrics(&mut e, env.root, c, ready);
    family::check_family(&mut e, c, ready);
    check_verification(&mut e, c, ready);
    let dashes = loaded
        .text
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains('\u{2014}'));
    for (n, _) in dashes {
        e.push(format!(
            "ligne {} : remplacez le tiret cadratin par une virgule ou deux points",
            n + 1
        ));
    }
    if let Ok(value) = loaded.text.parse::<toml::Table>() {
        let mut found = Vec::new();
        dash_strings(&toml::Value::Table(value), "", &mut found);
        for field in found {
            e.push(format!(
                "champ `{field}` : tiret cadratin dans la valeur (écrit en clair ou en \\u2014), \
                 remplacez-le par une virgule ou deux points"
            ));
        }
    }
    e
}

/// Chemins des chaînes lues qui contiennent un tiret cadratin.
fn dash_strings(v: &toml::Value, at: &str, out: &mut Vec<String>) {
    match v {
        toml::Value::String(s) if s.contains('\u{2014}') => out.push(at.to_string()),
        toml::Value::Array(items) => items.iter().for_each(|i| dash_strings(i, at, out)),
        toml::Value::Table(t) => {
            for (k, item) in t {
                let path = if at.is_empty() {
                    k.clone()
                } else {
                    format!("{at}.{k}")
                };
                dash_strings(item, &path, out);
            }
        }
        _ => {}
    }
}

fn check_model(e: &mut Vec<String>, root: &Path, model: &str, ready: bool) {
    if let Some(msg) = path_problem(model) {
        e.push(format!("champ `model` : {msg}"));
        return;
    }
    if crate::output::is_generated(model) {
        e.push(format!("champ `model` : {model} est une sortie réécrite"));
        return;
    }
    let p = fsguard::probe(root, model);
    let bad = match p {
        Probe::File => false,
        Probe::Symlink(_) | Probe::NotRegular(_) => true,
        Probe::Missing(_) | Probe::Empty => ready,
    };
    if bad {
        e.push(format!(
            "champ `model` : {} ; un cas prêt exige sa fiche de modèle, non vide",
            fsguard::explain(model, &p)
        ));
    }
}

fn check_setup(e: &mut Vec<String>, c: &Case, ready: bool) {
    let empty = c.setup.as_ref().is_none_or(|s| s.is_empty());
    if ready && c.family != "exact-invariant" && empty {
        e.push(
            "table [setup] absente ou vide : un cas prêt hors exact-invariant donne ses \
             paramètres physiques et numériques"
                .into(),
        );
    }
    for (key, value) in c.setup.iter().flatten() {
        if !valid_setup_key(key) {
            e.push(format!(
                "`setup.{key}` : clé refusée (minuscule initiale, puis minuscules, chiffres et _)"
            ));
        }
        let ok = match value {
            toml::Value::Array(items) => !items.is_empty() && items.iter().all(scalar_ok),
            other => scalar_ok(other),
        };
        if !ok {
            e.push(format!(
                "`setup.{key}` : attendu un scalaire (texte non vide d'une ligne, entier, nombre fini, \
                 booléen) ou un tableau non vide de scalaires"
            ));
        }
    }
}

fn scalar_ok(v: &toml::Value) -> bool {
    match v {
        toml::Value::String(s) => !s.trim().is_empty() && !s.contains(['\n', '\r']),
        toml::Value::Float(f) => f.is_finite(),
        toml::Value::Integer(_) | toml::Value::Boolean(_) => true,
        _ => false,
    }
}

fn check_verification(e: &mut Vec<String>, c: &Case, ready: bool) {
    if ready && c.verification.is_none() {
        e.push("bloc [verification] absent : un cas prêt porte by, model, date et covers".into());
        return;
    }
    let v = c.verification.clone().unwrap_or_default();
    for (field, value) in [("by", &v.by), ("model", &v.model), ("date", &v.date)] {
        match value {
            Some(s) => one_line(e, &format!("verification.{field}"), s),
            None if ready => e.push(format!(
                "champ `verification.{field}` absent : un cas prêt le remplit"
            )),
            None => {}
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
    match &v.covers {
        None if ready => e.push(format!(
            "champ `verification.covers` absent : un cas prêt couvre {}",
            COVERS.join(", ")
        )),
        None => {}
        Some(list) => {
            if list.is_empty() {
                e.push("champ `verification.covers` vide : nommez ce qui a été vérifié".into());
            }
            for item in list {
                one_of(e, "verification.covers", item, COVERS);
            }
            let missing: Vec<&str> = COVERS
                .iter()
                .copied()
                .filter(|x| !list.iter().any(|i| i == x))
                .collect();
            if ready && !missing.is_empty() {
                e.push(format!(
                    "champ `verification.covers` : un cas prêt est vérifié sur les quatre points, \
                     il manque {}",
                    missing.join(", ")
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::parse_case;

    const DRAFT: &str = "schema = 1\nid = \"a01-essai\"\ntitle = \"T\"\nproves = \"P\"\n\
        family = \"exact-invariant\"\nclass = \"non-negotiable\"\nprofile = \"smoke\"\n\
        status = \"draft\"\nmodel = \"docs/absente.md\"\nrequires = [\"swe-2d\"]\n\
        [reference]\nkind = \"exact\"\n[[metric]]\nname = \"m\"\ndescription = \"d\"\n\
        unit = \"m\"\nkind = \"norm\"\nquantity = \"surface\"\nnorm = \"linf\"\n";

    fn errors(text: &str) -> Vec<String> {
        let root = Path::new("/nonexistent");
        let env = Env {
            root,
            manifest: None,
            bibliography: Err("absente".into()),
        };
        let case = parse_case(text).unwrap();
        let loaded = Loaded {
            dir_name: "a01-essai".into(),
            rel_path: String::new(),
            text: text.into(),
            case,
        };
        check_case(&env, &loaded)
    }

    #[test]
    fn un_brouillon_n_exige_ni_fiche_ni_verification() {
        assert_eq!(errors(DRAFT), Vec::<String>::new());
    }

    #[test]
    fn le_meme_cas_pret_est_refuse() {
        let found = errors(&DRAFT.replace("\"draft\"", "\"ready\""));
        assert!(
            found
                .iter()
                .any(|e| e.contains("docs/absente.md n'existe pas")),
            "{found:?}"
        );
        assert!(found.iter().any(|e| e.contains("[verification] absent")));
        assert!(found.iter().any(|e| e.contains("aucun seuil order1")));
    }

    #[test]
    fn le_tiret_cadratin_est_refuse_partout_avec_sa_ligne() {
        let found = errors(&format!("# commentaire \u{2014} interdit\n{DRAFT}"));
        assert!(
            found
                .iter()
                .any(|e| e.starts_with("ligne 1 : remplacez le tiret cadratin"))
        );
    }
}

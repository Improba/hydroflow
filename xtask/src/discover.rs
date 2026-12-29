//! Découverte des cas sous `validation/cases/<id>/case.toml`.
//!
//! Un défaut de structure (dossier des cas absent ou remplacé, lien symbolique, dossier
//! de cas sans `case.toml`) est une erreur fatale : il ne doit jamais passer pour un
//! corpus vide. Un `case.toml` présent mais mal écrit est seulement illisible.

use crate::model::{Case, parse_case};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Un cas lu sans erreur de syntaxe.
#[derive(Debug, Clone)]
pub struct Loaded {
    pub dir_name: String,
    /// Chemin du fichier depuis la racine du dépôt, avec des `/`.
    pub rel_path: String,
    /// Contenu brut du fichier, pour le verrou et les contrôles de texte.
    pub text: String,
    pub case: Case,
}

/// Un `case.toml` présent dont la syntaxe ou les champs ne se lisent pas.
#[derive(Debug, Clone)]
pub struct Unreadable {
    pub rel_path: String,
    pub message: String,
}

#[derive(Debug, Default)]
pub struct Discovery {
    pub cases: Vec<Loaded>,
    pub unreadable: Vec<Unreadable>,
}

/// Racine du dépôt et mode de contrôle.
#[derive(Debug, Clone)]
pub struct Root {
    pub path: PathBuf,
    /// Vrai dans un worktree git : les pièces d'un cas prêt doivent être suivies.
    pub git: bool,
}

fn has_markers(dir: &Path) -> bool {
    dir.join("docs/PRODUCT.md").is_file() && dir.join("validation").is_dir()
}

/// Racine : `git rev-parse --show-toplevel` dans un worktree, sinon `--root` explicite.
/// Elle doit porter `docs/PRODUCT.md` et `validation/`.
pub fn resolve_root(explicit: Option<&str>, no_git: bool) -> Result<Root, String> {
    let path = match explicit {
        Some(r) => PathBuf::from(r)
            .canonicalize()
            .map_err(|e| format!("--root {r} introuvable ({e})"))?,
        None if no_git => {
            return Err("--no-git exige --root <chemin> : nommez l'archive à contrôler".into());
        }
        None => {
            let here =
                std::env::current_dir().map_err(|e| format!("dossier courant illisible ({e})"))?;
            let top = crate::git::run(&here, &["rev-parse", "--show-toplevel"]).map_err(|e| {
                format!("{e} ; hors d'un worktree git, donnez --root <chemin> --no-git")
            })?;
            PathBuf::from(top.strip_suffix('\n').unwrap_or(&top))
        }
    };
    if !has_markers(&path) {
        return Err(format!(
            "{} n'est pas la racine du dépôt : elle doit contenir docs/PRODUCT.md et validation/",
            path.display()
        ));
    }
    let git = fs::symlink_metadata(path.join(".git")).is_ok();
    match (git, no_git) {
        (true, true) => Err(
            "--no-git refusé : la racine est un worktree git, ses pièces doivent être suivies"
                .into(),
        ),
        (false, false) => Err(format!(
            "{} n'a pas de .git : pour contrôler une archive, ajoutez --no-git",
            path.display()
        )),
        _ => Ok(Root { path, git }),
    }
}

/// Lit tous les cas, triés par identifiant puis par nom de dossier.
/// Rend la liste des défauts de structure en cas d'erreur fatale.
pub fn discover(root: &Path) -> Result<Discovery, Vec<String>> {
    let mut out = Discovery::default();
    let mut fatal = Vec::new();
    for rel in ["validation", "validation/cases"] {
        match fs::symlink_metadata(root.join(rel)) {
            Ok(m) if m.file_type().is_symlink() => fatal.push(format!(
                "{rel} est un lien symbolique : le corpus doit être un vrai dossier du dépôt"
            )),
            Ok(m) if !m.is_dir() => fatal.push(format!(
                "{rel} existe mais n'est pas un dossier : rétablissez le dossier des cas"
            )),
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::NotFound && rel == "validation/cases" => {
                return Ok(out);
            }
            Err(e) => fatal.push(format!("{rel} illisible ({e})")),
        }
    }
    if !fatal.is_empty() {
        return Err(fatal);
    }
    let entries = fs::read_dir(root.join("validation/cases"))
        .map_err(|e| vec![format!("validation/cases illisible ({e})")])?;
    let mut dirs = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| vec![format!("validation/cases illisible ({e})")])?;
        let name = entry.file_name().to_string_lossy().into_owned();
        match entry.file_type() {
            Ok(t) if t.is_symlink() => fatal.push(format!(
                "validation/cases/{name} est un lien symbolique (cassé ou non) : \
                 remplacez-le par un vrai dossier de cas"
            )),
            Ok(t) if t.is_dir() => dirs.push(name),
            _ => fatal.push(format!(
                "validation/cases/{name} n'est pas un dossier : validation/cases ne contient \
                 que des dossiers de cas, déplacez ce fichier"
            )),
        }
    }
    dirs.sort();
    for dir_name in dirs {
        let rel_path = format!("validation/cases/{dir_name}/case.toml");
        let file = root.join(&rel_path);
        let text = match fs::symlink_metadata(&file) {
            Ok(m) if m.is_file() => fs::read_to_string(&file).map_err(|e| e.to_string()),
            Ok(m) if m.file_type().is_symlink() => Err("lien symbolique refusé".to_string()),
            Ok(_) => Err("ce n'est pas un fichier régulier".to_string()),
            Err(_) => Err("fichier absent".to_string()),
        };
        match text {
            Err(why) => fatal.push(format!(
                "{rel_path} : {why} ; chaque dossier de validation/cases contient un vrai \
                 fichier case.toml, ajoutez-le ou retirez le dossier"
            )),
            Ok(text) => match parse_case(&text) {
                Ok(case) => out.cases.push(Loaded {
                    dir_name,
                    rel_path,
                    text,
                    case,
                }),
                Err(message) => out.unreadable.push(Unreadable { rel_path, message }),
            },
        }
    }
    if !fatal.is_empty() {
        return Err(fatal);
    }
    out.cases.sort_by(|a, b| {
        (a.case.id.as_str(), a.dir_name.as_str()).cmp(&(b.case.id.as_str(), b.dir_name.as_str()))
    });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/unit-tmp");
        let dir = base.join(format!("discover-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("validation")).unwrap();
        dir
    }

    #[test]
    fn sans_dossier_des_cas_la_liste_est_vide() {
        let dir = scratch("vide");
        let found = discover(&dir).unwrap();
        assert!(found.cases.is_empty() && found.unreadable.is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn un_fichier_a_la_place_du_dossier_est_fatal() {
        let dir = scratch("fichier");
        fs::write(dir.join("validation/cases"), "x").unwrap();
        let err = discover(&dir).unwrap_err();
        assert!(err[0].contains("n'est pas un dossier"), "{err:?}");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn un_dossier_sans_case_toml_est_fatal() {
        let dir = scratch("absent");
        fs::create_dir_all(dir.join("validation/cases/a01-vide")).unwrap();
        let err = discover(&dir).unwrap_err();
        assert!(err[0].contains("fichier absent"), "{err:?}");
        fs::remove_dir_all(dir).unwrap();
    }
}

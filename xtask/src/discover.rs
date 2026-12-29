//! Découverte des cas sous `validation/cases/<id>/case.toml`.

use crate::model::{Case, parse_case};
use std::fs;
use std::path::{Path, PathBuf};

/// Un cas lu sans erreur de syntaxe.
#[derive(Debug, Clone)]
pub struct Loaded {
    pub dir_name: String,
    /// Chemin du fichier depuis la racine du dépôt, avec des `/`.
    pub rel_path: String,
    pub case: Case,
}

/// Un dossier de cas dont le fichier manque ou ne se lit pas.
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

/// Remonte depuis le dossier courant jusqu'au premier dossier qui contient `validation/`.
pub fn find_root() -> Result<PathBuf, String> {
    let start = std::env::current_dir()
        .map_err(|e| format!("dossier courant illisible ({e}) : relancez depuis le dépôt"))?;
    start
        .ancestors()
        .find(|dir| dir.join("validation").is_dir())
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            "aucun dossier validation/ trouvé en remontant depuis le dossier courant : \
             lancez la commande depuis la racine du dépôt"
                .to_string()
        })
}

/// Lit tous les cas, triés par identifiant puis par nom de dossier.
pub fn discover(root: &Path) -> Result<Discovery, String> {
    let cases_dir = root.join("validation").join("cases");
    let mut out = Discovery::default();
    if !cases_dir.is_dir() {
        return Ok(out);
    }
    let entries = fs::read_dir(&cases_dir).map_err(|e| {
        format!("validation/cases illisible ({e}) : vérifiez les droits du dossier")
    })?;
    let mut dirs: Vec<String> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("validation/cases illisible ({e})"))?;
        if entry.path().is_dir() {
            dirs.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    dirs.sort();
    for dir_name in dirs {
        let rel_path = format!("validation/cases/{dir_name}/case.toml");
        let file = cases_dir.join(&dir_name).join("case.toml");
        let text = match fs::read_to_string(&file) {
            Ok(text) => text,
            Err(_) => {
                out.unreadable.push(Unreadable {
                    rel_path,
                    message: "fichier absent ou illisible : chaque dossier de validation/cases \
                              doit contenir un case.toml, ajoutez-le ou retirez le dossier"
                        .to_string(),
                });
                continue;
            }
        };
        match parse_case(&text) {
            Ok(case) => out.cases.push(Loaded {
                dir_name,
                rel_path,
                case,
            }),
            Err(message) => out.unreadable.push(Unreadable { rel_path, message }),
        }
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
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/unit-tmp");
        let dir = base.join(format!("discover-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("validation/cases")).unwrap();
        dir
    }

    #[test]
    fn sans_cas_la_liste_est_vide() {
        let dir = scratch("vide");
        let found = discover(&dir).unwrap();
        assert!(found.cases.is_empty() && found.unreadable.is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn un_dossier_sans_case_toml_est_signale() {
        let dir = scratch("absent");
        fs::create_dir_all(dir.join("validation/cases/a01-vide")).unwrap();
        let found = discover(&dir).unwrap();
        assert_eq!(found.unreadable.len(), 1);
        assert!(found.unreadable[0].message.contains("ajoutez-le"));
        fs::remove_dir_all(dir).unwrap();
    }
}

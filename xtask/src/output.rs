//! Lecture et écriture confinées des fichiers produits : matrice, verrou, rapports.
//!
//! Aucun élément du chemin ne peut être un lien symbolique ; la cible est un fichier
//! régulier ou absente. L'écriture passe par un fichier temporaire du même dossier,
//! puis un renommage, pour ne jamais laisser un fichier à moitié écrit.

use crate::fsguard::{self, Probe};
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

/// Vérifie que les dossiers de `rel` sont de vrais dossiers (ou absents) et que la cible
/// est un fichier régulier ou absente. Rend vrai si la cible existe.
fn guard(root: &Path, rel: &str) -> Result<bool, String> {
    match fsguard::probe(root, rel) {
        Probe::File | Probe::Empty => Ok(true),
        Probe::Missing(_) => Ok(false),
        p => Err(format!(
            "{} ; le fichier produit n'est ni lu ni écrit",
            fsguard::explain(rel, &p)
        )),
    }
}

/// Destinations remplacées par une commande de validation.
pub fn is_generated(rel: &str) -> bool {
    if [
        crate::lock::LOCK_PATH,
        crate::matrix::MATRIX_PATH,
        crate::execution::CONTROL_REPORT,
    ]
    .contains(&rel)
    {
        return true;
    }
    let Some(report) = rel.strip_prefix("validation/reports/") else {
        return false;
    };
    if let Some(partial) = report.strip_prefix("partial/") {
        return partial.ends_with(".json") && !partial.contains('/');
    }
    crate::model::PROFILES
        .iter()
        .any(|profile| report == format!("{profile}.json"))
}

/// Contenu d'un fichier produit, ou `None` s'il n'existe pas.
pub fn read(root: &Path, rel: &str) -> Result<Option<String>, String> {
    if !guard(root, rel)? {
        return Ok(None);
    }
    let bytes = fs::read(root.join(rel)).map_err(|e| format!("{rel} ne se lit pas ({e})"))?;
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| format!("{rel} n'est pas un texte UTF-8"))
}

/// Écrit un fichier produit par remplacement atomique, sous la racine.
pub fn write(root: &Path, rel: &str, text: &str) -> Result<(), String> {
    guard(root, rel)?;
    let full = root.join(rel);
    let dir = full
        .parent()
        .ok_or_else(|| format!("{rel} : chemin sans dossier"))?;
    fs::create_dir_all(dir).map_err(|e| format!("{rel} : dossier non créé ({e})"))?;
    guard(root, rel)?;
    let name = full
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = dir.join(format!(".{name}.tmp-{}", std::process::id()));
    let mut file =
        File::create_new(&tmp).map_err(|e| format!("{rel} : fichier temporaire non créé ({e})"))?;
    let result = file.write_all(text.as_bytes()).and_then(|_| {
        drop(file);
        fs::rename(&tmp, &full)
    });
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result.map_err(|e| format!("{rel} : écriture impossible ({e})"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;

    fn scratch(name: &str) -> PathBuf {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/unit-tmp");
        let dir = base.join(format!("output-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn fichier_temporaire_existant_non_ecrase() {
        let dir = scratch("temporaire");
        let temp = dir.join(format!(".report.json.tmp-{}", std::process::id()));
        fs::write(&temp, "témoin").unwrap();
        assert!(write(&dir, "report.json", "rapport").is_err());
        assert_eq!(fs::read_to_string(&temp).unwrap(), "témoin");
        assert!(!dir.join("report.json").exists());
    }

    #[test]
    fn ecrit_puis_relit_et_refuse_les_liens() {
        let dir = scratch("liens");
        write(&dir, "a/b/c.txt", "x").unwrap();
        assert_eq!(read(&dir, "a/b/c.txt").unwrap().as_deref(), Some("x"));
        assert_eq!(read(&dir, "a/absent.txt").unwrap(), None);
        symlink(dir.join("a/b/c.txt"), dir.join("a/lien.txt")).unwrap();
        assert!(
            write(&dir, "a/lien.txt", "y")
                .unwrap_err()
                .contains("lien symbolique")
        );
        assert!(read(&dir, "a/lien.txt").is_err());
        symlink(dir.join("a/b"), dir.join("d")).unwrap();
        assert!(write(&dir, "d/e.txt", "y").is_err());
        assert_eq!(fs::read_to_string(dir.join("a/b/c.txt")).unwrap(), "x");
        fs::remove_dir_all(dir).unwrap();
    }
}

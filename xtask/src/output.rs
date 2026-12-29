//! Lecture et écriture confinées des fichiers produits : matrice, verrou, rapports.
//!
//! Aucun élément du chemin ne peut être un lien symbolique ; la cible est un fichier
//! régulier ou absente. L'écriture passe par un fichier temporaire du même dossier,
//! puis un renommage, pour ne jamais laisser un fichier à moitié écrit.

use crate::fsguard::{self, Probe};
use std::fs;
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
    let result = fs::write(&tmp, text).and_then(|_| fs::rename(&tmp, &full));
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
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/unit-tmp");
        let dir = base.join(format!("output-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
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

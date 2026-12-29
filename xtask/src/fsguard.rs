//! Confinement des pièces de preuve sous la racine du dépôt.
//!
//! Chaque élément du chemin est examiné sans suivre les liens : un lien symbolique est
//! refusé où qu'il soit, et seul un fichier régulier est lu (jamais un tube ni un
//! périphérique). Le contrôle se fait sur les métadonnées, avant toute lecture.

use std::fs;
use std::path::Path;

/// Ce que l'on trouve au bout d'un chemin relatif à la racine.
#[derive(Debug, PartialEq)]
pub enum Probe {
    /// Un élément manque ; porte le préfixe absent.
    Missing(String),
    /// Un élément est un lien symbolique ; porte le préfixe fautif.
    Symlink(String),
    /// Un élément intermédiaire n'est pas un dossier, ou la fin n'est pas un fichier régulier.
    NotRegular(String),
    /// Fichier régulier vide.
    Empty,
    /// Fichier régulier non vide.
    File,
}

/// Examine `rel` (chemin déjà contrôlé : relatif, avec des `/`, sans `..`).
pub fn probe(root: &Path, rel: &str) -> Probe {
    let parts: Vec<&str> = rel.split('/').collect();
    let mut cur = root.to_path_buf();
    for (i, part) in parts.iter().enumerate() {
        cur.push(part);
        let shown = parts[..=i].join("/");
        let meta = match fs::symlink_metadata(&cur) {
            Ok(meta) => meta,
            Err(_) => return Probe::Missing(shown),
        };
        let last = i + 1 == parts.len();
        if meta.file_type().is_symlink() {
            return Probe::Symlink(shown);
        }
        if !last && !meta.is_dir() || last && !meta.is_file() {
            return Probe::NotRegular(shown);
        }
        if last {
            return if meta.len() == 0 {
                Probe::Empty
            } else {
                Probe::File
            };
        }
    }
    Probe::Missing(rel.to_string())
}

/// Message en français pour un résultat qui n'est pas `File`.
pub fn explain(rel: &str, p: &Probe) -> String {
    match p {
        Probe::Missing(at) if at == rel => format!("{rel} n'existe pas"),
        Probe::Missing(at) => format!("{rel} n'existe pas ({at} est absent)"),
        Probe::Symlink(at) => format!(
            "{at} est un lien symbolique : une pièce de preuve doit être un vrai fichier \
             sous la racine du dépôt, remplacez le lien par le fichier"
        ),
        Probe::NotRegular(at) => {
            format!("{at} n'est pas un fichier régulier (ni dossier attendu) : remplacez-le")
        }
        Probe::Empty => format!("{rel} est vide : une pièce de preuve a un contenu"),
        Probe::File => String::new(),
    }
}

/// Lit un fichier confiné, régulier et non vide, et vérifie qu'il reste sous la racine.
pub fn read_confined(root: &Path, rel: &str) -> Result<Vec<u8>, String> {
    let p = probe(root, rel);
    if p != Probe::File {
        return Err(explain(rel, &p));
    }
    let full = root.join(rel);
    let inside = match (full.canonicalize(), root.canonicalize()) {
        (Ok(f), Ok(r)) => f.starts_with(r),
        _ => false,
    };
    if !inside {
        return Err(format!("{rel} sort de la racine du dépôt une fois résolu"));
    }
    fs::read(&full).map_err(|e| format!("{rel} ne se lit pas ({e})"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn scratch(name: &str) -> PathBuf {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/unit-tmp");
        let dir = base.join(format!("fsguard-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("a")).unwrap();
        dir
    }

    #[test]
    fn distingue_les_cas() {
        let dir = scratch("cas");
        fs::write(dir.join("a/plein.txt"), "x").unwrap();
        fs::write(dir.join("a/vide.txt"), "").unwrap();
        std::os::unix::fs::symlink(dir.join("a/plein.txt"), dir.join("a/lien.txt")).unwrap();
        std::os::unix::fs::symlink(dir.join("a"), dir.join("b")).unwrap();
        assert_eq!(probe(&dir, "a/plein.txt"), Probe::File);
        assert_eq!(probe(&dir, "a/vide.txt"), Probe::Empty);
        assert_eq!(
            probe(&dir, "a/lien.txt"),
            Probe::Symlink("a/lien.txt".into())
        );
        assert_eq!(probe(&dir, "b/plein.txt"), Probe::Symlink("b".into()));
        assert_eq!(probe(&dir, "a"), Probe::NotRegular("a".into()));
        assert_eq!(probe(&dir, "c/d.txt"), Probe::Missing("c".into()));
        assert!(read_confined(&dir, "a/plein.txt").is_ok());
        assert!(read_confined(&dir, "b/plein.txt").is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}

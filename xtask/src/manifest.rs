//! Lecture de `data/manifest.toml` (format du lot R-C1) pour les références hors Git.
//!
//! Seuls `[[dataset]]`, son `id` et ses `file = [{ path, sha256, ... }]` sont lus ;
//! les autres champs appartiennent au lot des données et sont ignorés ici.
//! L'empreinte du fichier téléchargé est contrôlée par `scripts/fetch_data.sh --check`.

use crate::fields::valid_sha256;
use crate::fsguard;
use serde::Deserialize;
use std::path::Path;

pub const MANIFEST_PATH: &str = "data/manifest.toml";

#[derive(Debug, Deserialize)]
pub struct Manifest {
    #[serde(default)]
    schema_version: Option<i64>,
    #[serde(default)]
    dataset: Vec<Dataset>,
}

impl Manifest {
    /// Refuse une version de format inconnue et un identifiant de jeu en double.
    fn validate(self) -> Result<Manifest, String> {
        if self.schema_version != Some(1) {
            return Err("schema_version doit valoir 1".into());
        }
        let mut seen = std::collections::BTreeSet::new();
        for d in &self.dataset {
            if !seen.insert(d.id.as_str()) {
                return Err(format!("le jeu « {} » est décrit deux fois", d.id));
            }
            let mut paths = std::collections::BTreeSet::new();
            for f in &d.file {
                if !paths.insert(f.path.as_str()) {
                    return Err(format!(
                        "le chemin {} est décrit deux fois dans le jeu « {} »",
                        f.path, d.id
                    ));
                }
            }
        }
        Ok(self)
    }
}

#[derive(Debug, Deserialize)]
struct Dataset {
    id: String,
    #[serde(default)]
    file: Vec<DataFile>,
}

#[derive(Debug, Deserialize)]
struct DataFile {
    path: String,
    #[serde(default)]
    sha256: Option<String>,
}

/// `None` si le manifeste n'existe pas ; sinon le manifeste lu, ou l'erreur de lecture.
pub fn load(root: &Path) -> Option<Result<Manifest, String>> {
    if let fsguard::Probe::Missing(_) = fsguard::probe(root, MANIFEST_PATH) {
        return None;
    }
    Some(
        fsguard::read_confined(root, MANIFEST_PATH)
            .and_then(|b| String::from_utf8(b).map_err(|_| "texte non UTF-8".to_string()))
            .and_then(|t| toml::from_str::<Manifest>(&t).map_err(|e| e.message().to_string()))
            .and_then(Manifest::validate)
            .map_err(|e| format!("{MANIFEST_PATH} illisible ({e})")),
    )
}

/// Vérifie qu'un fichier `path` du jeu `dataset` figure au manifeste avec une empreinte
/// bien formée, et rend cette empreinte (elle entre au verrou des preuves).
pub fn lookup(
    manifest: Option<&Result<Manifest, String>>,
    dataset: &str,
    path: &str,
) -> Result<String, String> {
    let m = match manifest {
        None => {
            return Err(format!(
                "{MANIFEST_PATH} absent : un cas prêt ne peut citer le jeu « {dataset} » \
                 que s'il est décrit au manifeste"
            ));
        }
        Some(Err(e)) => return Err(e.clone()),
        Some(Ok(m)) => m,
    };
    let Some(set) = m.dataset.iter().find(|d| d.id == dataset) else {
        return Err(format!(
            "le jeu « {dataset} » ne figure pas dans {MANIFEST_PATH} : corrigez l'identifiant"
        ));
    };
    let Some(file) = set.file.iter().find(|f| f.path == path) else {
        return Err(format!(
            "le fichier {path} ne figure pas dans le jeu « {dataset} » de {MANIFEST_PATH}"
        ));
    };
    match file.sha256.as_deref() {
        Some(s) if valid_sha256(s) => Ok(s.to_string()),
        _ => Err(format!(
            "l'entrée {path} du jeu « {dataset} » n'a pas d'empreinte bien formée dans \
             {MANIFEST_PATH} ; l'empreinte du fichier lui-même est contrôlée par \
             scripts/fetch_data.sh --check, pas par xtask"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trouve_un_fichier_du_jeu() {
        let text = format!(
            "schema_version = 1\n[[dataset]]\nid = \"jeu\"\ntitle = \"t\"\n\
             file = [{{ path = \"a/b.tif\", bytes = 3, sha256 = \"{}\", url = \"u\" }}]\n",
            "a".repeat(64)
        );
        let m: Result<Manifest, String> = toml::from_str::<Manifest>(&text).unwrap().validate();
        assert_eq!(lookup(Some(&m), "jeu", "a/b.tif").unwrap(), "a".repeat(64));
        let double = format!("{text}[[dataset]]\nid = \"jeu\"\n");
        let err = toml::from_str::<Manifest>(&double)
            .unwrap()
            .validate()
            .unwrap_err();
        assert!(err.contains("décrit deux fois"), "{err}");
        let v2 = text.replace("schema_version = 1", "schema_version = 999");
        assert!(toml::from_str::<Manifest>(&v2).unwrap().validate().is_err());
        assert!(
            lookup(Some(&m), "autre", "a/b.tif")
                .unwrap_err()
                .contains("ne figure pas")
        );
        assert!(
            lookup(Some(&m), "jeu", "a/c.tif")
                .unwrap_err()
                .contains("ne figure pas")
        );
        assert!(
            lookup(None, "jeu", "a/b.tif")
                .unwrap_err()
                .contains("absent")
        );
    }
}

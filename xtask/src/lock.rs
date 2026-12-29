//! Verrou des preuves `validation/cases.lock`.
//!
//! Une ligne par fichier d'un cas prêt (son `case.toml` et ses fichiers de référence
//! suivis, et pour un fichier hors Git l'empreinte déclarée par `data/manifest.toml`
//! sous le chemin `manifest:<jeu>/<chemin>`), au format de `sha256sum` : empreinte,
//! deux espaces, chemin. Toute modification d'un cas prêt devient ainsi visible dans
//! la PR qui met à jour le verrou.

use crate::discover::Discovery;
use crate::fields::hex;
use crate::fsguard;
use crate::refs;
use crate::{manifest, output};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::Path;

pub const LOCK_PATH: &str = "validation/cases.lock";

const HEADER: &str = "# Verrou des preuves, généré par `xtask lock` : ne pas modifier à la main.\n\
# Une ligne par fichier d'un cas prêt : empreinte SHA-256, deux espaces, chemin depuis la racine.\n\
# Changer un cas prêt suit la règle de changement d'un seuil de docs/science/protocol.md.\n";

const RULE: &str = "un cas prêt (seuil, cible, grille, paramètre, référence) ne change qu'avec \
une justification écrite, l'accord du contradicteur et une PR distincte de celle qui fait \
passer le cas ; après accord, lancez `xtask lock` et joignez le verrou à la PR";

/// Texte attendu du verrou pour les cas prêts découverts.
pub fn render(root: &Path, found: &Discovery) -> String {
    let data = manifest::load(root);
    let mut lines = BTreeSet::new();
    for l in found.cases.iter().filter(|l| l.case.status == "ready") {
        lines.insert(format!(
            "{}  {}",
            hex(&Sha256::digest(l.text.as_bytes())),
            l.rel_path
        ));
        for path in refs::local_paths(&l.case) {
            if let Ok(bytes) = fsguard::read_confined(root, path) {
                lines.insert(format!("{}  {path}", hex(&Sha256::digest(&bytes))));
            }
        }
        for (set, path) in refs::manifest_entries(&l.case) {
            if let Ok(sha) = manifest::lookup(data.as_ref(), set, path) {
                lines.insert(format!("{sha}  manifest:{set}/{path}"));
            }
        }
    }
    let mut out = HEADER.to_string();
    for line in lines {
        out.push_str(&line);
        out.push('\n');
    }
    out
}

/// Écarts entre le verrou suivi et les cas prêts. Vide si tout concorde.
pub fn compare(root: &Path, found: &Discovery) -> Vec<String> {
    let expected = render(root, found);
    let current = match output::read(root, LOCK_PATH) {
        Ok(Some(text)) => text,
        Ok(None) => {
            return vec![format!(
                "{LOCK_PATH} absent : le dépôt suit toujours ce fichier, même sans cas prêt ; \
                 lancez `xtask lock` et ajoutez-le au commit ({RULE})"
            )];
        }
        Err(m) => return vec![format!("{LOCK_PATH} : {m}")],
    };
    if current == expected {
        return Vec::new();
    }
    let entries = |t: &str| -> BTreeSet<String> {
        t.lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .map(String::from)
            .collect()
    };
    let (want, have) = (entries(&expected), entries(&current));
    let mut out: Vec<String> = want
        .difference(&have)
        .map(|l| {
            let path = l.split_once("  ").map_or(l.as_str(), |p| p.1);
            format!("{LOCK_PATH} : {path} diffère du verrou ou n'y figure pas")
        })
        .collect();
    out.extend(have.difference(&want).map(|l| {
        let path = l.split_once("  ").map_or(l.as_str(), |p| p.1);
        format!("{LOCK_PATH} : {path} figure au verrou mais n'est plus prêt ou a changé")
    }));
    if out.is_empty() {
        out.push(format!("{LOCK_PATH} : en-tête ou ordre modifié à la main"));
    }
    out.push(format!("{LOCK_PATH} : rappel de la règle : {RULE}"));
    out
}

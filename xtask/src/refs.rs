//! Contrôle de la référence d'un cas : nature, source bibliographique, fichiers et empreintes.

use crate::check::Env;
use crate::fields::*;
use crate::fsguard::{self, Probe};
use crate::manifest;
use crate::model::{Case, REF_KINDS};
use sha2::{Digest, Sha256};
use std::path::Path;

pub const BIBLIOGRAPHY: &str = "docs/science/bibliography.md";

pub fn check_reference(e: &mut Vec<String>, env: &Env, c: &Case, ready: bool) {
    let r = &c.reference;
    one_of(e, "reference.kind", &r.kind, REF_KINDS);
    if let Some(note) = &r.note {
        one_line(e, "reference.note", note);
    }
    match &r.source {
        Some(s) if !valid_source_key(s) => e.push(format!(
            "champ `reference.source` : « {s} » n'est pas une clé bibliographique \
             (lettres, chiffres, _ . : -)"
        )),
        Some(s) if ready => match &env.bibliography {
            Err(m) => e.push(format!("champ `reference.source` : {m}")),
            Ok(text) if !has_entry(text, s) => e.push(format!(
                "champ `reference.source` : aucune entrée « #### `{s}` » ni ligne de tableau « | `{s}` | » dans \
                 {BIBLIOGRAPHY} ; ajoutez l'entrée ou corrigez la clé"
            )),
            Ok(_) => {}
        },
        None if ready && (r.kind != "exact" || c.family == "convergence-order") => e.push(format!(
            "champ `reference.source` absent : une référence {} prête pour la famille {} cite sa clé de {BIBLIOGRAPHY}",
            r.kind, c.family
        )),
        _ => {}
    }
    let exempt = r.kind == "exact" && c.family == "exact-invariant";
    if ready && r.files.is_empty() && !exempt {
        e.push(
            "champ `reference.files` vide : seule une référence exact de la famille \
             exact-invariant peut n'avoir aucun fichier"
                .into(),
        );
    }
    for (i, f) in r.files.iter().enumerate() {
        let at = format!("reference.files[{}]", i + 1);
        let Some(path) = &f.path else {
            e.push(format!(
                "`{at}.path` absent : chaque entrée donne path, avec sha256 pour un fichier \
                 suivi ou avec manifest pour un fichier hors Git"
            ));
            continue;
        };
        if let Some(msg) = path_problem(path) {
            e.push(format!("`{at}.path` : {msg}"));
            continue;
        }
        match &f.manifest {
            Some(set) => {
                if f.sha256.is_some() {
                    e.push(format!(
                        "`{at}` : retirez sha256, l'empreinte d'un fichier hors Git est dans {}",
                        manifest::MANIFEST_PATH
                    ));
                }
                if !valid_name(set) {
                    e.push(format!(
                        "`{at}.manifest` : « {set} » n'est pas un identifiant de jeu \
                         (minuscules, chiffres et tirets)"
                    ));
                } else if ready && let Err(m) = manifest::lookup(env.manifest.as_ref(), set, path) {
                    e.push(format!("`{at}` : {m}"));
                }
            }
            None => check_local(e, env.root, &at, path, f.sha256.as_deref(), ready),
        }
    }
}

fn check_local(
    e: &mut Vec<String>,
    root: &Path,
    at: &str,
    path: &str,
    sha: Option<&str>,
    ready: bool,
) {
    if crate::output::is_generated(path) {
        e.push(format!("`{at}.path` : {path} est une sortie réécrite ; archivez la référence sous validation/references/"));
        return;
    }
    if let Some(s) = sha
        && !valid_sha256(s)
    {
        e.push(format!("`{at}.sha256` : « {s} » refusée ({SHA_FORM})"));
        return;
    }
    if !ready {
        let p = fsguard::probe(root, path);
        if matches!(p, Probe::Symlink(_) | Probe::NotRegular(_)) {
            e.push(format!("`{at}.path` : {}", fsguard::explain(path, &p)));
        }
        return;
    }
    let Some(expected) = sha else {
        e.push(format!(
            "`{at}.sha256` absent : un cas prêt donne l'empreinte de {path} (sha256sum)"
        ));
        return;
    };
    match fsguard::read_confined(root, path) {
        Err(m) => e.push(format!("`{at}.path` : {m}")),
        Ok(bytes) => {
            let actual = hex(&Sha256::digest(&bytes));
            if actual != expected {
                e.push(format!(
                    "`{at}.sha256` : empreinte fausse pour {path} (attendue {expected}, \
                     calculée {actual}) ; le fichier a changé ou l'empreinte est mal recopiée"
                ));
            }
        }
    }
}

/// Vrai pour un titre d'entrée ou la première cellule d'un vrai tableau.
/// Les commentaires HTML et les blocs délimités de code ne sont pas des entrées.
pub fn has_entry(text: &str, key: &str) -> bool {
    let heading = format!("#### `{key}`");
    let cell = format!("`{key}`");
    let (mut comment, mut fence) = (false, None);
    let (mut header, mut table) = (None, None);
    for line in text.lines() {
        let line = line.trim_end();
        let marker = line.trim_start_matches(' ');
        let indent = line.len() - marker.len();
        if !comment && indent <= 3 {
            let first = marker.chars().next();
            if let Some(ch @ ('`' | '~')) = first {
                let count = marker.chars().take_while(|c| *c == ch).count();
                if let Some((opening, length)) = fence {
                    if ch == opening && count >= length && marker[count..].trim().is_empty() {
                        fence = None;
                        continue;
                    }
                } else if count >= 3 {
                    fence = Some((ch, count));
                    header = None;
                    table = None;
                    continue;
                }
            }
        }
        if fence.is_some() {
            continue;
        }

        // Les entrées canoniques occupent une ligne à elles seules, hors commentaires.
        if comment || line.contains("<!--") {
            let mut rest = line;
            loop {
                let token = if comment { "-->" } else { "<!--" };
                let Some((_, tail)) = rest.split_once(token) else {
                    break;
                };
                comment = !comment;
                rest = tail;
            }
            header = None;
            table = None;
            continue;
        }
        if line == heading {
            return true;
        }
        let Some(row) = table_cells(line) else {
            header = None;
            table = None;
            continue;
        };
        if table == Some(row.len()) && row[0] == cell {
            return true;
        }
        if table != Some(row.len()) {
            table = None;
        }
        if header == Some(row.len())
            && row.iter().all(|c| {
                let bars = c.trim_start_matches(':').trim_end_matches(':');
                !bars.is_empty() && bars.bytes().all(|b| b == b'-')
            })
        {
            table = header.take();
        } else {
            header = Some(row.len());
        }
    }
    false
}

fn table_cells(line: &str) -> Option<Vec<&str>> {
    let row = line.strip_prefix('|')?.strip_suffix('|')?;
    // Les barres échappées font partie d'une cellule et non de sa structure.
    let mut slash = false;
    let mut cells = Vec::new();
    let mut start = 0;
    for (i, ch) in row.char_indices() {
        if ch == '|' && !slash {
            cells.push(row[start..i].trim());
            start = i + 1;
        }
        slash = ch == '\\' && !slash;
    }
    cells.push(row[start..].trim());
    Some(cells)
}

/// Entrées hors Git d'un cas : (identifiant du jeu, chemin dans le jeu).
pub fn manifest_entries(c: &Case) -> Vec<(&str, &str)> {
    c.reference
        .files
        .iter()
        .filter_map(|f| Some((f.manifest.as_deref()?, f.path.as_deref()?)))
        .collect()
}

/// Chemins cités par `reference.files`, fichiers suivis ou hors Git.
pub fn file_paths(c: &Case) -> Vec<&str> {
    c.reference
        .files
        .iter()
        .filter_map(|f| f.path.as_deref())
        .collect()
}

/// Chemins des fichiers de référence suivis par Git (sans `manifest`).
pub fn local_paths(c: &Case) -> Vec<&str> {
    c.reference
        .files
        .iter()
        .filter(|f| f.manifest.is_none())
        .filter_map(|f| f.path.as_deref())
        .filter(|p| path_problem(p).is_none())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::has_entry;

    #[test]
    fn entree_titree_ou_premiere_cellule_seulement() {
        assert!(has_entry("#### `cle`\n", "cle"));
        assert!(has_entry(
            "| Clé | Titre |\n|---|---|\n| `cle` | Article |\n",
            "cle"
        ));
        assert!(!has_entry("<!-- `cle` -->\nVoir `cle`.\n", "cle"));
        assert!(!has_entry("| Article | `cle` |\n", "cle"));
        assert!(!has_entry("### `cle`\n", "cle"));
        assert!(!has_entry("<!--\n#### `cle`\n-->\n", "cle"));
        assert!(!has_entry(
            "```md\n| Clé | Titre |\n|---|---|\n| `cle` | Article |\n```\n",
            "cle"
        ));
        assert!(!has_entry("~~~md\n#### `cle`\n~~~\n", "cle"));
        assert!(!has_entry("| `cle` |\n", "cle"));
    }
}

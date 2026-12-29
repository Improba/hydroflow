//! Génération de la matrice `docs/science/validation.md`.
//!
//! Sortie déterministe : cas triés par identifiant, aucune date ni chemin absolu.

use crate::discover::Loaded;
use crate::model::{Case, PROFILES};

pub const MATRIX_PATH: &str = "docs/science/validation.md";

/// Rend le texte complet de la matrice.
pub fn render(cases: &[Loaded]) -> String {
    let mut out = String::new();
    out.push_str("# Matrice de validation\n\n");
    out.push_str(
        "> Fichier généré, ne pas modifier à la main. Pour le régénérer, lancer \
         `cargo run --locked --offline --manifest-path xtask/Cargo.toml -- matrix` \
         depuis la racine du dépôt. Le contrôle `xtask matrix --check` échoue si ce \
         fichier n'est pas à jour.\n\n",
    );
    out.push_str(
        "Chaque cas est rangé sous son profil minimal : il tourne dans ce profil et dans \
         tous les profils suivants de la liste smoke, rapide, standard, etendu, campagne. \
         Les règles du format et des seuils sont dans [le protocole](protocol.md).\n",
    );
    let active: Vec<&Case> = cases
        .iter()
        .map(|l| &l.case)
        .filter(|c| c.status != "retired")
        .collect();
    for profile in PROFILES {
        out.push_str(&format!("\n## Profil `{profile}`\n\n"));
        let rows: Vec<&&Case> = active.iter().filter(|c| c.profile == *profile).collect();
        if rows.is_empty() {
            out.push_str("Aucun cas.\n");
            continue;
        }
        out.push_str(
            "| Identifiant | Titre | Ce que le cas prouve | Famille | Classe | Référence \
             | Métriques et seuils `order1` | État | Dernier verdict |\n",
        );
        out.push_str("|---|---|---|---|---|---|---|---|---|\n");
        for c in rows {
            out.push_str(&row(c));
        }
    }
    let others: Vec<&&Case> = active
        .iter()
        .filter(|c| !PROFILES.contains(&c.profile.as_str()))
        .collect();
    if !others.is_empty() {
        out.push_str("\n## Profil inconnu\n\nCes cas sont refusés par `xtask check` :\n\n");
        for c in others {
            out.push_str(&format!(
                "- `{}` : profil « {} ».\n",
                c.id,
                cell(&c.profile)
            ));
        }
    }
    out.push_str("\n## Cas retirés\n\n");
    let retired: Vec<&Case> = cases
        .iter()
        .map(|l| &l.case)
        .filter(|c| c.status == "retired")
        .collect();
    if retired.is_empty() {
        out.push_str("Aucun cas retiré.\n");
    }
    for c in retired {
        let reason = c.retired_reason.as_deref().unwrap_or("raison absente");
        out.push_str(&format!(
            "- `{}`, {} : {}\n",
            c.id,
            cell(&c.title),
            cell(reason)
        ));
    }
    out
}

fn row(c: &Case) -> String {
    let reference = match &c.reference.source {
        Some(s) => format!("{}, `{}`", c.reference.kind, s),
        None => c.reference.kind.clone(),
    };
    let state = match c.status.as_str() {
        "ready" => "prêt",
        "draft" => "brouillon",
        other => other,
    };
    format!(
        "| `{}` | {} | {} | {} | {} | {} | {} | {} | en attente du moteur |\n",
        c.id,
        cell(&c.title),
        cell(&c.proves),
        c.family,
        c.class,
        reference,
        metrics(c),
        state
    )
}

fn metrics(c: &Case) -> String {
    let parts: Vec<String> = c
        .metric
        .iter()
        .map(|m| {
            let thresholds: Vec<String> = m
                .threshold
                .iter()
                .filter(|t| t.config == "order1" && c.status == "ready")
                .map(|t| format!("{} {:?} ({})", t.kind, t.value, t.basis))
                .collect();
            let shown = if thresholds.is_empty() {
                "à fixer".to_string()
            } else {
                thresholds.join(", ")
            };
            format!("`{}` [{}] : {}", cell(&m.name), cell(&m.unit), shown)
        })
        .collect();
    if parts.is_empty() {
        "aucune".to_string()
    } else {
        parts.join("<br>")
    }
}

/// Rend un texte littéral dans une cellule de tableau Markdown : une seule ligne,
/// sans balisage Markdown ou HTML actif ni lien automatique.
fn cell(s: &str) -> String {
    let text = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut escaped = String::new();
    let autolink = text.contains("://") || text.contains("www.") || text.contains('@');
    for ch in text.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '\\' | '|' => {
                escaped.push('\\');
                escaped.push(ch);
            }
            ':' | '.' | '@' if autolink => {
                use std::fmt::Write;
                write!(escaped, "&#{};", ch as u32).unwrap();
            }
            '[' | ']' | '(' | ')' | '!' | '_' | '*' | '`' | '~' => {
                use std::fmt::Write;
                write!(escaped, "&#{};", ch as u32).unwrap();
            }
            _ => escaped.push(ch),
        }
    }
    escaped
}

/// Nombre de barres verticales non échappées d'une ligne de tableau.
#[cfg(test)]
fn columns(line: &str) -> usize {
    let (mut count, mut backslashes) = (0, 0);
    for ch in line.chars() {
        if ch == '\\' {
            backslashes += 1;
            continue;
        }
        if ch == '|' && backslashes % 2 == 0 {
            count += 1;
        }
        backslashes = 0;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::parse_case;

    fn loaded(text: &str) -> Loaded {
        let case = parse_case(text).unwrap();
        Loaded {
            dir_name: case.id.clone(),
            rel_path: String::new(),
            text: text.to_string(),
            case,
        }
    }

    const CASE: &str = r#"
schema = 1
id = "a01-essai"
title = "Titre | avec barre \\\\| <!-- & -->"
proves = "Une preuve."
family = "exact-invariant"
class = "non-negotiable"
profile = "rapide"
status = "draft"
model = "docs/m.md"
requires = ["swe-2d"]
[reference]
kind = "exact"
[[metric]]
name = "ecart"
description = "d"
unit = "m"
kind = "norm"
quantity = "surface"
norm = "linf"
[[metric.threshold]]
config = "order1"
kind = "max"
value = 1e-12
justification = "j"
basis = "floating-point"
"#;

    #[test]
    fn un_brouillon_affiche_a_fixer_meme_avec_un_seuil() {
        let text = render(&[loaded(CASE)]);
        assert!(text.contains("`ecart` [m] : à fixer"), "{text}");
        assert!(text.contains("Titre \\| avec barre"));
        assert!(
            text.contains("&lt;&#33;-- &amp; --&gt;") && !text.contains("<!--"),
            "{text}"
        );
        assert!(text.contains("## Profil `smoke`\n\nAucun cas."));
    }

    #[test]
    fn un_cas_pret_affiche_son_seuil_order1() {
        let text = render(&[loaded(&CASE.replace("\"draft\"", "\"ready\""))]);
        assert!(text.contains("max 1e-12 (floating-point)"), "{text}");
    }

    #[test]
    fn un_cas_retire_va_dans_la_liste_des_retraits() {
        let retired = CASE.replace(
            "status = \"draft\"",
            "status = \"retired\"\nretired_reason = \"Obsolète.\"",
        );
        let text = render(&[loaded(&retired)]);
        assert!(
            text.contains(
                "- `a01-essai`, Titre \\| avec barre \\\\\\\\\\| &lt;&#33;-- &amp; --&gt; : Obsolète."
            ),
            "{text}"
        );
        assert!(!text.contains("| `a01-essai` |"));
    }

    #[test]
    fn chaque_ligne_du_tableau_a_autant_de_colonnes_que_l_en_tete() {
        let text = render(&[loaded(&CASE.replace("\"draft\"", "\"ready\""))]);
        let rows: Vec<&str> = text.lines().filter(|l| l.starts_with('|')).collect();
        assert_eq!(rows.len(), 3, "{text}");
        for row in &rows {
            assert_eq!(columns(row), columns(rows[0]), "{row}");
        }
    }

    #[test]
    fn le_texte_libre_ne_produit_pas_de_liens_ni_d_images() {
        let text = cell("![titre](image.png) et [lien](https://example.invalid)");
        assert_eq!(
            text,
            "&#33;&#91;titre&#93;&#40;image&#46;png&#41; et &#91;lien&#93;&#40;https&#58;//example&#46;invalid&#41;"
        );
    }

    #[test]
    fn le_rendu_est_stable() {
        assert_eq!(render(&[loaded(CASE)]), render(&[loaded(CASE)]));
    }
}

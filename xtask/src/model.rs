//! Types d'un cas de validation et lecture de `case.toml`.
//!
//! Les énumérations sont lues comme des chaînes puis contrôlées par `check.rs`,
//! pour que chaque refus porte un message en français. Les champs inconnus sont
//! refusés dès la lecture.

use serde::Deserialize;

pub const FAMILIES: &[&str] = &[
    "exact-invariant",
    "convergence-order",
    "error-level",
    "measurement",
    "intercode-envelope",
    "regression",
];
pub const CLASSES: &[&str] = &["non-negotiable", "pre-registered"];
/// Ordre des profils : un cas tourne dans son profil minimal et dans tous les suivants.
pub const PROFILES: &[&str] = &["smoke", "rapide", "standard", "etendu", "campagne"];
pub const STATUSES: &[&str] = &["draft", "ready", "retired"];
pub const REF_KINDS: &[&str] = &[
    "exact",
    "analytic",
    "oracle",
    "third-party",
    "measurement",
    "engine-archive",
];
pub const CONFIGS: &[&str] = &["order1", "order2"];
pub const THRESHOLD_KINDS: &[&str] = &["max", "min"];
pub const BASES: &[&str] = &[
    "floating-point",
    "theory",
    "oracle",
    "third-party",
    "measurement-uncertainty",
    "intercode-spread",
    "engine-archive",
];
pub const METRIC_KINDS: &[&str] = &["norm", "order", "scalar", "probe", "envelope"];
pub const QUANTITIES: &[&str] = &[
    "depth",
    "surface",
    "discharge",
    "discharge-x",
    "discharge-y",
    "velocity",
    "time",
];
pub const NORMS: &[&str] = &["l1", "l2", "linf"];
pub const COVERS: &[&str] = &["format", "reference", "thresholds", "parameters"];

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub schema: i64,
    pub id: String,
    pub title: String,
    pub proves: String,
    pub family: String,
    pub class: String,
    pub profile: String,
    pub status: String,
    pub model: String,
    pub requires: Vec<String>,
    #[serde(default)]
    pub retired_reason: Option<String>,
    /// Paramètres physiques et numériques : scalaires ou tableaux de scalaires.
    #[serde(default)]
    pub setup: Option<toml::Table>,
    pub reference: Reference,
    #[serde(default)]
    pub metric: Vec<Metric>,
    #[serde(default)]
    pub verification: Option<Verification>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub kind: String,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub files: Vec<FileEntry>,
}

/// `{ path, sha256 }` pour un fichier suivi par Git ; `{ manifest, path }` pour un
/// fichier d'un jeu décrit dans `data/manifest.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileEntry {
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub sha256: Option<String>,
    #[serde(default)]
    pub manifest: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metric {
    pub name: String,
    pub description: String,
    pub unit: String,
    pub kind: String,
    #[serde(default)]
    pub quantity: Option<String>,
    #[serde(default)]
    pub norm: Option<String>,
    #[serde(default)]
    pub grids: Option<Vec<i64>>,
    #[serde(default)]
    pub observable: Option<String>,
    #[serde(default)]
    pub target: Option<f64>,
    #[serde(default)]
    pub probe: Option<String>,
    #[serde(default)]
    pub file: Option<String>,
    #[serde(default)]
    pub column: Option<String>,
    #[serde(default)]
    pub uncertainty: Option<f64>,
    #[serde(default)]
    pub lower: Option<String>,
    #[serde(default)]
    pub upper: Option<String>,
    #[serde(default)]
    pub threshold: Vec<Threshold>,
}

impl Metric {
    /// Noms des champs propres à un type de métrique qui sont présents.
    pub fn kind_fields(&self) -> Vec<&'static str> {
        let flags = [
            ("quantity", self.quantity.is_some()),
            ("norm", self.norm.is_some()),
            ("grids", self.grids.is_some()),
            ("observable", self.observable.is_some()),
            ("target", self.target.is_some()),
            ("probe", self.probe.is_some()),
            ("file", self.file.is_some()),
            ("column", self.column.is_some()),
            ("uncertainty", self.uncertainty.is_some()),
            ("lower", self.lower.is_some()),
            ("upper", self.upper.is_some()),
        ];
        flags.iter().filter(|f| f.1).map(|f| f.0).collect()
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Threshold {
    pub config: String,
    pub kind: String,
    pub value: f64,
    pub justification: String,
    pub basis: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Verification {
    #[serde(default)]
    pub by: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default)]
    pub covers: Option<Vec<String>>,
}

/// Lit un `case.toml`. L'erreur rendue est en français et donne la ligne fautive.
pub fn parse_case(text: &str) -> Result<Case, String> {
    toml::from_str::<Case>(text).map_err(|e| {
        let line = e
            .span()
            .map(|s| text[..s.start.min(text.len())].matches('\n').count() + 1);
        let what = translate(e.message());
        match line {
            Some(n) => format!("ligne {n} : {what}"),
            None => what,
        }
    })
}

/// Traduit les messages courants de serde et toml en consignes en français.
fn translate(message: &str) -> String {
    let first = message.lines().next().unwrap_or(message).trim();
    if let Some(rest) = first.strip_prefix("unknown field ") {
        let name = rest.split(',').next().unwrap_or(rest);
        return format!(
            "champ inconnu {name} : corrigez la faute de frappe ou retirez ce champ \
             (les champs permis sont décrits dans docs/science/protocol.md)"
        );
    }
    if let Some(name) = first.strip_prefix("missing field ") {
        return format!("champ obligatoire {name} absent : ajoutez-le");
    }
    if let Some(rest) = first.strip_prefix("invalid type: ") {
        return format!("type de valeur invalide ({rest}) : corrigez la valeur");
    }
    format!("syntaxe TOML invalide ({first}) : corrigez le fichier")
}

/// Rang d'un profil dans l'ordre de `PROFILES`, ou `None` s'il est inconnu.
pub fn profile_rank(profile: &str) -> Option<usize> {
    PROFILES.iter().position(|p| *p == profile)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r#"
schema = 1
id = "a01-essai"
title = "Essai"
proves = "Rien."
family = "exact-invariant"
class = "non-negotiable"
profile = "smoke"
status = "draft"
model = "docs/m.md"
requires = ["swe-2d"]
[reference]
kind = "exact"
[[metric]]
name = "m"
description = "d"
unit = "m"
kind = "norm"
quantity = "surface"
norm = "linf"
"#;

    #[test]
    fn lit_un_cas_minimal() {
        let case = parse_case(MINIMAL).expect("cas lisible");
        assert_eq!(case.id, "a01-essai");
        assert!(case.verification.is_none() && case.setup.is_none());
        assert_eq!(case.metric[0].kind_fields(), vec!["quantity", "norm"]);
    }

    #[test]
    fn lit_une_table_setup() {
        let text = MINIMAL.replace("[reference]", "[setup]\ncells = [100, 200]\n[reference]");
        let case = parse_case(&text).expect("cas lisible");
        assert_eq!(case.setup.unwrap().len(), 1);
    }

    #[test]
    fn refuse_un_champ_inconnu_avec_la_ligne() {
        let text = MINIMAL.replace("status = \"draft\"", "status = \"draft\"\nstatut = \"x\"");
        let err = parse_case(&text).unwrap_err();
        assert!(err.contains("champ inconnu `statut`"), "{err}");
        assert!(err.starts_with("ligne 10"), "{err}");
    }

    #[test]
    fn signale_un_champ_obligatoire_absent() {
        let err = parse_case(&MINIMAL.replace("title = \"Essai\"\n", "")).unwrap_err();
        assert!(err.contains("champ obligatoire `title` absent"), "{err}");
    }

    #[test]
    fn ordonne_les_profils() {
        assert!(profile_rank("smoke") < profile_rank("campagne"));
        assert_eq!(profile_rank("logiciel"), None);
    }
}

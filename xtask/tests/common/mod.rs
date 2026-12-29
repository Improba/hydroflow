//! Dépôts jetables pour les tests d'intégration, créés sous le dossier temporaire de cargo.

#![allow(dead_code)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Empreinte SHA-256 de `REF_CONTENT`.
pub const REF_SHA: &str = "4151674fad2310eaff3e54db63b6ee84a6c96a68dd46c0f8df5df620d57f899a";
pub const REF_CONTENT: &str = "reference\n";
pub const READY_ID: &str = "t01-cas-pret";

/// Cas complet au statut `ready`, qui passe `check`. Les tests en retirent ou altèrent une ligne.
pub const READY: &str = r#"schema = 1
id = "t01-cas-pret"
title = "Cas prêt"
proves = "Un cas complet passe le contrôle."
family = "error-level"
class = "pre-registered"
profile = "smoke"
status = "ready"
model = "docs/science/models/m.md"
requires = ["swe-2d"]

[reference]
kind = "analytic"
source = "cle2013"
files = [
  { path = "validation/references/ref.txt", sha256 = "4151674fad2310eaff3e54db63b6ee84a6c96a68dd46c0f8df5df620d57f899a" },
]

[[metric]]
name = "l1-height"
description = "Erreur L1 sur la hauteur."
unit = "m"

[[metric.threshold]]
config = "order1"
kind = "max"
value = 0.5
justification = "Valeur de test."
basis = "oracle"

[verification]
by = "test"
model = "aucun"
date = "2026-12-29"
scope = "test"
"#;

pub struct Repo {
    pub dir: PathBuf,
}

pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Repo {
    /// Dépôt vide avec la fiche de modèle et le fichier de référence du cas `READY`.
    pub fn new() -> Repo {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("repo-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("validation/cases")).unwrap();
        let repo = Repo { dir };
        repo.write("docs/science/models/m.md", "# Fiche\n");
        repo.write("validation/references/ref.txt", REF_CONTENT);
        repo
    }

    pub fn write(&self, rel: &str, content: &str) {
        let path = self.dir.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    pub fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.dir.join(rel)).unwrap()
    }

    pub fn case(&self, id: &str, text: &str) {
        self.write(&format!("validation/cases/{id}/case.toml"), text);
    }

    pub fn run(&self, args: &[&str]) -> Run {
        let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(args)
            .current_dir(&self.dir)
            .output()
            .expect("lancement de xtask");
        Run {
            code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// Remplace `from` par `to` dans `text`, en exigeant que `from` y figure.
pub fn edit(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "motif absent du cas de base : {from}");
    text.replacen(from, to, 1)
}

/// Écrit `text` comme cas `READY_ID`, lance `check`, exige un refus contenant `fragment`.
pub fn assert_refused(text: &str, fragment: &str) {
    let repo = Repo::new();
    repo.case(READY_ID, text);
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 1, "check aurait dû échouer\n{}", run.stderr);
    assert!(
        run.stderr.contains(fragment),
        "message attendu : {fragment}\nobtenu :\n{}",
        run.stderr
    );
    assert!(
        run.stderr.contains("validation/cases/"),
        "le fichier fautif doit être nommé"
    );
}

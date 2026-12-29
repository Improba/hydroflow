//! Dépôts jetables pour les tests d'intégration, créés sous le dossier temporaire de cargo.

#![allow(dead_code, unused_macros)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Empreinte SHA-256 de `REF_CONTENT`.
pub const REF_SHA: &str = "4151674fad2310eaff3e54db63b6ee84a6c96a68dd46c0f8df5df620d57f899a";
pub const REF_CONTENT: &str = "reference\n";
pub const READY_ID: &str = "t01-cas-pret";
pub const FILE: &str = "{ path = \"validation/references/ref.txt\", sha256 = \"4151674fad2310eaff3e54db63b6ee84a6c96a68dd46c0f8df5df620d57f899a\" }";

/// Cas complet au statut `ready`, qui passe `check` une fois verrouillé. Les tests en
/// retirent ou altèrent une ligne.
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

[setup]
final_time_s = 6.0
cells = [100, 200]

[reference]
kind = "analytic"
source = "cle2013"
files = [
  { path = "validation/references/ref.txt", sha256 = "4151674fad2310eaff3e54db63b6ee84a6c96a68dd46c0f8df5df620d57f899a" },
]

[[metric]]
name = "l1-depth"
description = "Erreur L1 sur la hauteur."
unit = "m"
kind = "norm"
quantity = "depth"
norm = "l1"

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
covers = ["format", "reference", "thresholds", "parameters"]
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
    /// Worktree git jetable avec ce dont le cas `READY` a besoin (référence, fiche,
    /// bibliographie) et le verrou vide, le tout suivi par git.
    pub fn new() -> Repo {
        let repo = Repo::plain();
        repo.git(&["init", "-q"]);
        let lock = repo.run(&["lock"]);
        assert_eq!(lock.code, 0, "verrou vide\n{}", lock.stderr);
        repo.add_all();
        repo
    }

    /// Même dossier, sans git : il se contrôle avec `--root <chemin> --no-git`.
    pub fn plain() -> Repo {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("repo-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("validation/cases")).unwrap();
        let repo = Repo { dir };
        repo.write("docs/PRODUCT.md", "# Produit\n");
        repo.write("docs/science/models/m.md", "# Fiche\n");
        repo.write(
            "docs/science/bibliography.md",
            "# Bibliographie\n\n#### `cle2013`\n\nArticle de test.\n",
        );
        repo.write("validation/references/ref.txt", REF_CONTENT);
        repo
    }

    /// Dépôt avec le cas `READY` verrouillé.
    pub fn ready() -> Repo {
        let repo = Repo::new();
        repo.case(READY_ID, READY);
        repo.add_all();
        let run = repo.run(&["lock"]);
        assert_eq!(run.code, 0, "lock du cas de base\n{}", run.stderr);
        repo.add_all();
        repo
    }

    /// Lance git dans le dépôt et exige un succès ; rend la sortie standard.
    pub fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .args([
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@example.invalid",
            ])
            .args(args)
            .current_dir(&self.dir)
            .output()
            .expect("git");
        assert!(
            out.status.success(),
            "git {args:?} : {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// Ajoute tout le dossier à l'index git.
    pub fn add_all(&self) {
        self.git(&["add", "-A"]);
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
        self.run_in(&self.dir.clone(), args)
    }

    pub fn run_in(&self, cwd: &PathBuf, args: &[&str]) -> Run {
        let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(args)
            .current_dir(cwd)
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

/// Lance `check` sur `repo`, exige le code 1 et un message contenant `fragment`.
pub fn assert_check_refuses(repo: &Repo, fragment: &str) {
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 1, "check aurait dû échouer\n{}", run.stderr);
    assert!(
        run.stderr.contains(fragment),
        "message attendu : {fragment}\nobtenu :\n{}",
        run.stderr
    );
}

/// Part du cas `READY` verrouillé, le remplace par `text` et exige un refus contenant
/// `fragment` qui nomme le fichier fautif.
pub fn assert_refused(text: &str, fragment: &str) {
    let repo = Repo::ready();
    repo.case(READY_ID, text);
    assert_check_refuses(&repo, fragment);
    assert!(
        repo.run(&["check"]).stderr.contains("validation/cases/"),
        "le fichier fautif doit être nommé"
    );
}

/// Part du cas `READY` verrouillé, le remplace par `text`, reverrouille et exige un succès.
pub fn assert_accepted(text: &str) {
    let repo = Repo::ready();
    repo.case(READY_ID, text);
    repo.add_all();
    let lock = repo.run(&["lock"]);
    assert_eq!(lock.code, 0, "lock\n{}", lock.stderr);
    repo.add_all();
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 0, "check\n{}", run.stderr);
}

/// `refuse!(nom, motif => remplacement, fragment)` : test qui part de `READY`.
macro_rules! refuse {
    ($name:ident, $from:expr => $to:expr, $fragment:expr) => {
        #[test]
        fn $name() {
            assert_refused(&edit(READY, $from, $to), $fragment);
        }
    };
}

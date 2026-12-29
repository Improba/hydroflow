//! Seconde relecture : pièces suivies par git (N1), racine (N2), références hors Git
//! au verrou (N3), sorties confinées (N4) et état de l'arbre dans le rapport (N9).

#[macro_use]
mod common;
use common::*;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

// N1. Pièces d'un cas prêt suivies par git.

fn untrack(repo: &Repo, rel: &str) {
    repo.git(&["rm", "-q", "--cached", rel]);
}

#[test]
fn fiche_de_modele_non_suivie_refusee() {
    let repo = Repo::ready();
    untrack(&repo, "docs/science/models/m.md");
    assert_check_refuses(&repo, "docs/science/models/m.md n'est pas suivi par git");
}

#[test]
fn reference_non_suivie_refusee() {
    let repo = Repo::ready();
    untrack(&repo, "validation/references/ref.txt");
    assert_check_refuses(
        &repo,
        "validation/references/ref.txt n'est pas suivi par git",
    );
    assert_eq!(repo.run(&["run", "smoke"]).code, 1, "run refuse aussi");
}

#[test]
fn case_toml_bibliographie_et_verrou_non_suivis_refuses() {
    let repo = Repo::ready();
    for rel in [
        "validation/cases/t01-cas-pret/case.toml",
        "docs/science/bibliography.md",
        "validation/cases.lock",
    ] {
        untrack(&repo, rel);
    }
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 1);
    for rel in [
        "case.toml n'est pas suivi",
        "bibliography.md n'est pas suivi",
        "cases.lock n'est pas suivi",
    ] {
        assert!(run.stderr.contains(rel), "{rel}\n{}", run.stderr);
    }
}

#[test]
fn archive_controlee_avec_no_git_explicite() {
    let repo = Repo::ready();
    fs::remove_dir_all(repo.dir.join(".git")).unwrap();
    let root = repo.dir.to_str().unwrap().to_string();
    let without = repo.run(&["--root", &root, "check"]);
    assert_eq!(without.code, 2);
    assert!(
        without.stderr.contains("ajoutez --no-git"),
        "{}",
        without.stderr
    );
    let run = repo.run(&["--root", &root, "--no-git", "check"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout.contains("suivi git non contrôlé (--no-git)"),
        "{}",
        run.stdout
    );
}

#[test]
fn no_git_refuse_dans_un_worktree() {
    let repo = Repo::ready();
    let root = repo.dir.to_str().unwrap().to_string();
    let run = repo.run(&["--root", &root, "--no-git", "check"]);
    assert_eq!(run.code, 2);
    assert!(run.stderr.contains("--no-git refusé"), "{}", run.stderr);
    assert_eq!(
        repo.run(&["--no-git", "check"]).code,
        2,
        "--no-git exige --root"
    );
}

// N2. Racine du worktree git, jamais une racine imbriquée.

#[test]
fn racine_imbriquee_ignoree() {
    let repo = Repo::ready();
    repo.write("docs/docs/PRODUCT.md", "# Leurre\n");
    let decoy = edit(
        &edit(READY, "t01-cas-pret", "s01-cas-pret"),
        "\"ready\"",
        "\"draft\"",
    );
    repo.write("docs/validation/cases/s01-cas-pret/case.toml", &decoy);
    let run = repo.run_in(&repo.dir.join("docs"), &["list"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout.contains("t01-cas-pret") && !run.stdout.contains("s01"),
        "{}",
        run.stdout
    );
}

#[test]
fn racine_git_sans_marqueurs_refusee() {
    let repo = Repo::ready();
    fs::remove_file(repo.dir.join("docs/PRODUCT.md")).unwrap();
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 2);
    assert!(
        run.stderr
            .contains("doit contenir docs/PRODUCT.md et validation/"),
        "{}",
        run.stderr
    );
}

#[test]
fn hors_git_la_racine_explicite_est_obligatoire() {
    let repo = Repo::ready();
    let run = repo.run_in(&PathBuf::from("/"), &["check"]);
    assert_eq!(run.code, 2);
    assert!(
        run.stderr.contains("donnez --root <chemin> --no-git"),
        "{}",
        run.stderr
    );
}

// N3. Références hors Git figées au verrou.

fn manifest(sha: &str, extra: &str) -> String {
    format!(
        "schema_version = 1\n[[dataset]]\nid = \"jeu\"\n\
         file = [{{ path = \"a/b.tif\", bytes = 3, sha256 = \"{sha}\", url = \"u\" }}]\n{extra}"
    )
}

fn manifest_repo() -> Repo {
    let repo = Repo::ready();
    repo.write("data/manifest.toml", &manifest(REF_SHA, ""));
    repo.case(
        READY_ID,
        &edit(READY, FILE, "{ manifest = \"jeu\", path = \"a/b.tif\" }"),
    );
    repo.add_all();
    assert_eq!(repo.run(&["lock"]).code, 0);
    repo.add_all();
    repo
}

#[test]
fn verrou_porte_l_empreinte_du_manifeste() {
    let repo = manifest_repo();
    let lock = repo.read("validation/cases.lock");
    assert!(
        lock.contains(&format!("{REF_SHA}  manifest:jeu/a/b.tif")),
        "{lock}"
    );
    assert_eq!(repo.run(&["check"]).code, 0);
    repo.write("data/manifest.toml", &manifest(&"b".repeat(64), ""));
    assert_check_refuses(&repo, "manifest:jeu/a/b.tif diffère du verrou");
}

#[test]
fn manifeste_avec_jeu_en_double_refuse() {
    let repo = manifest_repo();
    repo.write(
        "data/manifest.toml",
        &manifest(REF_SHA, "[[dataset]]\nid = \"jeu\"\n"),
    );
    assert_check_refuses(&repo, "le jeu « jeu » est décrit deux fois");
}

#[test]
fn manifeste_de_version_inconnue_refuse() {
    let repo = manifest_repo();
    repo.write(
        "data/manifest.toml",
        &manifest(REF_SHA, "").replace("schema_version = 1", "schema_version = 999"),
    );
    assert_check_refuses(&repo, "schema_version doit valoir 1");
}

// N4. Sorties confinées.

fn outside(repo: &Repo, name: &str) -> PathBuf {
    let p = repo.dir.with_extension(format!("dehors-{name}"));
    fs::write(&p, "témoin extérieur\n").unwrap();
    p
}

#[test]
fn matrice_en_lien_ni_lue_ni_ecrite() {
    let repo = Repo::ready();
    let target = outside(&repo, "matrice");
    symlink(&target, repo.dir.join("docs/science/validation.md")).unwrap();
    for args in [&["matrix"][..], &["matrix", "--check"]] {
        let run = repo.run(args);
        assert_eq!(run.code, 1, "{args:?}");
        assert!(run.stderr.contains("lien symbolique"), "{}", run.stderr);
    }
    assert_eq!(fs::read_to_string(&target).unwrap(), "témoin extérieur\n");
    fs::remove_file(target).unwrap();
}

#[test]
fn matrice_en_tube_refusee_sans_attente() {
    let repo = Repo::ready();
    let fifo = repo.dir.join("docs/science/validation.md");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    let run = repo.run(&["matrix", "--check"]);
    assert_eq!(run.code, 1);
    assert!(
        run.stderr.contains("n'est pas un fichier régulier"),
        "{}",
        run.stderr
    );
}

#[test]
fn verrou_en_lien_jamais_reecrit() {
    let repo = Repo::ready();
    let target = outside(&repo, "verrou");
    fs::remove_file(repo.dir.join("validation/cases.lock")).unwrap();
    symlink(&target, repo.dir.join("validation/cases.lock")).unwrap();
    assert_eq!(repo.run(&["lock"]).code, 1);
    assert_eq!(fs::read_to_string(&target).unwrap(), "témoin extérieur\n");
    fs::remove_file(target).unwrap();
}

#[test]
fn rapport_partiel_en_lien_refuse() {
    let repo = Repo::ready();
    assert_eq!(repo.run(&["run", "standard"]).code, 0);
    let full = repo.read("validation/reports/standard.json");
    fs::create_dir_all(repo.dir.join("validation/reports/partial")).unwrap();
    symlink(
        repo.dir.join("validation/reports/standard.json"),
        repo.dir
            .join("validation/reports/partial/standard--t01-cas-pret.json"),
    )
    .unwrap();
    let run = repo.run(&["run", "standard", "--case", "t01-cas-pret"]);
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert_eq!(repo.read("validation/reports/standard.json"), full);
}

// N9. État de l'arbre et empreinte du verrou dans le rapport.

#[test]
fn rapport_signale_un_arbre_modifie_et_le_verrou() {
    let repo = Repo::ready();
    repo.git(&["commit", "-q", "-m", "base"]);
    assert_eq!(repo.run(&["run", "smoke"]).code, 0);
    let clean = repo.read("validation/reports/smoke.json");
    assert!(clean.contains("\"worktree_dirty\": false"), "{clean}");
    assert!(clean.contains("\"lock_sha256\": \"") && !clean.contains("\"commit\": \"unknown\""));
    repo.case(READY_ID, &edit(READY, "value = 0.5", "value = 0.75"));
    assert_eq!(repo.run(&["lock"]).code, 0);
    repo.add_all();
    assert_eq!(repo.run(&["run", "smoke"]).code, 0);
    let dirty = repo.read("validation/reports/smoke.json");
    assert!(dirty.contains("\"worktree_dirty\": true"), "{dirty}");
    let sha = |t: &str| {
        t.lines()
            .find(|l| l.contains("lock_sha256"))
            .unwrap()
            .to_string()
    };
    assert_ne!(sha(&clean), sha(&dirty), "le verrou a changé");
}

#[test]
fn intention_d_ajout_insuffisante() {
    let repo = Repo::ready();
    let rel = "validation/references/ref.txt";
    untrack(&repo, rel);
    repo.git(&["add", "-N", rel]);
    assert_check_refuses(&repo, "ref.txt n'est pas suivi par git");
    assert_eq!(repo.run(&["lock"]).code, 1);
    repo.git(&["add", rel]);
    assert_eq!(repo.run(&["check"]).code, 0);
}

#[test]
fn manifeste_reference_doit_etre_suivi() {
    let repo = manifest_repo();
    untrack(&repo, "data/manifest.toml");
    assert_check_refuses(&repo, "data/manifest.toml n'est pas suivi par git");
}

#[test]
fn manifeste_avec_chemin_repete_dans_un_jeu_refuse() {
    let repo = manifest_repo();
    let duplicate = format!(
        " }}, {{ path = \"a/b.tif\", sha256 = \"{}\" }}]",
        "b".repeat(64)
    );
    repo.write(
        "data/manifest.toml",
        &manifest(REF_SHA, "").replace(" }]", &duplicate),
    );
    assert_check_refuses(&repo, "le chemin a/b.tif est décrit deux fois");
}

#[test]
fn rapport_a_sortie_fixe_refuse_comme_reference() {
    let repo = Repo::ready();
    let path = "validation/reports/standard.json";
    repo.write(path, REF_CONTENT);
    repo.case(
        READY_ID,
        &edit(READY, "validation/references/ref.txt", path),
    );
    repo.add_all();
    assert_check_refuses(
        &repo,
        "validation/reports/standard.json est une sortie réécrite",
    );
    assert_eq!(repo.run(&["run", "standard"]).code, 1);
    assert_eq!(repo.read(path), REF_CONTENT);
}

#[test]
fn espace_final_de_la_racine_conserve() {
    let mut repo = Repo::ready();
    let trailing = repo.dir.with_file_name(format!(
        "{} ",
        repo.dir.file_name().unwrap().to_string_lossy()
    ));
    fs::rename(&repo.dir, &trailing).unwrap();
    repo.dir = trailing;
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
}

#[test]
fn rapport_detecte_un_fichier_non_suivi_malgre_la_config_git() {
    let repo = Repo::ready();
    repo.git(&["commit", "-qm", "cas de test"]);
    repo.git(&["config", "status.showUntrackedFiles", "no"]);
    repo.write("non-suivi.txt", "preuve locale");
    let run = repo.run(&["run", "smoke"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let report = repo.read("validation/reports/smoke.json");
    assert!(report.contains("\"worktree_dirty\": true"), "{report}");
}

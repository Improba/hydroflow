//! Confinement des pièces de preuve (B1, C2, C3) et découverte qui ne perd pas le corpus (B3).

mod common;
use common::*;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

/// Déplace `rel` hors du dépôt jetable et le remplace par un lien absolu vers sa copie.
fn replace_by_link(repo: &Repo, rel: &str) -> PathBuf {
    let outside = repo
        .dir
        .with_extension(format!("dehors-{}", rel.replace('/', "-")));
    let _ = fs::remove_dir_all(&outside);
    let _ = fs::remove_file(&outside);
    fs::rename(repo.dir.join(rel), &outside).unwrap();
    symlink(&outside, repo.dir.join(rel)).unwrap();
    outside
}

fn cleanup(path: PathBuf) {
    let _ = fs::remove_dir_all(&path);
    let _ = fs::remove_file(&path);
}

#[test]
fn lien_vers_une_reference_exterieure_refuse() {
    let repo = Repo::ready();
    let out = replace_by_link(&repo, "validation/references/ref.txt");
    assert_check_refuses(
        &repo,
        "validation/references/ref.txt est un lien symbolique",
    );
    cleanup(out);
}

#[test]
fn dossier_parent_de_la_reference_en_lien_refuse() {
    let repo = Repo::ready();
    let out = replace_by_link(&repo, "validation/references");
    assert_check_refuses(&repo, "validation/references est un lien symbolique");
    cleanup(out);
}

#[test]
fn lien_vers_une_fiche_de_modele_exterieure_refuse() {
    let repo = Repo::ready();
    let out = replace_by_link(&repo, "docs/science/models/m.md");
    assert_check_refuses(&repo, "docs/science/models/m.md est un lien symbolique");
    cleanup(out);
}

#[test]
fn lien_vers_la_bibliographie_refuse() {
    let repo = Repo::ready();
    let out = replace_by_link(&repo, "docs/science/bibliography.md");
    assert_check_refuses(&repo, "docs/science/bibliography.md est un lien symbolique");
    cleanup(out);
}

fn assert_fatal(repo: &Repo, fragment: &str) {
    for args in [
        &["check"][..],
        &["list"],
        &["matrix", "--check"],
        &["run", "smoke"],
    ] {
        let run = repo.run(args);
        assert_eq!(run.code, 2, "{args:?} doit rendre 2\n{}", run.stderr);
        assert!(
            run.stderr.contains(fragment),
            "{args:?} : {fragment}\n{}",
            run.stderr
        );
    }
}

#[test]
fn case_toml_en_lien_refuse() {
    let repo = Repo::ready();
    let out = replace_by_link(&repo, "validation/cases/t01-cas-pret/case.toml");
    assert_fatal(&repo, "case.toml : lien symbolique refusé");
    cleanup(out);
}

#[test]
fn dossier_de_cas_en_lien_refuse() {
    let repo = Repo::ready();
    let out = replace_by_link(&repo, "validation/cases/t01-cas-pret");
    assert_fatal(
        &repo,
        "validation/cases/t01-cas-pret est un lien symbolique",
    );
    cleanup(out);
}

#[test]
fn lien_de_cas_casse_refuse() {
    let repo = Repo::ready();
    symlink(
        repo.dir.join("absent"),
        repo.dir.join("validation/cases/t02-casse"),
    )
    .unwrap();
    assert_fatal(
        &repo,
        "validation/cases/t02-casse est un lien symbolique (cassé ou non)",
    );
}

#[test]
fn dossier_des_cas_remplace_par_un_fichier_refuse() {
    let repo = Repo::ready();
    fs::remove_dir_all(repo.dir.join("validation/cases")).unwrap();
    fs::write(repo.dir.join("validation/cases"), "x").unwrap();
    assert_fatal(&repo, "validation/cases existe mais n'est pas un dossier");
}

#[test]
fn dossier_de_cas_sans_case_toml_refuse() {
    let repo = Repo::ready();
    fs::create_dir_all(repo.dir.join("validation/cases/t02-vide")).unwrap();
    assert_fatal(
        &repo,
        "validation/cases/t02-vide/case.toml : fichier absent",
    );
}

#[test]
fn fichier_parasite_dans_le_dossier_des_cas_refuse() {
    let repo = Repo::ready();
    repo.write("validation/cases/notes.txt", "x");
    assert_fatal(&repo, "validation/cases/notes.txt n'est pas un dossier");
}

#[test]
fn reference_vide_refusee() {
    let repo = Repo::new();
    repo.write("validation/references/vide.txt", "");
    let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let text = edit(READY, "references/ref.txt", "references/vide.txt");
    repo.case(READY_ID, &edit(&text, REF_SHA, empty));
    assert_check_refuses(&repo, "validation/references/vide.txt est vide");
}

#[test]
fn fiche_de_modele_vide_refusee() {
    let repo = Repo::ready();
    repo.write("docs/science/models/m.md", "");
    assert_check_refuses(&repo, "docs/science/models/m.md est vide");
}

#[test]
fn reference_en_tube_refusee_sans_lecture() {
    let repo = Repo::ready();
    fs::remove_file(repo.dir.join("validation/references/ref.txt")).unwrap();
    let status = std::process::Command::new("mkfifo")
        .arg(repo.dir.join("validation/references/ref.txt"))
        .status()
        .unwrap();
    assert!(status.success());
    assert_check_refuses(
        &repo,
        "validation/references/ref.txt n'est pas un fichier régulier",
    );
}

#[test]
fn la_racine_exige_product_et_validation() {
    let repo = Repo::ready();
    fs::create_dir_all(repo.dir.join("docs/validation")).unwrap();
    let run = repo.run_in(&repo.dir.join("docs"), &["check"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains("1 cas contrôlé(s)"), "{}", run.stdout);
    let none = repo.run_in(&PathBuf::from("/"), &["check"]);
    assert_eq!(none.code, 2);
    assert!(
        none.stderr.contains("racine du dépôt introuvable"),
        "{}",
        none.stderr
    );
}

#[test]
fn un_corpus_vide_echoue_sauf_option_explicite() {
    let repo = Repo::new();
    for args in [&["check"][..], &["matrix"], &["run", "smoke"]] {
        let run = repo.run(args);
        assert_eq!(run.code, 1, "{args:?}\n{}", run.stderr);
        assert!(run.stderr.contains("aucun cas trouvé"), "{}", run.stderr);
    }
    fs::remove_dir_all(repo.dir.join("validation/cases")).unwrap();
    assert_eq!(
        repo.run(&["check"]).code,
        1,
        "dossier des cas absent : corpus vide"
    );
    assert_eq!(repo.run(&["check", "--allow-empty"]).code, 0);
    assert_eq!(repo.run(&["matrix", "--allow-empty"]).code, 0);
}

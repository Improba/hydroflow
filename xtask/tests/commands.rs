//! Les sous-commandes, leurs sorties et leurs codes de sortie, et le verrou des preuves.

mod common;
use common::*;

fn draft(id: &str, profile: &str) -> String {
    let text = edit(READY, "id = \"t01-cas-pret\"", &format!("id = \"{id}\""));
    let text = edit(
        &text,
        "profile = \"smoke\"",
        &format!("profile = \"{profile}\""),
    );
    edit(&text, "status = \"ready\"", "status = \"draft\"")
}

fn two_cases() -> Repo {
    let repo = Repo::new();
    repo.case("b02-standard", &draft("b02-standard", "standard"));
    repo.case("a01-smoke", &draft("a01-smoke", "smoke"));
    repo
}

#[test]
fn list_trie_par_identifiant() {
    let run = two_cases().run(&["list"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(lines[0].starts_with("identifiant"));
    assert!(
        lines[1].starts_with("a01-smoke") && lines[2].starts_with("b02-standard"),
        "{}",
        run.stdout
    );
}

#[test]
fn list_filtre_par_profil_minimal() {
    let repo = two_cases();
    let smoke = repo.run(&["list", "--profile", "smoke"]);
    assert!(smoke.stdout.contains("a01-smoke") && !smoke.stdout.contains("b02-standard"));
    let etendu = repo.run(&["list", "--profile", "etendu"]);
    assert!(etendu.stdout.contains("a01-smoke") && etendu.stdout.contains("b02-standard"));
}

#[test]
fn list_json() {
    let run = two_cases().run(&["list", "--json", "--profile", "smoke"]);
    assert_eq!(run.code, 0);
    assert!(
        run.stdout.starts_with("[\n  {\"id\": \"a01-smoke\""),
        "{}",
        run.stdout
    );
    assert!(run.stdout.contains("\"status\": \"draft\""));
}

#[test]
fn list_rend_2_si_un_cas_est_illisible() {
    let repo = two_cases();
    repo.case("c03-casse", "schema = \n");
    let run = repo.run(&["list"]);
    assert_eq!(run.code, 2);
    assert!(
        run.stderr
            .contains("validation/cases/c03-casse/case.toml : ligne 1"),
        "{}",
        run.stderr
    );
}

#[test]
fn profil_inconnu_et_arguments_faux_rendent_2() {
    let repo = two_cases();
    assert_eq!(repo.run(&["list", "--profile", "logiciel"]).code, 2);
    assert_eq!(repo.run(&["run", "logiciel"]).code, 2);
    assert_eq!(
        repo.run(&["run", "smoke", "--case", ""]).code,
        2,
        "identifiant vide refusé"
    );
    assert_eq!(repo.run(&["run", "smoke", "--case"]).code, 2);
    assert_eq!(repo.run(&["lister"]).code, 2);
    assert_eq!(repo.run(&[]).code, 2);
}

#[test]
fn matrix_ecrit_puis_check_passe_puis_echoue_si_un_titre_change() {
    let repo = two_cases();
    assert_eq!(
        repo.run(&["matrix", "--check"]).code,
        1,
        "fichier absent : pas à jour"
    );
    let run = repo.run(&["matrix"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let text = repo.read("docs/science/validation.md");
    assert!(text.contains("Fichier généré") && text.contains("| `a01-smoke` | Cas prêt |"));
    assert!(text.contains("à fixer") && text.contains("en attente du moteur"));
    assert!(
        !text.contains(repo.dir.to_str().unwrap()),
        "aucun chemin absolu"
    );
    assert_eq!(repo.run(&["matrix", "--check"]).code, 0);
    repo.case(
        "a01-smoke",
        &edit(&draft("a01-smoke", "smoke"), "Cas prêt", "Cas renommé"),
    );
    let stale = repo.run(&["matrix", "--check"]);
    assert_eq!(stale.code, 1);
    assert!(stale.stderr.contains("n'est pas à jour"));
    assert_eq!(
        repo.read("docs/science/validation.md"),
        text,
        "--check n'écrit rien"
    );
}

#[test]
fn matrix_echoue_si_check_echoue() {
    let repo = two_cases();
    assert_eq!(repo.run(&["matrix"]).code, 0);
    repo.case(
        "a01-smoke",
        &edit(&draft("a01-smoke", "smoke"), "\"draft\"", "\"reday\""),
    );
    for args in [&["matrix"][..], &["matrix", "--check"]] {
        let run = repo.run(args);
        assert_eq!(run.code, 1, "{args:?}");
        assert!(
            run.stderr.contains("valeur « reday » inconnue"),
            "{}",
            run.stderr
        );
        assert!(run.stderr.contains("tant que check échoue"));
    }
}

#[test]
fn matrix_est_deterministe() {
    let repo = two_cases();
    repo.run(&["matrix"]);
    let first = repo.read("docs/science/validation.md");
    repo.run(&["matrix"]);
    assert_eq!(first, repo.read("docs/science/validation.md"));
}

#[test]
fn run_ecrit_le_rapport_du_profil() {
    let repo = two_cases();
    let run = repo.run(&["run", "smoke"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let report = repo.read("validation/reports/smoke.json");
    assert!(report.contains("\"format\": 1") && report.contains("\"engine_sha256\": null"));
    assert!(report.contains("\"filter\": null") && report.contains("\"metrics\": []"));
    assert!(
        report.contains("\"verdict\": \"draft-not-counted\""),
        "un brouillon ne compte pas"
    );
    assert!(report.contains("\"id\": \"a01-smoke\"") && !report.contains("b02-standard"));
}

#[test]
fn run_avec_un_seul_cas_ecrit_un_rapport_partiel() {
    let repo = Repo::ready();
    repo.case("b02-standard", &draft("b02-standard", "standard"));
    assert_eq!(repo.run(&["run", "standard"]).code, 0);
    let full = repo.read("validation/reports/standard.json");
    let run = repo.run(&["run", "standard", "--case", "t01-cas-pret"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        repo.read("validation/reports/standard.json"),
        full,
        "rapport du profil intact"
    );
    let partial = repo.read("validation/reports/partial/standard--t01-cas-pret.json");
    assert!(
        partial.contains("\"filter\": {\"case\": \"t01-cas-pret\"}"),
        "{partial}"
    );
    assert!(
        partial.contains("\"verdict\": \"waiting-engine\"") && !partial.contains("b02-standard")
    );
    let absent = repo.run(&["run", "smoke", "--case", "b02-standard"]);
    assert_eq!(absent.code, 1);
    assert!(absent.stderr.contains("ne tourne pas dans le profil smoke"));
}

#[test]
fn run_echoue_si_check_echoue() {
    let repo = two_cases();
    repo.case(
        "a01-smoke",
        &edit(&draft("a01-smoke", "smoke"), "schema = 1", "schema = 3"),
    );
    assert_eq!(repo.run(&["run", "smoke"]).code, 1);
    assert!(!repo.dir.join("validation/reports/smoke.json").exists());
}

#[test]
fn les_cas_retires_ne_tournent_pas() {
    let repo = two_cases();
    let retired = edit(
        &draft("a01-smoke", "smoke"),
        "status = \"draft\"",
        "status = \"retired\"\nretired_reason = \"Jeu sans géométrie.\"",
    );
    repo.case("a01-smoke", &retired);
    assert_eq!(repo.run(&["check"]).code, 0);
    assert!(
        !repo
            .run(&["list", "--profile", "campagne"])
            .stdout
            .contains("a01-smoke")
    );
    repo.run(&["matrix"]);
    assert!(
        repo.read("docs/science/validation.md")
            .contains("- `a01-smoke`, Cas prêt : Jeu sans géométrie.")
    );
}

// Verrou des preuves.

#[test]
fn verrou_ecrit_le_cas_pret_et_sa_reference() {
    let repo = Repo::ready();
    let lock = repo.read("validation/cases.lock");
    assert!(
        lock.contains(&format!("{REF_SHA}  validation/references/ref.txt")),
        "{lock}"
    );
    assert!(lock.contains("  validation/cases/t01-cas-pret/case.toml"));
    repo.case("b02-brouillon", &draft("b02-brouillon", "smoke"));
    assert_eq!(repo.run(&["lock"]).code, 0);
    assert!(
        !repo.read("validation/cases.lock").contains("b02-brouillon"),
        "brouillon hors verrou"
    );
}

#[test]
fn verrou_absent_refuse_meme_sans_cas_pret() {
    let repo = two_cases();
    assert_eq!(repo.run(&["check"]).code, 0);
    std::fs::remove_file(repo.dir.join("validation/cases.lock")).unwrap();
    assert_check_refuses(
        &repo,
        "validation/cases.lock absent : le dépôt suit toujours ce fichier",
    );
}

#[test]
fn seuil_modifie_apres_verrou_refuse_avec_la_regle() {
    let repo = Repo::ready();
    repo.case(READY_ID, &edit(READY, "value = 0.5", "value = 0.6"));
    assert_check_refuses(
        &repo,
        "validation/cases/t01-cas-pret/case.toml diffère du verrou ou n'y figure pas",
    );
    assert_check_refuses(&repo, "l'accord du contradicteur et une PR distincte");
}

#[test]
fn parametre_modifie_apres_verrou_refuse() {
    let repo = Repo::ready();
    repo.case(
        READY_ID,
        &edit(READY, "final_time_s = 6.0", "final_time_s = 7.0"),
    );
    assert_check_refuses(&repo, "diffère du verrou");
}

#[test]
fn cas_pret_absent_du_verrou_refuse() {
    let repo = Repo::ready();
    let second = edit(READY, "id = \"t01-cas-pret\"", "id = \"t02-second\"");
    repo.case("t02-second", &second);
    assert_check_refuses(
        &repo,
        "validation/cases/t02-second/case.toml diffère du verrou ou n'y figure pas",
    );
}

#[test]
fn verrou_non_ecrit_si_un_cas_est_faux() {
    let repo = Repo::ready();
    let before = repo.read("validation/cases.lock");
    repo.case(READY_ID, &edit(READY, "schema = 1", "schema = 2"));
    let run = repo.run(&["lock"]);
    assert_eq!(run.code, 1);
    assert!(run.stderr.contains("verrou non écrit"));
    assert_eq!(repo.read("validation/cases.lock"), before);
}

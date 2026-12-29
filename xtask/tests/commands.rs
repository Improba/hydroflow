//! Les quatre sous-commandes, leurs sorties et leurs codes de sortie.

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
fn matrix_est_deterministe() {
    let repo = two_cases();
    repo.run(&["matrix"]);
    let first = repo.read("docs/science/validation.md");
    repo.run(&["matrix"]);
    assert_eq!(first, repo.read("docs/science/validation.md"));
}

#[test]
fn run_ecrit_le_rapport_en_attente_du_moteur() {
    let repo = two_cases();
    let run = repo.run(&["run", "smoke"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let report = repo.read("validation/reports/smoke.json");
    assert!(report.contains("\"format\": 1") && report.contains("\"engine_sha256\": null"));
    assert!(
        report.contains("\"verdict\": \"waiting-engine\"") && report.contains("\"metrics\": []")
    );
    assert!(report.contains("\"id\": \"a01-smoke\"") && !report.contains("b02-standard"));
    assert!(report.contains("\"commit\": ") && report.contains("\"threads\": "));
}

#[test]
fn run_avec_un_seul_cas() {
    let repo = two_cases();
    assert_eq!(
        repo.run(&["run", "standard", "--case", "b02-standard"])
            .code,
        0
    );
    let report = repo.read("validation/reports/standard.json");
    assert!(report.contains("b02-standard") && !report.contains("a01-smoke"));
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
    let run = repo.run(&["run", "smoke"]);
    assert_eq!(run.code, 1);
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

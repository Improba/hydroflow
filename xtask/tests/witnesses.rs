//! Les deux témoins négatifs du lot R-B1, et le cas positif qui leur sert d'étalon.

mod common;
use common::*;

#[test]
fn le_cas_pret_de_base_passe_le_controle() {
    let repo = Repo::new();
    repo.case(READY_ID, READY);
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains("1 cas contrôlé(s), aucune erreur"));
}

#[test]
fn temoin_cas_ready_sans_seuil_refuse() {
    let start = READY.find("[[metric.threshold]]").unwrap();
    let end = READY.find("[verification]").unwrap();
    let text = format!("{}{}", &READY[..start], &READY[end..]);
    assert!(!text.contains("threshold"));
    assert_refused(&text, "aucun seuil order1");
}

#[test]
fn temoin_cas_ready_empreinte_fausse_refuse() {
    let repo = Repo::new();
    repo.case(READY_ID, READY);
    repo.write("validation/references/ref.txt", "reference modifiee\n");
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert!(
        run.stderr
            .contains("empreinte fausse pour validation/references/ref.txt"),
        "{}",
        run.stderr
    );
    assert!(
        run.stderr
            .contains("validation/cases/t01-cas-pret/case.toml")
    );
}

#[test]
fn temoin_empreinte_fausse_dans_le_cas_refuse() {
    let text = edit(READY, REF_SHA, &"0".repeat(64));
    assert_refused(&text, "empreinte fausse");
}

#[test]
fn un_brouillon_sans_seuil_ni_empreinte_passe() {
    let start = READY.find("[[metric.threshold]]").unwrap();
    let end = READY.find("[verification]").unwrap();
    let text = format!("{}{}", &READY[..start], &READY[end..]);
    let text = edit(&text, "status = \"ready\"", "status = \"draft\"");
    let text = edit(&text, &format!(", sha256 = \"{REF_SHA}\""), "");
    let repo = Repo::new();
    repo.case(READY_ID, &text);
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
}

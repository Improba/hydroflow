//! Métriques, seuils et cohérence par famille : une règle, un test qui la fait échouer.

#[macro_use]
mod common;
use common::*;

const HEAD: &str = "family = \"error-level\"\nclass = \"pre-registered\"";
const METRIC: &str = "kind = \"norm\"\nquantity = \"depth\"\nnorm = \"l1\"";
const THRESHOLD: &str =
    "kind = \"max\"\nvalue = 0.5\njustification = \"Valeur de test.\"\nbasis = \"oracle\"";

/// Invariant exact prêt : référence exact sans fichier, base floating-point, seuil max.
fn invariant() -> String {
    let t = edit(
        READY,
        HEAD,
        "family = \"exact-invariant\"\nclass = \"non-negotiable\"",
    );
    let t = edit(&t, "kind = \"analytic\"", "kind = \"exact\"");
    let t = edit(&t, &format!("  {FILE},\n"), "");
    edit(&t, "basis = \"oracle\"", "basis = \"floating-point\"")
}

/// Ordre de convergence prêt : métrique order sur trois grilles, seuil min de base theory.
fn convergence_m() -> String {
    let t = edit(
        READY,
        HEAD,
        "family = \"convergence-order\"\nclass = \"non-negotiable\"",
    );
    let t = edit(
        &t,
        METRIC,
        "kind = \"order\"\nquantity = \"depth\"\nnorm = \"l1\"\ngrids = [100, 200, 400]",
    );
    edit(
        &t,
        THRESHOLD,
        "kind = \"min\"\nvalue = 0.9\njustification = \"Ordre 1.\"\nbasis = \"theory\"",
    )
}

/// Même cas, avec l'unité sans dimension d'un ordre.
fn convergence() -> String {
    edit(&convergence_m(), "unit = \"m\"", "unit = \"1\"")
}

#[test]
fn invariant_exact_coherent_accepte_sans_setup_ni_fichier() {
    assert_accepted(&edit(
        &invariant(),
        "[setup]\nfinal_time_s = 6.0\ncells = [100, 200]\n",
        "",
    ));
}

#[test]
fn convergence_coherente_acceptee() {
    assert_accepted(&convergence());
}

#[test]
fn ordre_de_convergence_avec_max_refuse() {
    let t = edit(
        &convergence(),
        "kind = \"min\"\nvalue = 0.9",
        "kind = \"max\"\nvalue = 0.9",
    );
    assert_refused(&t, "une métrique de type order porte un seuil min");
}

#[test]
fn convergence_sans_metrique_order_refusee() {
    let t = edit(
        READY,
        HEAD,
        "family = \"convergence-order\"\nclass = \"non-negotiable\"",
    );
    assert_refused(
        &edit(&t, "basis = \"oracle\"", "basis = \"theory\""),
        "exige au moins une métrique de type order",
    );
}

#[test]
fn convergence_base_floating_point_refusee() {
    let t = edit(
        &convergence(),
        "basis = \"theory\"",
        "basis = \"floating-point\"",
    );
    assert_refused(
        &t,
        "base floating-point refusée pour la famille convergence-order",
    );
}

#[test]
fn invariant_avec_base_oracle_refuse() {
    let t = edit(
        &invariant(),
        "basis = \"floating-point\"",
        "basis = \"oracle\"",
    );
    assert_refused(&t, "base oracle refusée pour la famille exact-invariant");
}

#[test]
fn invariant_avec_seuil_min_refuse() {
    let t = edit(&invariant(), "kind = \"max\"", "kind = \"min\"");
    assert_refused(&t, "la famille exact-invariant n'admet que des seuils max");
}

#[test]
fn invariant_avec_reference_analytique_refuse() {
    let t = edit(&invariant(), "kind = \"exact\"", "kind = \"analytic\"");
    assert_refused(
        &t,
        "la famille exact-invariant exige une référence parmi exact",
    );
}

#[test]
fn mesure_avec_reference_exacte_sans_fichier_refusee() {
    let t = edit(
        READY,
        HEAD,
        "family = \"measurement\"\nclass = \"pre-registered\"",
    );
    let t = edit(&t, "kind = \"analytic\"", "kind = \"exact\"");
    let t = edit(&t, &format!("  {FILE},\n"), "");
    let t = edit(
        &t,
        "basis = \"oracle\"",
        "basis = \"measurement-uncertainty\"",
    );
    assert_refused(
        &t,
        "la famille measurement exige une référence parmi measurement",
    );
    assert_refused(
        &t,
        "seule une référence exact de la famille exact-invariant peut n'avoir aucun fichier",
    );
}

refuse!(niveau_d_erreur_base_floating_point, "basis = \"oracle\"" => "basis = \"floating-point\"",
    "base floating-point refusée pour la famille error-level");
refuse!(niveau_d_erreur_seuil_min, THRESHOLD => "kind = \"min\"\nvalue = 0.5\njustification = \"j\"\nbasis = \"oracle\"",
    "la famille error-level n'admet que des seuils max");
refuse!(archive_du_moteur_hors_regression, "kind = \"analytic\"" => "kind = \"engine-archive\"",
    "la famille error-level exige une référence parmi analytic, oracle, third-party");
refuse!(regression_exige_une_archive, HEAD => "family = \"regression\"\nclass = \"pre-registered\"",
    "la famille regression exige une référence parmi engine-archive");
refuse!(enveloppe_exige_un_code_tiers, HEAD => "family = \"intercode-envelope\"\nclass = \"pre-registered\"",
    "la famille intercode-envelope exige une référence parmi third-party");

// Seuils.
refuse!(seuil_order2_seulement, "config = \"order1\"" => "config = \"order2\"", "aucun seuil order1");
refuse!(configuration_inconnue, "config = \"order1\"" => "config = \"order3\"", "valeur « order3 »");
refuse!(sorte_de_seuil_inconnue, "kind = \"max\"" => "kind = \"lt\"", "champ `metric.threshold.kind` : valeur « lt »");
refuse!(seuil_non_fini, "value = 0.5" => "value = nan", "non fini");
refuse!(seuil_infini, "value = 0.5" => "value = inf", "non fini");
refuse!(seuil_max_negatif, "value = 0.5" => "value = -0.5", "seuil max -0.5 négatif");
refuse!(justification_vide, "justification = \"Valeur de test.\"" => "justification = \"\"", "justification` vide");
refuse!(justification_sur_deux_lignes, "justification = \"Valeur de test.\"" => "justification = \"a\\nb\"",
    "justification` sur plusieurs lignes");
refuse!(base_inconnue, "basis = \"oracle\"" => "basis = \"intuition\"", "valeur « intuition »");
refuse!(deux_seuils_identiques, "[[metric.threshold]]" =>
    &format!("[[metric.threshold]]\nconfig = \"order1\"\n{THRESHOLD}\n\n[[metric.threshold]]"), "deux seuils order1 max");
refuse!(min_superieur_au_max, "[[metric.threshold]]" =>
    "[[metric.threshold]]\nconfig = \"order1\"\nkind = \"min\"\nvalue = 1.0\njustification = \"j\"\nbasis = \"oracle\"\n\n[[metric.threshold]]",
    "seuils order1 incompatibles, min 1 supérieur à max 0.5");

// Métriques : nom, textes et types.
refuse!(nom_de_metrique_avec_barre, "name = \"l1-depth\"" => "name = \"hauteur|débit\"", "doit suivre la forme d'un identifiant");
refuse!(nom_de_metrique_sur_deux_lignes, "name = \"l1-depth\"" => "name = \"\"\"hauteur\n\nHors tableau.\"\"\"",
    "doit suivre la forme d'un identifiant");
refuse!(nom_de_metrique_en_double, "[[metric.threshold]]" =>
    &format!("[[metric]]\nname = \"l1-depth\"\ndescription = \"d\"\nunit = \"m\"\n{METRIC}\n\n[[metric.threshold]]"), "nom déjà employé");
refuse!(unite_vide, "unit = \"m\"" => "unit = \"\"", "champ `metric.unit` vide");
refuse!(unite_sur_deux_lignes, "unit = \"m\"" => "unit = \"m\\n\"", "champ `metric.unit` sur plusieurs lignes");
refuse!(description_sur_deux_lignes, "description = \"Erreur L1 sur la hauteur.\"" => "description = \"a\\nb\"",
    "champ `metric.description` sur plusieurs lignes");
refuse!(type_de_metrique_absent, METRIC => "quantity = \"depth\"\nnorm = \"l1\"", "champ obligatoire `kind` absent");
refuse!(type_de_metrique_inconnu, "kind = \"norm\"" => "kind = \"error\"", "champ `metric.kind` : valeur « error »");
refuse!(champ_d_un_autre_type, "norm = \"l1\"" => "norm = \"l1\"\ngrids = [1, 2]", "champ `grids` interdit pour une métrique de type norm");
refuse!(champ_propre_absent, "norm = \"l1\"\n" => "", "champ `norm` absent, obligatoire pour une métrique de type norm");
refuse!(grandeur_inconnue, "quantity = \"depth\"" => "quantity = \"height\"", "champ `metric.quantity` : valeur « height »");
refuse!(norme_inconnue, "norm = \"l1\"" => "norm = \"l3\"", "champ `metric.norm` : valeur « l3 »");
#[test]
fn aucune_metrique_refusee() {
    let start = READY.find("[[metric]]").unwrap();
    let end = READY.find("[verification]").unwrap();
    assert_refused(
        &format!("{}{}", &READY[..start], &READY[end..]),
        "aucune métrique",
    );
}

#[test]
fn grilles_non_croissantes_refusees() {
    assert_refused(
        &edit(&convergence(), "[100, 200, 400]", "[200, 100, 400]"),
        "strictement croissants",
    );
    assert_refused(
        &edit(&convergence(), "[100, 200, 400]", "[100]"),
        "au moins trois entiers",
    );
}

#[test]
fn metrique_scalaire_avec_cible() {
    let t = edit(
        READY,
        METRIC,
        "kind = \"scalar\"\nobservable = \"jump-position\"\ntarget = 3.2",
    );
    assert_accepted(&t);
    assert_refused(
        &edit(&t, "target = 3.2", "target = inf"),
        "`target` inf n'est pas un nombre fini",
    );
    assert_refused(
        &edit(&t, "\"jump-position\"", "\"Position\""),
        "`observable` « Position » doit être un identifiant",
    );
}

/// Dépôt prêt avec deux fichiers de référence de plus, `haut.csv` et `sondes.csv`.
fn repo_with_csv(metric: &str) -> (Repo, String) {
    use sha2::{Digest, Sha256};
    let repo = Repo::ready();
    let mut files = String::new();
    for (name, body) in [
        ("bas.csv", "x,h\n0,0\n"),
        ("haut.csv", "x,h\n0,1\n"),
        ("sondes.csv", "# mesures\ntemps,h_p1\n0,1\n"),
    ] {
        let rel = format!("validation/references/{name}");
        repo.write(&rel, body);
        let sha: String = Sha256::digest(body.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        files.push_str(&format!("  {{ path = \"{rel}\", sha256 = \"{sha}\" }},\n"));
    }
    let text = edit(
        READY,
        &format!("  {FILE},\n"),
        &format!("  {FILE},\n{files}"),
    );
    (repo, edit(&text, METRIC, metric))
}

fn accepted_in(repo: &Repo, text: &str) {
    repo.case(READY_ID, text);
    repo.add_all();
    assert_eq!(
        repo.run(&["lock"]).code,
        0,
        "{}",
        repo.run(&["lock"]).stderr
    );
    repo.add_all();
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
}

fn refused_in(repo: &Repo, text: &str, fragment: &str) {
    repo.case(READY_ID, text);
    assert_check_refuses(repo, fragment);
}

const PROBE: &str = "kind = \"probe\"\nprobe = \"p1\"\nquantity = \"depth\"\nfile = \"validation/references/sondes.csv\"\ncolumn = \"h_p1\"\nuncertainty = 0.01";

#[test]
fn metrique_de_sonde() {
    let (repo, t) = repo_with_csv(PROBE);
    accepted_in(&repo, &t);
    refused_in(
        &repo,
        &edit(&t, "uncertainty = 0.01", "uncertainty = -0.01"),
        "`uncertainty` -0.01 doit être un nombre positif",
    );
    refused_in(
        &repo,
        &edit(&t, "column = \"h_p1\"\n", ""),
        "champ `column` absent",
    );
}

#[test]
fn sonde_sans_fichier_refusee() {
    let (repo, t) = repo_with_csv(PROBE);
    refused_in(
        &repo,
        &edit(&t, "file = \"validation/references/sondes.csv\"\n", ""),
        "champ `file` absent",
    );
    refused_in(
        &repo,
        &edit(&t, "sondes.csv\"\ncolumn", "autre.csv\"\ncolumn"),
        "`file` validation/references/autre.csv doit figurer dans reference.files",
    );
}

#[test]
fn sonde_colonne_absente_de_l_en_tete_csv_refusee() {
    let (repo, t) = repo_with_csv(PROBE);
    refused_in(
        &repo,
        &edit(&t, "column = \"h_p1\"", "column = \"h_p2\""),
        "la colonne « h_p2 » ne figure pas dans l'en-tête de validation/references/sondes.csv (temps, h_p1)",
    );
}

const ENVELOPE: &str = "kind = \"envelope\"\nquantity = \"depth\"\nlower = \"validation/references/bas.csv\"\nupper = \"validation/references/haut.csv\"";

#[test]
fn metrique_d_enveloppe() {
    let (repo, t) = repo_with_csv(ENVELOPE);
    accepted_in(&repo, &t);
    refused_in(
        &repo,
        &edit(
            &t,
            "upper = \"validation/references/haut.csv\"",
            "upper = \"validation/references/absent.csv\"",
        ),
        "`upper` validation/references/absent.csv doit figurer dans reference.files",
    );
}

#[test]
fn enveloppe_aux_bornes_identiques_refusee() {
    let (repo, t) = repo_with_csv(ENVELOPE);
    refused_in(
        &repo,
        &edit(
            &t,
            "upper = \"validation/references/haut.csv\"",
            "upper = \"validation/references/bas.csv\"",
        ),
        "`lower` et `upper` désignent le même fichier",
    );
}

#[test]
fn ordre_avec_unite_refuse() {
    assert_refused(
        &convergence_m(),
        "un ordre de convergence est sans dimension, écrivez unit = \"1\"",
    );
}

#[test]
fn ordre_minimum_nul_ou_negatif_refuse() {
    assert_refused(
        &edit(&convergence(), "value = 0.9", "value = 0.0"),
        "un ordre observé minimal est strictement positif",
    );
    assert_refused(
        &edit(&convergence(), "value = 0.9", "value = -100.0"),
        "un ordre observé minimal est strictement positif",
    );
}

#[test]
fn ordre_base_code_tiers_refusee() {
    assert_refused(
        &edit(
            &convergence(),
            "basis = \"theory\"",
            "basis = \"third-party\"",
        ),
        "base third-party refusée pour un ordre de convergence",
    );
}

#[test]
fn ordre_non_negociable_sur_deux_grilles_refuse() {
    assert_refused(
        &edit(&convergence(), "[100, 200, 400]", "[100, 200]"),
        "au moins trois entiers",
    );
}

refuse!(niveau_d_erreur_base_theorie, "basis = \"oracle\"" => "basis = \"theory\"",
    "base theory refusée pour la famille error-level");

#[test]
fn ordre_minimal_issu_uniquement_de_l_oracle_refuse() {
    let oracle = edit(&convergence(), "basis = \"theory\"", "basis = \"oracle\"");
    assert_refused(&oracle, "base oracle refusée pour un ordre de convergence");
}

#[test]
fn famille_enveloppe_sans_paire_de_bornes_refusee() {
    let text = edit(
        READY,
        HEAD,
        "family = \"intercode-envelope\"\nclass = \"pre-registered\"",
    );
    let text = edit(&text, "kind = \"analytic\"", "kind = \"third-party\"");
    let text = edit(&text, "basis = \"oracle\"", "basis = \"intercode-spread\"");
    assert_refused(
        &text,
        "la famille intercode-envelope exige au moins une métrique de type envelope",
    );
}

#[test]
fn references_de_sonde_ambigues_refusees() {
    let (repo, text) = repo_with_csv(PROBE);
    let text = edit(
        &text,
        "files = [",
        "files = [\n  { manifest = \"jeu\", path = \"validation/references/sondes.csv\" },",
    );
    refused_in(
        &repo,
        &text,
        "doit désigner une entrée unique de reference.files",
    );
}

#[test]
fn bornes_inversees_refusees_par_check() {
    let (repo, text) = repo_with_csv(ENVELOPE);
    let value = edit(
        &edit(
            &text,
            "lower = \"validation/references/bas.csv\"",
            "lower = \"validation/references/haut.csv\"",
        ),
        "upper = \"validation/references/haut.csv\"",
        "upper = \"validation/references/bas.csv\"",
    );
    refused_in(&repo, &value, "bornes inversées à l'abscisse 0");
}

#[test]
fn ordre_convergence_exacte_sans_source_refuse() {
    let source = edit(&convergence(), "kind = \"analytic\"", "kind = \"exact\"");
    let source = edit(&source, "source = \"cle2013\"\n", "");
    assert_refused(
        &source,
        "une référence exact prête pour la famille convergence-order cite sa clé",
    );
}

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
fn convergence() -> String {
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
        "au moins deux entiers",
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

#[test]
fn metrique_de_sonde() {
    let probe = "kind = \"probe\"\nprobe = \"p1\"\nquantity = \"depth\"\ncolumn = \"h_p1\"\nuncertainty = 0.01";
    let t = edit(READY, METRIC, probe);
    assert_accepted(&t);
    assert_refused(
        &edit(&t, "uncertainty = 0.01", "uncertainty = -0.01"),
        "`uncertainty` -0.01 doit être un nombre positif",
    );
    assert_refused(
        &edit(&t, "column = \"h_p1\"\n", ""),
        "champ `column` absent",
    );
}

#[test]
fn metrique_d_enveloppe() {
    let env = "kind = \"envelope\"\nquantity = \"depth\"\nlower = \"validation/references/ref.txt\"\nupper = \"validation/references/ref.txt\"";
    let t = edit(READY, METRIC, env);
    assert_accepted(&t);
    let t = edit(
        &t,
        "upper = \"validation/references/ref.txt\"",
        "upper = \"validation/references/haut.csv\"",
    );
    assert_refused(
        &t,
        "`upper` validation/references/haut.csv doit figurer dans reference.files",
    );
}

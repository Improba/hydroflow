//! Une règle du format, un test qui la fait échouer : chaque test part du cas `READY`,
//! qui passe, et n'y change qu'une chose.

mod common;
use common::*;

macro_rules! refuse {
    ($name:ident, $from:expr => $to:expr, $fragment:expr) => {
        #[test]
        fn $name() {
            assert_refused(&edit(READY, $from, $to), $fragment);
        }
    };
}

const THRESHOLD: &str = "[[metric.threshold]]\nconfig = \"order1\"";
const FILE: &str = "{ path = \"validation/references/ref.txt\", sha256 = \"4151674fad2310eaff3e54db63b6ee84a6c96a68dd46c0f8df5df620d57f899a\" }";

// Champs de tête.
refuse!(schema_autre_que_1, "schema = 1" => "schema = 2", "seule la valeur 1 existe");
refuse!(id_mal_forme, "id = \"t01-cas-pret\"" => "id = \"T01_cas\"", "ne suit pas la forme");
refuse!(id_different_du_dossier, "id = \"t01-cas-pret\"" => "id = \"t02-autre\"", "diffère du nom du dossier");
refuse!(titre_vide, "title = \"Cas prêt\"" => "title = \" \"", "champ `title` vide");
refuse!(preuve_vide, "proves = \"Un cas complet passe le contrôle.\"" => "proves = \"\"", "champ `proves` vide");
refuse!(tiret_cadratin, "title = \"Cas prêt\"" => "title = \"Cas \u{2014} prêt\"", "tiret cadratin");
refuse!(famille_inconnue, "family = \"error-level\"" => "family = \"errors\"", "champ `family` : valeur « errors »");
refuse!(classe_inconnue, "class = \"pre-registered\"" => "class = \"libre\"", "champ `class` : valeur « libre »");
refuse!(profil_inconnu, "profile = \"smoke\"" => "profile = \"logiciel\"", "champ `profile` : valeur « logiciel »");
refuse!(statut_inconnu, "status = \"ready\"" => "status = \"pret\"", "champ `status` : valeur « pret »");
refuse!(invariant_exact_exige_non_negociable, "family = \"error-level\"" => "family = \"exact-invariant\"",
    "exige la classe non-negotiable");
refuse!(convergence_exige_non_negociable, "family = \"error-level\"" => "family = \"convergence-order\"",
    "exige la classe non-negotiable");
refuse!(enveloppe_exige_pre_enregistre, "family = \"error-level\"\nclass = \"pre-registered\"" =>
    "family = \"intercode-envelope\"\nclass = \"non-negotiable\"", "exige la classe pre-registered");
refuse!(fiche_de_modele_absente, "models/m.md" => "models/absente.md", "la fiche docs/science/models/absente.md n'existe pas");
refuse!(fiche_de_modele_chemin_absolu, "model = \"docs/science/models/m.md\"" => "model = \"/etc/m.md\"", "chemin relatif");
refuse!(requires_vide, "requires = [\"swe-2d\"]" => "requires = []", "champ `requires` vide");
refuse!(requires_mal_forme, "requires = [\"swe-2d\"]" => "requires = [\"SWE 2D\"]", "minuscules et tirets");
refuse!(retire_sans_raison, "status = \"ready\"" => "status = \"retired\"", "champ `retired_reason` absent");
refuse!(raison_sans_retrait, "status = \"ready\"" => "status = \"ready\"\nretired_reason = \"x\"",
    "alors que le cas n'est pas retiré");

// Référence.
refuse!(nature_de_reference_inconnue, "kind = \"analytic\"" => "kind = \"paper\"", "champ `reference.kind` : valeur « paper »");
refuse!(archive_du_moteur_hors_regression, "kind = \"analytic\"" => "kind = \"engine-archive\"",
    "engine-archive n'est permis qu'avec family = \"regression\"");
refuse!(reference_non_exacte_sans_fichier, &format!("{FILE},") => "", "une référence analytic prête exige au moins un fichier");
refuse!(entree_sans_chemin_ni_manifeste, FILE => "{ sha256 = \"4151674fad2310eaff3e54db63b6ee84a6c96a68dd46c0f8df5df620d57f899a\" }",
    "soit { path, sha256 }, soit { manifest }");
refuse!(entree_chemin_et_manifeste, "{ path =" => "{ manifest = \"jeu\", path =", "pas les deux ni aucun");
refuse!(empreinte_mal_formee, "sha256 = \"4151" => "sha256 = \"XX51", "64 caractères hexadécimaux");
refuse!(empreinte_absente_pour_un_cas_pret, ", sha256 = \"4151674fad2310eaff3e54db63b6ee84a6c96a68dd46c0f8df5df620d57f899a\"" => "",
    "sha256` absent");
refuse!(fichier_de_reference_absent, "references/ref.txt" => "references/absent.txt", "n'existe pas ou ne se lit pas");
refuse!(cle_manifeste_mal_formee, FILE => "{ manifest = \"Jeu Lourd\" }", "clé manifest « Jeu Lourd » invalide");
refuse!(manifeste_avec_empreinte, FILE => "{ manifest = \"jeu\", sha256 = \"4151674fad2310eaff3e54db63b6ee84a6c96a68dd46c0f8df5df620d57f899a\" }",
    "retirez sha256");
refuse!(source_vide, "source = \"cle2013\"" => "source = \"\"", "champ `reference.source` vide");

// Métriques et seuils.
refuse!(nom_de_metrique_en_double, "[[metric.threshold]]" =>
    "[[metric]]\nname = \"l1-height\"\ndescription = \"d\"\nunit = \"m\"\n\n[[metric.threshold]]", "nom déjà employé");
refuse!(unite_vide, "unit = \"m\"" => "unit = \"\"", "champ `metric.unit` vide");
refuse!(seuil_order2_seulement, "config = \"order1\"" => "config = \"order2\"", "aucun seuil order1");
refuse!(configuration_inconnue, "config = \"order1\"" => "config = \"order3\"", "valeur « order3 »");
refuse!(sorte_de_seuil_inconnue, "kind = \"max\"" => "kind = \"lt\"", "champ `metric.threshold.kind` : valeur « lt »");
refuse!(seuil_non_fini, "value = 0.5" => "value = nan", "non fini");
refuse!(seuil_infini, "value = 0.5" => "value = inf", "non fini");
refuse!(justification_vide, "justification = \"Valeur de test.\"" => "justification = \"\"", "justification` vide");
refuse!(base_inconnue, "basis = \"oracle\"" => "basis = \"intuition\"", "valeur « intuition »");
refuse!(deux_seuils_identiques, THRESHOLD =>
    "[[metric.threshold]]\nconfig = \"order1\"\nkind = \"max\"\nvalue = 1.0\njustification = \"j\"\nbasis = \"oracle\"\n\n\
     [[metric.threshold]]\nconfig = \"order1\"", "deux seuils order1 max");

// Vérification.
refuse!(verification_absente, "[verification]\nby = \"test\"\nmodel = \"aucun\"\ndate = \"2026-12-29\"\nscope = \"test\"\n" => "",
    "bloc [verification] absent");
refuse!(verification_champ_absent, "by = \"test\"\n" => "", "champ `verification.by` absent");
refuse!(verification_champ_vide, "scope = \"test\"" => "scope = \"\"", "champ `verification.scope` vide");
refuse!(date_mal_formee, "date = \"2026-12-29\"" => "date = \"29/12/2026\"", "n'est pas une date AAAA-MM-JJ");
refuse!(date_impossible, "date = \"2026-12-29\"" => "date = \"2026-02-30\"", "n'est pas une date AAAA-MM-JJ");

// Champs inconnus et lecture.
refuse!(champ_inconnu_en_tete, "profile = \"smoke\"" => "profile = \"smoke\"\nprofil = \"smoke\"", "champ inconnu `profil`");
refuse!(champ_inconnu_dans_un_seuil, "basis = \"oracle\"" => "basis = \"oracle\"\nmarge = 2.0", "champ inconnu `marge`");
refuse!(champ_inconnu_dans_une_entree, "{ path =" => "{ chemin = \"x\", path =", "champ inconnu `chemin`");
refuse!(champ_obligatoire_absent, "proves = \"Un cas complet passe le contrôle.\"\n" => "", "champ obligatoire `proves` absent");
refuse!(aucune_metrique, "[[metric]]\nname = \"l1-height\"\ndescription = \"Erreur L1 sur la hauteur.\"\nunit = \"m\"\n\n\
    [[metric.threshold]]\nconfig = \"order1\"\nkind = \"max\"\nvalue = 0.5\njustification = \"Valeur de test.\"\nbasis = \"oracle\"\n" => "",
    "aucune métrique");

#[test]
fn mesure_avec_classe_non_negociable_refusee() {
    let text = edit(
        READY,
        "family = \"error-level\"\nclass = \"pre-registered\"",
        "family = \"measurement\"\nclass = \"non-negotiable\"",
    );
    assert_refused(
        &text,
        "la famille measurement exige la classe pre-registered",
    );
}

#[test]
fn identifiant_en_double_refuse() {
    let repo = Repo::new();
    repo.case(READY_ID, READY);
    repo.case("t01-cas-copie", READY);
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 1);
    assert!(
        run.stderr
            .contains("identifiant « t01-cas-pret » utilisé par plusieurs cas"),
        "{}",
        run.stderr
    );
}

#[test]
fn entree_manifeste_refusee_pour_un_cas_pret_quand_le_manifeste_existe() {
    let repo = Repo::new();
    repo.case(READY_ID, &edit(READY, FILE, "{ manifest = \"jeu\" }"));
    assert_eq!(
        repo.run(&["check"]).code,
        0,
        "sans data/manifest.toml, la forme seule est contrôlée"
    );
    repo.write("data/manifest.toml", "");
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 1);
    assert!(
        run.stderr.contains("son contrôle n'est pas encore écrit"),
        "{}",
        run.stderr
    );
}

#[test]
fn reference_exacte_sans_fichier_acceptee() {
    let text = edit(READY, "kind = \"analytic\"", "kind = \"exact\"");
    let repo = Repo::new();
    repo.case(READY_ID, &edit(&text, &format!("{FILE},"), ""));
    assert_eq!(repo.run(&["check"]).code, 0);
}

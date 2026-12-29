//! Une règle du format, un test qui la fait échouer : chaque test part du cas `READY`
//! verrouillé, qui passe, et n'y change qu'une chose. En-tête, référence, manifeste,
//! vérification et lecture.

#[macro_use]
mod common;
use common::*;

const MANIFEST_FILE: &str = "{ manifest = \"jeu\", path = \"a/b.tif\" }";

fn manifest_text(sha: &str) -> String {
    format!(
        "schema_version = 1\n[[dataset]]\nid = \"jeu\"\ntitle = \"t\"\n\
         file = [{{ path = \"a/b.tif\", bytes = 3, sha256 = \"{sha}\", url = \"u\" }}]\n"
    )
}

// En-tête.
refuse!(schema_autre_que_1, "schema = 1" => "schema = 2", "seule la valeur 1 existe");
refuse!(id_mal_forme, "id = \"t01-cas-pret\"" => "id = \"T01_cas\"", "ne suit pas la forme");
refuse!(id_different_du_dossier, "id = \"t01-cas-pret\"" => "id = \"t02-autre\"", "diffère du nom du dossier");
refuse!(titre_vide, "title = \"Cas prêt\"" => "title = \" \"", "champ `title` vide");
refuse!(titre_sur_deux_lignes, "title = \"Cas prêt\"" => "title = \"\"\"Cas\n\nprêt\"\"\"", "champ `title` sur plusieurs lignes");
refuse!(preuve_vide, "proves = \"Un cas complet passe le contrôle.\"" => "proves = \"\"", "champ `proves` vide");
refuse!(preuve_sur_deux_lignes, "proves = \"Un cas complet passe le contrôle.\"" => "proves = \"a\\nb\"", "champ `proves` sur plusieurs lignes");
refuse!(tiret_cadratin_dans_le_titre, "title = \"Cas prêt\"" => "title = \"Cas \u{2014} prêt\"", "ligne 3 : remplacez le tiret cadratin");
refuse!(tiret_cadratin_echappe_dans_une_chaine, "by = \"test\"" => "by = \"test \\u2014 validation\"",
    "champ `verification.by` : tiret cadratin dans la valeur");
refuse!(tiret_cadratin_echappe_dans_setup, "cells = [100, 200]" => "cells = [100, 200]\nnom = \"a\\u2014b\"",
    "champ `setup.nom` : tiret cadratin dans la valeur");
refuse!(setup_chaine_vide, "cells = [100, 200]" => "cells = [100, 200]\ncomment = \"\"", "`setup.comment` : attendu un scalaire");
refuse!(tiret_cadratin_dans_le_verificateur, "by = \"test\"" => "by = \"test \u{2014} validation\"", "remplacez le tiret cadratin");
refuse!(famille_inconnue, "family = \"error-level\"" => "family = \"errors\"", "champ `family` : valeur « errors »");
refuse!(classe_inconnue, "class = \"pre-registered\"" => "class = \"libre\"", "champ `class` : valeur « libre »");
refuse!(profil_inconnu, "profile = \"smoke\"" => "profile = \"logiciel\"", "champ `profile` : valeur « logiciel »");
refuse!(statut_inconnu, "status = \"ready\"" => "status = \"pret\"", "champ `status` : valeur « pret »");
refuse!(invariant_exact_exige_non_negociable, "family = \"error-level\"" => "family = \"exact-invariant\"",
    "exige la classe non-negotiable");
refuse!(convergence_exige_non_negociable, "family = \"error-level\"" => "family = \"convergence-order\"",
    "exige la classe non-negotiable");
refuse!(mesure_exige_pre_enregistre, "family = \"error-level\"\nclass = \"pre-registered\"" =>
    "family = \"measurement\"\nclass = \"non-negotiable\"", "la famille measurement exige la classe pre-registered");
refuse!(enveloppe_exige_pre_enregistre, "family = \"error-level\"\nclass = \"pre-registered\"" =>
    "family = \"intercode-envelope\"\nclass = \"non-negotiable\"", "exige la classe pre-registered");
refuse!(fiche_de_modele_absente, "models/m.md" => "models/absente.md", "docs/science/models/absente.md n'existe pas");
refuse!(fiche_de_modele_chemin_absolu, "model = \"docs/science/models/m.md\"" => "model = \"/etc/m.md\"", "forme canonique");
refuse!(requires_vide, "requires = [\"swe-2d\"]" => "requires = []", "champ `requires` vide");
refuse!(requires_mal_forme, "requires = [\"swe-2d\"]" => "requires = [\"SWE 2D\"]", "minuscules et tirets");
refuse!(retire_sans_raison, "status = \"ready\"" => "status = \"retired\"", "champ `retired_reason` absent");
refuse!(raison_sans_retrait, "status = \"ready\"" => "status = \"ready\"\nretired_reason = \"x\"",
    "alors que le cas n'est pas retiré");

// Paramètres [setup].
refuse!(setup_absent_pour_un_cas_pret, "[setup]\nfinal_time_s = 6.0\ncells = [100, 200]\n" => "", "table [setup] absente ou vide");
refuse!(setup_vide_pour_un_cas_pret, "final_time_s = 6.0\ncells = [100, 200]\n" => "", "table [setup] absente ou vide");
refuse!(setup_table_imbriquee, "cells = [100, 200]" => "cells = { x = 1 }", "`setup.cells` : attendu un scalaire");
refuse!(setup_tableau_vide, "cells = [100, 200]" => "cells = []", "`setup.cells` : attendu un scalaire");
refuse!(setup_tableau_de_tableaux, "cells = [100, 200]" => "cells = [[1], [2]]", "`setup.cells` : attendu un scalaire");
refuse!(setup_nombre_non_fini, "final_time_s = 6.0" => "final_time_s = nan", "`setup.final_time_s` : attendu un scalaire");
refuse!(setup_cle_mal_formee, "final_time_s = 6.0" => "FinalTime = 6.0", "`setup.FinalTime` : clé refusée");

// Référence.
refuse!(nature_de_reference_inconnue, "kind = \"analytic\"" => "kind = \"paper\"", "champ `reference.kind` : valeur « paper »");
refuse!(source_absente_pour_un_cas_pret, "source = \"cle2013\"\n" => "", "champ `reference.source` absent");
refuse!(source_inventee, "source = \"cle2013\"" => "source = \"inconnue\"", "aucune entrée « #### `inconnue` »");

#[test]
fn source_citee_hors_titre_refusee() {
    let repo = Repo::ready();
    repo.write(
        "docs/science/bibliography.md",
        "<!-- `cle2013` -->\nVoir `cle2013`.\n",
    );
    repo.add_all();
    assert_check_refuses(&repo, "aucune entrée « #### `cle2013` »");
}
refuse!(source_mal_formee, "source = \"cle2013\"" => "source = \"cle 2013\"", "n'est pas une clé bibliographique");
refuse!(note_sur_deux_lignes, "source = \"cle2013\"" => "source = \"cle2013\"\nnote = \"a\\n\\nb\"", "champ `reference.note` sur plusieurs lignes");
refuse!(reference_non_exacte_sans_fichier, &format!("  {FILE},\n") => "", "seule une référence exact de la famille exact-invariant");
refuse!(entree_sans_chemin, FILE => &format!("{{ sha256 = \"{REF_SHA}\" }}"), "path` absent");
refuse!(empreinte_mal_formee, "sha256 = \"4151" => "sha256 = \"XX51", "forme canonique : 64 caractères hexadécimaux en minuscules");
refuse!(empreinte_en_majuscules, REF_SHA => &REF_SHA.to_uppercase(), "forme canonique : 64 caractères hexadécimaux en minuscules");
refuse!(chemin_avec_point_initial, "path = \"validation/" => "path = \"./validation/", "forme canonique");
refuse!(empreinte_absente_pour_un_cas_pret, &format!(", sha256 = \"{REF_SHA}\"") => "", "sha256` absent");
refuse!(fichier_de_reference_absent, "references/ref.txt" => "references/absent.txt", "n'existe pas");

#[test]
fn bibliographie_absente_refusee() {
    let repo = Repo::ready();
    std::fs::remove_file(repo.dir.join("docs/science/bibliography.md")).unwrap();
    assert_check_refuses(
        &repo,
        "docs/science/bibliography.md n'existe pas ; un cas prêt cite sa source",
    );
}

// Manifeste des données (fichiers hors Git).
refuse!(manifeste_absent_refuse_un_cas_pret, FILE => MANIFEST_FILE, "data/manifest.toml absent");
refuse!(manifeste_avec_empreinte, FILE => &format!("{{ manifest = \"jeu\", path = \"a/b.tif\", sha256 = \"{REF_SHA}\" }}"),
    "retirez sha256");
refuse!(manifeste_identifiant_mal_forme, FILE => "{ manifest = \"Jeu Lourd\", path = \"a/b.tif\" }", "n'est pas un identifiant de jeu");

fn with_manifest(entry: &str, manifest: &str) -> Repo {
    let repo = Repo::ready();
    repo.write("data/manifest.toml", manifest);
    repo.add_all();
    repo.case(READY_ID, &edit(READY, FILE, entry));
    repo
}

#[test]
fn manifeste_jeu_inconnu_refuse() {
    let repo = with_manifest(
        "{ manifest = \"autre\", path = \"a/b.tif\" }",
        &manifest_text(REF_SHA),
    );
    assert_check_refuses(&repo, "le jeu « autre » ne figure pas");
}

#[test]
fn manifeste_fichier_inconnu_refuse() {
    let repo = with_manifest(
        "{ manifest = \"jeu\", path = \"a/c.tif\" }",
        &manifest_text(REF_SHA),
    );
    assert_check_refuses(
        &repo,
        "le fichier a/c.tif ne figure pas dans le jeu « jeu »",
    );
}

#[test]
fn manifeste_empreinte_mal_formee_refusee() {
    let repo = with_manifest(MANIFEST_FILE, &manifest_text("abc"));
    assert_check_refuses(&repo, "contrôlée par scripts/fetch_data.sh --check");
}

#[test]
fn manifeste_complet_accepte() {
    let repo = with_manifest(MANIFEST_FILE, &manifest_text(REF_SHA));
    assert_eq!(repo.run(&["lock"]).code, 0);
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
}

// Vérification.
refuse!(verification_absente, "[verification]\nby = \"test\"\nmodel = \"aucun\"\ndate = \"2026-12-29\"\n\
    covers = [\"format\", \"reference\", \"thresholds\", \"parameters\"]\n" => "", "bloc [verification] absent");
refuse!(verification_champ_absent, "by = \"test\"\n" => "", "champ `verification.by` absent");
refuse!(verification_champ_vide, "model = \"aucun\"" => "model = \"\"", "champ `verification.model` vide");
refuse!(date_mal_formee, "date = \"2026-12-29\"" => "date = \"29/12/2026\"", "n'est pas une date AAAA-MM-JJ");
refuse!(date_impossible, "date = \"2026-12-29\"" => "date = \"2026-02-30\"", "n'est pas une date AAAA-MM-JJ");
refuse!(covers_absent, "covers = [\"format\", \"reference\", \"thresholds\", \"parameters\"]\n" => "", "champ `verification.covers` absent");
refuse!(covers_incomplet, "covers = [\"format\", \"reference\", \"thresholds\", \"parameters\"]" => "covers = [\"format\"]",
    "il manque reference, thresholds, parameters");
refuse!(covers_valeur_inconnue, "\"parameters\"]" => "\"parameters\", \"tout\"]", "valeur « tout » inconnue");
refuse!(covers_vide, "covers = [\"format\", \"reference\", \"thresholds\", \"parameters\"]" => "covers = []", "covers` vide");
refuse!(scope_n_existe_plus, "covers = [" => "scope = \"format\"\ncovers = [", "champ inconnu `scope`");

// Champs inconnus et lecture.
refuse!(champ_inconnu_en_tete, "profile = \"smoke\"" => "profile = \"smoke\"\nprofil = \"smoke\"", "champ inconnu `profil`");
refuse!(champ_inconnu_dans_un_seuil, "basis = \"oracle\"" => "basis = \"oracle\"\nmarge = 2.0", "champ inconnu `marge`");
refuse!(champ_inconnu_dans_une_entree, "{ path =" => "{ chemin = \"x\", path =", "champ inconnu `chemin`");
refuse!(champ_obligatoire_absent, "proves = \"Un cas complet passe le contrôle.\"\n" => "", "champ obligatoire `proves` absent");

#[test]
fn identifiant_en_double_refuse() {
    let repo = Repo::ready();
    repo.case("t01-cas-copie", READY);
    assert_check_refuses(
        &repo,
        "identifiant « t01-cas-pret » utilisé par plusieurs cas",
    );
}

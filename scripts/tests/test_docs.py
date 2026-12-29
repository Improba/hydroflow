"""Témoins du contrôle documentaire dans de petits dépôts Git."""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CHECK = ROOT / "scripts/check_docs.py"
PRODUCT = "docs/PRODUCT.md"
INDEX = "docs/README.md"
GUIDE = "docs/guide.md"
REPORT = "docs/preuves/rapport (essai).md"
MODEL = "docs/science/models/canal.md"
BIBLIOGRAPHY = "docs/science/bibliography.md"
IDENTIFIER = "-".join(("F", "2D", "001"))
HEADER = (
    "| Identifiant | Fonctionnalité | Statut | Phase | Surfaces | Preuve | Détail |\n"
    "| --- | --- | --- | --- | --- | --- | --- |\n"
)


def row(identifier=IDENTIFIER, status="prévu", phase="D4a", proof="Test prévu"):
    return f"| {identifier} | Ouvrir une étude | {status} | {phase} | CLI | {proof} | |\n"


class DocumentationTests(unittest.TestCase):
    def setUp(self):
        work = ROOT / ".work"
        work.mkdir(exist_ok=True)
        directory = tempfile.TemporaryDirectory(prefix="test-docs-", dir=work)
        self.addCleanup(directory.cleanup)
        self.repository = Path(directory.name)
        self.git("init", "--quiet")
        self.write(INDEX, "[Catalogue](PRODUCT.md)\n[Guide](guide.md)\n")
        self.write(PRODUCT, "# Catalogue\n\n" + HEADER + row())
        self.write(GUIDE, "[Rapport](preuves/rapport%20%28essai%29.md#résultats)\n[Retour](README.md)\n")
        self.write(REPORT, "# Résultats\n\n## Cas type\n\n## Cas type\n")
        self.git("add", "--", ".")

    def git(self, *args):
        subprocess.run(["git", *args], cwd=self.repository, check=True, capture_output=True)

    def write(self, name, content):
        path = self.repository / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")

    def run_check(self):
        return subprocess.run(
            [sys.executable, "-B", str(CHECK)],
            cwd=self.repository,
            capture_output=True,
            encoding="utf-8",
        )

    def assert_rejected(self, message):
        result = self.run_check()
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn(message, result.stdout)

    def test_valid_transitive_index(self):
        self.write(GUIDE, f"""[Rapport][résultats]
[Retour](README.md)
[Un doublon](<preuves/rapport (essai).md#cas-type-1>)
<a id="accueil"></a>
[Accueil](#accueil)
`[Exemple](fictif.md)`
~~~
[Exemple](fictif.md)
~~~
<!-- [Exemple](fictif.md) -->

[résultats]: <preuves/rapport (essai).md#r%C3%A9sultats>
""")
        result = self.run_check()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_rejects_broken_link_in_unstaged_edit(self):
        self.write(GUIDE, "[Introuvable](inconnu.md)\n")
        self.assert_rejected("docs/guide.md:1: lien local cassé")

    def test_requires_visible_model_verification(self):
        self.write(INDEX, "[Catalogue](PRODUCT.md)\n[Guide](guide.md)\n[Canal](science/models/canal.md)\n")
        self.write(MODEL, "# Canal\n")
        self.git("add", "--", MODEL)
        for line in ("", "Vérification : ", "<!-- Vérification : essai -->", "~~~\nVérification : x\n~~~"):
            with self.subTest(line=line):
                self.write(MODEL, "# Canal\n" + line + "\n")
                self.assert_rejected(f"{MODEL}: ligne de vérification")
        self.write(MODEL, "# Canal\nVérification : essai de référence.\n")
        result = self.run_check()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_requires_status_per_bibliography_entry_and_claim(self):
        self.write(INDEX, "[Catalogue](PRODUCT.md)\n[Guide](guide.md)\n[Biblio](science/bibliography.md)\n")
        self.write(BIBLIOGRAPHY, "# Bibliographie\n")
        self.git("add", "--", BIBLIOGRAPHY)
        sections = "#### `a`\n{status}\n#### `b`\n- **Statut** : hypothèse.\n"
        invalid = ("", "- **Statut** : ", "- **Statut** : inventé", "~~~\n- **Statut** : hypothèse\n~~~")
        for status in invalid:
            with self.subTest(status=status):
                self.write(BIBLIOGRAPHY, sections.format(status=status))
                self.assert_rejected(f"{BIBLIOGRAPHY}:1: statut")
        valid = sections.format(status="- **Statut** : source consultée (résumé).")
        for header in ("Clé", "Affirmation"):
            table = f"\n| {header} | Référence | Statut |\n|---|---|---|\n| `c` | source consultée |"
            self.write(BIBLIOGRAPHY, valid + table + " |\n")
            self.assert_rejected(f"{BIBLIOGRAPHY}:8: statut")
            self.write(BIBLIOGRAPHY, valid + table + " dérivation recoupée |\n")
            result = self.run_check()
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_rejects_broken_local_anchor(self):
        self.write(GUIDE, "# Sommaire\n\n[Introuvable](#inconnue)\n")
        self.assert_rejected("docs/guide.md:3: ancre locale introuvable")

    def test_rejects_link_to_untracked_file(self):
        self.write(GUIDE, "[Non suivi](non-suivi.md)\n")
        self.write("docs/non-suivi.md", "# Non suivi\n")
        self.assert_rejected("docs/guide.md:1: lien local cassé")

    def test_rejects_file_missing_from_index(self):
        self.write(INDEX, "[Catalogue](PRODUCT.md)\n[Dossier](preuves/)\n")
        self.assert_rejected(f"{REPORT}: fichier inaccessible")

    def test_unused_reference_does_not_index_file(self):
        self.write(GUIDE, "[rapport]: <preuves/rapport (essai).md>\n")
        self.assert_rejected(f"{REPORT}: fichier inaccessible")

    def test_rejects_invalid_catalogue_rows(self):
        for invalid_row, message in (
            (row(identifier=IDENTIFIER[:-1]), "identifiant mal formé"),
            (row() + row(), "identifiant en double"),
            (row(status="officiel"), "statut hors vocabulaire"),
            (row(phase="D9"), "phase hors vocabulaire"),
        ):
            with self.subTest(message=message):
                self.write(PRODUCT, HEADER + invalid_row)
                self.assert_rejected(message)

    def test_requires_valid_link_to_proof(self):
        for proof in (
            "", "Témoignage", "[Rapport](absent.md)", "[Dossier](preuves/)", "[Ancre](#absente)",
            "`[Guide](guide.md)`",
        ):
            with self.subTest(proof=proof):
                self.write(PRODUCT, HEADER + row(status="livré", proof=proof))
                self.assert_rejected("preuve liée valide requise")
        proof = "[Rapport](preuves/rapport%20%28essai%29.md)"
        self.write(PRODUCT, HEADER + row(status="livré", proof=proof))
        result = self.run_check()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_rejects_unknown_feature_in_tracked_scripts_and_tests(self):
        unknown = "-".join(("F", "TEMOIN", "999"))
        for path in ("scripts/exemple.py", "scripts/tests/données sans extension"):
            with self.subTest(path=path):
                self.write(path, f"# {unknown}\n")
                self.git("add", "--", path)
                self.assert_rejected(f"{path}:1: identifiant absent du catalogue : {unknown}")
                self.write(path, f"# {IDENTIFIER}\n")
        result = self.run_check()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()

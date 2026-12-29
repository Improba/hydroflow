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
    "| Identifier | Feature | Status | Phase | Surfaces | Evidence | Details |\n"
    "| --- | --- | --- | --- | --- | --- | --- |\n"
)


def row(identifier=IDENTIFIER, status="planned", phase="D4a", proof="Planned test"):
    return f"| {identifier} | Open a study | {status} | {phase} | CLI | {proof} | |\n"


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
        for line in ("", "Verification : ", "<!-- Verification : essai -->", "~~~\nVerification : x\n~~~"):
            with self.subTest(line=line):
                self.write(MODEL, "# Canal\n" + line + "\n")
                self.assert_rejected(f"{MODEL}: missing or empty verification")
        self.write(MODEL, "# Canal\nVerification : essai de référence.\n")
        result = self.run_check()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_requires_status_per_bibliography_entry_and_claim(self):
        self.write(INDEX, "[Catalogue](PRODUCT.md)\n[Guide](guide.md)\n[Biblio](science/bibliography.md)\n")
        self.write(BIBLIOGRAPHY, "# Bibliographie\n")
        self.git("add", "--", BIBLIOGRAPHY)
        sections = "#### `a`\n{status}\n#### `b`\n- **Status** : hypothesis.\n"
        invalid = ("", "- **Status** : ", "- **Status** : inventé", "~~~\n- **Status** : hypothesis\n~~~")
        for status in invalid:
            with self.subTest(status=status):
                self.write(BIBLIOGRAPHY, sections.format(status=status))
                self.assert_rejected(f"{BIBLIOGRAPHY}:1: missing or unknown status")
        valid = sections.format(status="- **Status** : source consulted (résumé).")
        for header in ("Key", "Claim"):
            table = f"\n| {header} | Référence | Status |\n|---|---|---|\n| `c` | source consulted |"
            self.write(BIBLIOGRAPHY, valid + table + " |\n")
            self.assert_rejected(f"{BIBLIOGRAPHY}:8: missing or unknown status")
            self.write(BIBLIOGRAPHY, valid + table + " cross-checked derivation |\n")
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
            (row(identifier=IDENTIFIER[:-1]), "malformed identifier"),
            (row() + row(), "duplicate identifier"),
            (row(status="official"), "unknown status"),
            (row(phase="D9"), "unknown phase"),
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
                self.write(PRODUCT, HEADER + row(status="delivered", proof=proof))
                self.assert_rejected("valid evidence link required")
        proof = "[Rapport](preuves/rapport%20%28essai%29.md)"
        self.write(PRODUCT, HEADER + row(status="delivered", proof=proof))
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

"""Témoins des liens au produit et aux parcours, y compris les pages hors index."""

import unittest
from pathlib import PurePosixPath
from types import SimpleNamespace

from scripts.check_docs import mockups, reachability

ENTRY = mockups.PAGES / "index.html"
OTHER = mockups.PAGES / "resultats.html"
FEATURE = "-".join(("F", "STU", "001"))


class MockupTests(unittest.TestCase):
    def setUp(self):
        self.features = f'<meta name="hydroflow:lignes" content="{FEATURE}">'
        self.step = '<meta name="hydroflow:parcours" content="P1 étape 2">'
        self.repository = SimpleNamespace(files={
            ENTRY: f"<head>{self.features}{self.step}</head>",
            OTHER: "",
            mockups.JOURNEYS: "## P1. Étude\n| 2 | Résultats |\n## Autre\n| 3 | Exemple |",
        })

    def errors(self, head):
        self.repository.files[OTHER] = f"<head>{head}</head>"
        return list(mockups.check(self.repository, {FEATURE}))

    def test_requires_both_references_on_each_page(self):
        self.assertEqual(self.errors(self.features + self.step), [])
        self.assertEqual(len(self.errors("")), 2)
        self.assertIn("renvoi au catalogue", self.errors(self.step)[0])
        self.assertIn("renvoi à un parcours", self.errors(self.features)[0])
        self.assertEqual(len(self.errors(f"<!-- {self.features}{self.step} -->")), 2)

    def test_checks_every_feature_and_step(self):
        unknown = self.features.replace(FEATURE, FEATURE + " autre")
        self.assertIn("invalide", self.errors(unknown + self.step)[0])
        for route in ("P1 étape 3", "P2 étape 2", "P1 étape 2, P1 étape 9"):
            self.assertIn("inconnue", self.errors(self.features + self.step.replace("P1 étape 2", route))[0])

    def test_entry_and_markdown_must_be_reachable(self):
        note = PurePosixPath("docs/design/mockups/README.md")
        self.repository.files[note] = "# Note"
        links = SimpleNamespace(destinations={reachability.INDEX: {mockups.JOURNEYS}})
        self.assertEqual(len(list(reachability.check(self.repository, links))), 2)
        links.destinations[reachability.INDEX].update({ENTRY, note})
        self.assertEqual(list(reachability.check(self.repository, links)), [])

"""Check product and journey links, including pages outside the index."""

import unittest
from pathlib import PurePosixPath
from types import SimpleNamespace

from scripts.check_docs import mockups, reachability

ENTRY = mockups.PAGES / "index.html"
OTHER = mockups.PAGES / "results.html"
FEATURE = "-".join(("F", "STU", "001"))


class MockupTests(unittest.TestCase):
    def setUp(self):
        self.features = f'<meta name="hydroflow:lignes" content="{FEATURE}">'
        self.step = '<meta name="hydroflow:parcours" content="P1 step 2">'
        self.repository = SimpleNamespace(files={
            ENTRY: f"<head>{self.features}{self.step}</head>",
            OTHER: "",
            mockups.JOURNEYS: "## P1. Study\n| 2 | Results |\n## Other\n| 3 | Example |",
        })

    def errors(self, head):
        self.repository.files[OTHER] = f"<head>{head}</head>"
        return list(mockups.check(self.repository, {FEATURE}))

    def test_requires_both_references_on_each_page(self):
        self.assertEqual(self.errors(self.features + self.step), [])
        self.assertEqual(len(self.errors("")), 2)
        self.assertIn("catalogue reference", self.errors(self.step)[0])
        self.assertIn("journey reference", self.errors(self.features)[0])
        self.assertEqual(len(self.errors(f"<!-- {self.features}{self.step} -->")), 2)

    def test_checks_every_feature_and_step(self):
        unknown = self.features.replace(FEATURE, FEATURE + " other")
        self.assertIn("invalid", self.errors(unknown + self.step)[0])
        for route in ("P1 step 3", "P2 step 2", "P1 step 2, P1 step 9"):
            self.assertIn("unknown", self.errors(self.features + self.step.replace("P1 step 2", route))[0])

    def test_entry_and_markdown_must_be_reachable(self):
        note = PurePosixPath("docs/design/mockups/README.md")
        self.repository.files[note] = "# Note"
        links = SimpleNamespace(destinations={reachability.INDEX: {mockups.JOURNEYS}})
        self.assertEqual(len(list(reachability.check(self.repository, links))), 2)
        links.destinations[reachability.INDEX].update({ENTRY, note})
        self.assertEqual(list(reachability.check(self.repository, links)), [])

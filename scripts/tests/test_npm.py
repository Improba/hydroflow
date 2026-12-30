"""Negative controls for npm dependencies, including optional packages."""

import unittest
from scripts.check_npm import verify


class NpmLock(unittest.TestCase):
    def test_locked_packages(self):
        entry = {
            "resolved": "https://registry.npmjs.org/example/-/example-1.0.0.tgz",
            "integrity": "sha512-test",
            "license": "MIT",
            "optional": True,
        }
        lock = {"lockfileVersion": 3, "packages": {"": {}, "node_modules/example": entry}}
        self.assertEqual(verify(lock), 1)
        for key, bad in (
            ("license", None),
            ("license", "GPL-3.0-only"),
            ("license", "MPL-2.0"),
            ("license", "MIT AND GPL-3.0-only"),
            ("integrity", ""),
            ("resolved", "file:local"),
        ):
            with self.subTest(key=key, bad=bad):
                original = entry[key]
                entry[key] = bad
                with self.assertRaises(ValueError):
                    verify(lock)
                entry[key] = original

    def test_empty_lock(self):
        with self.assertRaises(ValueError):
            verify({"lockfileVersion": 3})

    def test_map_trial_is_scoped_to_the_reviewed_lock(self):
        from pathlib import Path
        from scripts.check_npm import TRIAL, check_lock

        content = Path(TRIAL).read_bytes()
        self.assertGreater(check_lock(TRIAL, content), 0)
        with self.assertRaisesRegex(ValueError, "changed Giro3D"):
            check_lock(TRIAL, content + b" ")
        with self.assertRaisesRegex(ValueError, "unapproved licence"):
            check_lock("front/package-lock.json", content)

    def test_map_production_terms_do_not_transfer_to_other_locks(self):
        import json
        from pathlib import Path
        from scripts.check_npm import MAP_TERMS, STUDIO, TRIAL, check_lock

        content = Path(STUDIO).read_bytes()
        with self.assertRaisesRegex(ValueError, "unapproved licence"):
            check_lock("another/package-lock.json", content)
        document = json.loads(content)
        trial = json.loads(Path(TRIAL).read_bytes())
        for path, terms in MAP_TERMS.items():
            entry = document["packages"][path]
            self.assertEqual(entry["license"], terms)
            for key in ("version", "resolved", "integrity"):
                self.assertEqual(entry[key], trial["packages"][path][key])
            with self.subTest(path=path):
                changed = content.replace(entry["integrity"].encode(), b"sha512-unreviewed")
                with self.assertRaisesRegex(ValueError, "unapproved licence"):
                    check_lock(STUDIO, changed)
        self.assertEqual(check_lock(STUDIO, content), len(document["packages"]) - 1)

"""Reject unreviewed changes without fetching CUDA dependencies."""

import tomllib
import unittest

from scripts.check_accelerator import CUDA, ROOT, check


class AcceleratorPolicy(unittest.TestCase):
    def setUp(self):
        self.manifest = (CUDA / "Cargo.toml").read_bytes()
        self.lock = (CUDA / "Cargo.lock").read_bytes()
        self.workspace = tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]
        self.allowed = tomllib.loads((ROOT / "deny.toml").read_text())["licenses"]["allow"]

    def test_rejects_accelerator_in_root_lock(self):
        for name in ("hydroflow-gpu", "cudarc"):
            with self.subTest(name=name), self.assertRaisesRegex(ValueError, "root CPU workspace"):
                check(self.manifest, self.lock, [*self.workspace, {"name": name}], self.allowed)

    def test_pins_both_files(self):
        for manifest, lock in ((self.manifest + b"\n", self.lock), (self.manifest, self.lock + b"\n")):
            with self.assertRaisesRegex(ValueError, "changed CUDA"):
                check(manifest, lock, self.workspace, self.allowed)

    def test_requires_shared_packages_to_remain_reviewed(self):
        with self.assertRaisesRegex(ValueError, "requires CUDA dependency review"):
            check(self.manifest, self.lock, [], self.allowed)

    def test_rejects_unapproved_choices(self):
        with self.assertRaisesRegex(ValueError, "bytemuck"):
            check(self.manifest, self.lock, self.workspace, [])

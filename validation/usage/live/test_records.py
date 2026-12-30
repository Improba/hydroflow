"""Public archive controls. Run locally with prebuilt CLI and worker binaries."""

import shutil
import tempfile
import unittest
from pathlib import Path

from archive import Archive, REPO, physical_inputs, read_json, run_study, sha256, write_json
from bridge_archive import reading
from records import capture, check_run, preflight


def copy_publication(archive, root):
    return shutil.copytree(archive.path, root / archive.id)


def amend_study(path, change):
    """Model an incorrect but internally consistent archive inventory."""
    file = path / "study.resolved.json"
    manifest_file = path / "manifest.json"
    study = read_json(file)
    change(study)
    write_json(file, study)
    manifest = read_json(manifest_file)
    manifest["resolved_study_sha256"] = sha256(file)
    manifest["terrain_metadata"] = study["domain"]["terrain_metadata"]
    entry = next(item for item in manifest["artefacts"] if item["path"] == file.name)
    entry.update(sha256=manifest["resolved_study_sha256"], size_bytes=file.stat().st_size)
    write_json(manifest_file, manifest)


def change_bed(study):
    domain = study["domain"]
    domain["terrain"]["elevation_m"][0] += 1
    domain["terrain_metadata"]["bed"]["description"] = "Different assumed bed"


def change_mask(study, mode):
    domain = study["domain"]
    mask = domain["exclusion_mask"]
    if mode == "missing":
        del domain["exclusion_mask"]
    elif mode == "incomplete":
        mask["excluded"].pop()
    elif mode == "registration":
        mask["registration"] = {"kind": "unverified", "reason": "Unknown alignment"}
    elif mode == "outside":
        mask["excluded"][0] = not mask["excluded"][0]
    else:
        mask["excluded"][11 * 60 + 34] = True
        if mode == "boundary":
            domain["probes"][0]["point"]["easting_m"] = 700170


class ArchiveControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        work = REPO / ".work/records"
        work.mkdir(parents=True, exist_ok=True)
        temporary = tempfile.TemporaryDirectory(dir=work)
        cls.addClassCleanup(temporary.cleanup)
        cls.workspace = Path(temporary.name)
        cls.fixture_dir = cls.workspace / "first-study"
        cls.fixture_dir.mkdir()
        cls.fixture = preflight("first-study", cls.fixture_dir)
        cls.references = {
            label: Archive(cls.fixture_dir / "runs" / pin["run_id"])
            for label, pin in cls.fixture["pins"].items()
        }
        fresh = cls.workspace / "fresh"
        fresh.mkdir()
        alternate = cls.references["copy"].study.copy()
        alternate["name"] = "My bridge variant"
        variant_path = cls.workspace / "named-copy.json"
        write_json(variant_path, alternate)
        cls.fresh = {
            "original": run_study(fresh, cls.fixture_dir / "studies/original.json"),
            "copy": run_study(fresh, variant_path),
        }

    def attempt(self):
        temporary = tempfile.TemporaryDirectory(dir=self.workspace)
        self.addCleanup(temporary.cleanup)
        return Path(temporary.name)

    def test_fresh_archives_keep_variant_name_and_immutable_original(self):
        root = self.attempt()
        saved = root / ".studio-studies"
        saved.mkdir()
        for archive in self.fresh.values():
            copy_publication(archive, root)
        variant = self.fresh["copy"]
        write_json(saved / f"{variant.study_sha}.json", variant.study)
        state = capture("first-study", self.fixture_dir, root)
        self.assertEqual(set(state["runs"]), {"original", "copy"})
        self.assertEqual(state["original_study"], self.references["original"].study)
        self.assertEqual(state["runs"]["copy"]["study_id"], self.fixture["pins"]["copy"]["study_id"])
        self.assertNotEqual(state["runs"]["copy"]["resolved_study_sha256"], self.references["copy"].study_sha)
        original = self.fresh["original"]
        write_json(saved / f"{original.study_sha}.json", variant.study)
        state = capture("first-study", self.fixture_dir, root)
        self.assertFalse(state["runs"])
        self.assertIn("saved original differs", " ".join(state["archive_errors"]))

    def test_prepared_run_ids_cannot_be_submitted_as_new_runs(self):
        root = self.attempt()
        for archive in self.references.values():
            copy_publication(archive, root)
        state = capture("first-study", self.fixture_dir, root)
        self.assertFalse(state["runs"])
        self.assertEqual(sum("stale reference run ID" in error for error in state["archive_errors"]), 2)

    def test_missing_or_damaged_run_cannot_pass(self):
        root = self.attempt()
        state = capture("first-study", self.fixture_dir, root)
        self.assertFalse(state["runs"])
        self.assertIn("missing verified archives", " ".join(state["archive_errors"]))
        path = copy_publication(self.fresh["original"], root)
        (path / "fields/depth/c/0/0/0").unlink()
        state = capture("first-study", self.fixture_dir, root)
        self.assertFalse(state["runs"])
        self.assertIn("missing or unlisted archive records", " ".join(state["archive_errors"]))

    def test_common_bed_substitution_violates_both_pins(self):
        changed = {}
        root = self.attempt()
        for label, archive in self.fresh.items():
            path = copy_publication(archive, root)
            amend_study(path, change_bed)
            modified = Archive(path)
            changed[label] = physical_inputs(modified.study)
            with self.assertRaisesRegex(ValueError, "unexpected study_id"):
                check_run("first-study", self.fixture, label, modified)
        left, right = changed["original"], changed["copy"]
        self.assertEqual([key for key, value in left.items() if right[key] != value], ["incoming_flow"])

    def test_reading_checks_each_runs_own_registered_mask(self):
        original = self.references["original"]
        self.assertEqual(reading(original, self.fixture)["mask"]["run_id"], original.id)
        cases = {
            "missing": "unverified bridge mask: missing",
            "incomplete": "unverified bridge mask: incomplete grid",
            "registration": "unverified bridge mask: registration",
            "inside": "excluded bridge probe",
            "boundary": "excluded bridge probe",
            "outside": "bridge mask differs from pinned inputs",
        }
        for scenario, reason in cases.items():
            with self.subTest(scenario=scenario):
                path = copy_publication(self.references["copy"], self.attempt())
                amend_study(path, lambda study: change_mask(study, scenario))
                with self.assertRaisesRegex(ValueError, reason):
                    reading(Archive(path), self.fixture)

    def test_real_reference_copies_and_quality(self):
        for mission in ("bridge-peak", "compare-depths", "bed-source", "review-quality"):
            with self.subTest(mission=mission):
                directory = self.attempt()
                fixture = preflight(mission, directory)
                root = self.attempt()
                for pin in fixture["pins"].values():
                    copy_publication(Archive(directory / "runs" / pin["run_id"]), root)
                state = capture(mission, directory, root)
                self.assertEqual(state["runs"], fixture["reference"]["runs"])
                if mission == "review-quality":
                    quality = state["runs"]["original"]
                    self.assertEqual(quality["raw_state"], "failed")
                    self.assertEqual(quality["raw_quality"], "unconverged")
                    self.assertEqual(quality["step_count"], quality["step_limit"])
                    self.assertEqual(quality["failed_check"], "accepted_step_limit")


if __name__ == "__main__":
    unittest.main()

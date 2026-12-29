"""Témoins de la récupération des données : aucun accès au réseau."""

import contextlib
import hashlib
import io
import sys
import tempfile
import tomllib
import unittest
import urllib.error
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import fetch_data

CONTENT = b"terrain" * 100
DIGEST = hashlib.sha256(CONTENT).hexdigest()
MANIFEST = """schema_version = 1
[[dataset]]
id = "essai"
default = true
title = "Terrain d'essai"
source = "Producteur"
license = "Licence Ouverte 2.0"
license_url = "https://example.test/licence"
attribution = "Producteur, 2026"
retrieved = "2026-12-29"
[[dataset.file]]
path = "essai/a.tif"
url = "https://data.geopf.fr/a"
bytes = 700
sha256 = "{digest}"
"""
ARCHIVE_MANIFEST = MANIFEST.replace("https://data.geopf.fr/a", "https://zenodo.org/archive.zip") + (
    'archive_member = "Package1/a.tif"\n'
)


class FetchData(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.cache = self.root / "cache"
        self.target = self.cache / "essai" / "a.tif"
        self.calls = 0
        self.body = CONTENT
        self.write(MANIFEST.format(digest=DIGEST))

    def write(self, text):
        self.manifest = self.root / "manifest.toml"
        self.manifest.write_text(text, encoding="utf-8")

    def opener(self, request, timeout):
        self.calls += 1
        return io.BytesIO(self.body)

    def run_tool(self, *arguments, opener=None):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = fetch_data.run(
                [*arguments, "--manifest", str(self.manifest), "--cache", str(self.cache)],
                opener or self.opener, pause=0)
        return code, output.getvalue()

    def refused(self, old, new, message):
        text = MANIFEST.format(digest=DIGEST)
        self.assertIn(old, text)
        self.write(text.replace(old, new))
        with self.assertRaisesRegex(fetch_data.DataError, message):
            self.run_tool("--lint")

    def test_fetch_then_check_then_reuse(self):
        self.assertEqual(self.run_tool()[0], 0)
        self.assertEqual(self.target.read_bytes(), CONTENT)
        self.assertEqual(self.run_tool("--check")[0], 0)
        self.assertEqual(self.run_tool()[0], 0)
        self.assertEqual(self.calls, 1)

    def test_wrong_digest_in_manifest_fails_check(self):
        self.run_tool()
        self.write(MANIFEST.format(digest="0" * 64))
        code, output = self.run_tool("--check")
        self.assertEqual(code, 1)
        self.assertIn("empreinte", output)

    def test_missing_file_fails_check(self):
        self.assertEqual(self.run_tool("--check")[0], 1)

    def test_archive_check_accepts_members_and_detects_same_size_corruption(self):
        self.write(ARCHIVE_MANIFEST.format(digest=DIGEST))
        self.target.parent.mkdir(parents=True)
        self.target.write_bytes(CONTENT)
        self.assertEqual(self.run_tool("--check", "essai")[0], 0)
        self.target.write_bytes(b"!" + CONTENT[1:])
        code, output = self.run_tool("--check", "essai")
        self.assertEqual(code, 1)
        self.assertIn("empreinte", output)
        self.assertEqual(self.calls, 0)

    def test_archive_members_require_explicit_staging(self):
        self.write(ARCHIVE_MANIFEST.format(digest=DIGEST))
        code, output = self.run_tool("essai")
        self.assertEqual(code, 1)
        self.assertIn("Stage the archived member", output)
        self.assertFalse(self.cache.exists())
        self.assertEqual(self.calls, 0)

    def test_archive_manifest_rejects_unsafe_member_path(self):
        self.write(ARCHIVE_MANIFEST.format(digest=DIGEST).replace("Package1/a.tif", "../a.tif"))
        with self.assertRaisesRegex(fetch_data.DataError, "invalid archive member path"):
            self.run_tool("--lint")

    def test_stage_only_original_requires_local_copy(self):
        manifest = MANIFEST.replace("https://data.geopf.fr/a", "https://zenodo.org/archive.zip")
        self.write(manifest.format(digest=DIGEST) + "stage_only = true\n")
        code, output = self.run_tool("essai")
        self.assertEqual(code, 1)
        self.assertIn("Stage the original file", output)
        self.assertFalse(self.cache.exists())
        self.target.parent.mkdir(parents=True)
        self.target.write_bytes(CONTENT)
        self.assertEqual(self.run_tool("--check", "essai")[0], 0)
        self.assertEqual(self.calls, 0)

    def test_stage_only_requires_boolean(self):
        self.refused("bytes = 700", 'bytes = 700\nstage_only = "true"', "stage_only must be a boolean")

    def test_changed_source_keeps_previous_file(self):
        self.run_tool()
        self.write(MANIFEST.format(digest="0" * 64))
        code, output = self.run_tool()
        self.assertEqual(code, 1)
        self.assertIn("producteur", output)
        self.assertEqual(self.target.read_bytes(), CONTENT)
        self.assertEqual([path.name for path in self.target.parent.iterdir()], ["a.tif"])

    def test_oversized_answer_is_refused(self):
        self.body = CONTENT + b"x"
        code, output = self.run_tool()
        self.assertEqual(code, 1)
        self.assertIn("plus longue", output)
        self.assertFalse(self.target.exists())

    def test_transient_failure_is_retried(self):
        def flaky(request, timeout):
            self.calls += 1
            if self.calls == 1:
                raise urllib.error.URLError("coupure")
            return io.BytesIO(CONTENT)
        self.assertEqual(self.run_tool(opener=flaky)[0], 0)
        self.assertEqual(self.calls, 2)

    def test_definitive_failure_is_not_retried(self):
        def missing(request, timeout):
            self.calls += 1
            raise urllib.error.HTTPError(request.full_url, 404, "absent", {}, None)
        self.assertEqual(self.run_tool(opener=missing)[0], 1)
        self.assertEqual(self.calls, 1)

    def test_doubtful_manifests_are_refused(self):
        self.refused('license = "Licence Ouverte 2.0"\n', "", "license")
        self.refused("essai/a.tif", "../a.tif", "hors du cache")
        self.refused("https://data.geopf.fr/a", "https://example.test/a", "autorisés")
        self.refused("https://data.geopf.fr/a", "https://zenodo.org/archive.zip", "autorisés")
        self.refused("https://data.geopf.fr/a", "http://data.geopf.fr/a", "autorisés")
        self.refused("bytes = 700", 'bytes = "700"', "taille")
        self.refused(DIGEST, "abc", "mal formée")
        self.refused("schema_version = 1", "schema_version = 2", "schema_version")

    def test_redirect_outside_the_list_is_refused(self):
        with self.assertRaisesRegex(fetch_data.DataError, "redirection"):
            fetch_data.SameHostRedirect().redirect_request(
                None, None, 302, "", {}, "https://example.test/a")

    def test_symbolic_links_are_refused(self):
        outside = self.root / "outside"
        outside.mkdir()
        (outside / "a.tif").write_bytes(CONTENT)
        self.cache.mkdir()
        self.target.parent.symlink_to(outside)
        for arguments in ((), ("--check",)):
            code, output = self.run_tool(*arguments)
            self.assertEqual(code, 1)
            self.assertIn("lien symbolique", output)
        self.assertEqual(self.calls, 0)

    def test_cut_transfer_is_retried(self):
        def cut(request, timeout):
            self.calls += 1
            return io.BytesIO(CONTENT[:50] if self.calls == 1 else CONTENT)
        self.assertEqual(self.run_tool(opener=cut)[0], 0)
        self.assertEqual(self.calls, 2)

    def test_disk_error_is_reported(self):
        self.cache.mkdir()
        (self.cache / "essai").write_text("fichier à la place du dossier")
        code, output = self.run_tool()
        self.assertEqual(code, 1)
        self.assertIn("en échec : 1", output)

    def test_wrong_types_are_refused(self):
        self.refused("schema_version = 1", "schema_version = true", "schema_version")
        self.refused("default = true", 'default = "false"', "default")
        self.refused('id = "essai"', "id = [1]", "id")
        self.refused("essai/a.tif", ".", "hors du cache")
        self.refused("https://data.geopf.fr/a", "https://data.geopf.fr:8443/a", "autorisés")
        self.refused("https://data.geopf.fr/a", "https://u:p@data.geopf.fr/a", "autorisés")
        self.refused("https://data.geopf.fr/a", "https://[x/a", "mal formée")

    def test_file_and_folder_conflict_is_refused(self):
        text = MANIFEST.format(digest=DIGEST)
        block = text[text.index("[[dataset.file]]"):].replace("essai/a.tif", "essai/a.tif/b.tif")
        self.write(text + block)
        with self.assertRaisesRegex(fetch_data.DataError, "déjà pris"):
            self.run_tool("--lint")

    def test_unknown_dataset_is_refused(self):
        with self.assertRaisesRegex(fetch_data.DataError, "inconnu"):
            self.run_tool("autre")


class RepositoryManifest(unittest.TestCase):
    def test_repository_manifest_is_complete(self):
        fetch_data.load(fetch_data.ROOT / "data" / "manifest.toml")

    def test_cordoba_matches_archived_measurement_pins(self):
        root = fetch_data.ROOT
        datasets = {dataset["id"]: dataset for dataset in fetch_data.load(root / "data" / "manifest.toml")}
        with (root / "validation/reports/gates/r0/measurements/cordoba.toml").open("rb") as stream:
            archived = tomllib.load(stream)
        for member in archived["member"]:
            with self.subTest(dataset=member["dataset"]):
                dataset = datasets[member["dataset"]]
                entry, = dataset["file"]
                target = Path("data") / member["dataset"] / Path(member["path"]).name
                self.assertEqual(entry["path"], target.as_posix())
                self.assertFalse(dataset["default"])
                self.assertEqual(dataset["license"], archived["license"])
                self.assertEqual(dataset["license_url"], archived["license_url"])
                self.assertEqual(dataset["attribution"], archived["attribution"])
                self.assertEqual(entry["url"], archived["archive_url"])
                self.assertEqual(entry["archive_member"], member["path"])
                for field in ("bytes", "sha256"):
                    self.assertEqual(entry[field], member[field])


if __name__ == "__main__":
    unittest.main()

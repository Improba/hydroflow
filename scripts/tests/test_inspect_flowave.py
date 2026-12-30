"""Exercise the FloWave inventory with small synthetic archives."""

import contextlib
import hashlib
import io
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch
import warnings
from zipfile import ZipFile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import fetch_data
import inspect_flowave

FORCE = b"Fx Fy Fz Mx My Mz\n[N] [N] [N] [Nm] [Nm] [Nm]\n0 0 -123 0 0 0\n"
GAUGES = (
    b"WG1 WG2 WG3 WG4 WG5 WG6 WG7 WG8 WG9\n[mm] [mm] [mm] [mm] [mm] [mm] [mm] [mm] [mm]\n"
    b"0 0 0 1.5 0 0 0 0 0\n0 0 0 -2.5 0 0 0 0 0\n"
)
VELOCITY = (
    b"VelX VelY VelZ1 VelZ2 CorBeam1 CorBeam2 CorBeam3 CorBeam4 AmpBeam1 AmpBeam2 AmpBeam3 AmpBeam4\n"
    b"[m/s] [m/s] [m/s] [m/s] [%] [%] [%] [%] [dB] [dB] [dB] [dB]\n"
    b"0 0 0 0 100 100 100 100 -50 -50 -50 -50\n"
)


def files(run):
    return {f"DataShareET/{kind}/{run}.txt": table for kind, table in (
        ("FP", FORCE), ("WG", GAUGES), ("Vec", VELOCITY),
    )}


class InspectFloWave(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.cache = Path(folder.name)
        self.path = self.cache / "DataShareET.zip"

    def archive(self, members):
        with ZipFile(self.path, mode="w") as archive:
            for name, payload in members:
                archive.writestr(name, payload)

    def test_inventory_preserves_counts_hashes_and_published_conditions(self):
        expected = {"ETA0001", "ETD0001", "ETD0002", "ETD0012", "ETG0001"}
        members = {name: table for run in expected for name, table in files(run).items()}
        members["__MACOSX/DataShareET/FP/._ETA0001.txt"] = b"ignored metadata"
        self.archive(reversed(sorted(members.items())))
        with ZipFile(self.path) as archive:
            runs = inspect_flowave.inspect_runs(archive, expected)
        self.assertEqual(list(runs), sorted(expected))
        self.assertEqual([run["condition"] for run in runs.values()], [
            "wave-only", "quiet", "current-only", "quiet", "wave-current",
        ])
        self.assertEqual(runs["ETD0001"]["nominal_capture_s"], 300)
        force = runs["ETD0001"]["measurements"]["FP"]
        self.assertEqual(force, {
            "path": "DataShareET/FP/ETD0001.txt",
            "rows": 1,
            "nominal_rows": 76800,
            "rows_minus_nominal": -76799,
            "bytes": len(FORCE),
            "sha256": hashlib.sha256(FORCE).hexdigest(),
        })
        gauges = runs["ETA0001"]["measurements"]["WG"]
        self.assertEqual(gauges["rows"], 2)
        self.assertEqual(gauges["rows_minus_nominal"], -10238)

    def test_missing_duplicate_and_unknown_members_are_rejected(self):
        entries = list(files("ETA0001").items())
        cases = (
            (entries[:-1], "missing measurement members: ETA0001/Vec"),
            (entries + entries[:1], "duplicate measurement member"),
            (entries + list(files("ETA0002").items()), "unexpected or duplicate measurement member"),
            (entries + [("DataShareET/WG/unknown.txt", b"extra file")], "unexpected measurement member"),
        )
        for members, reason in cases:
            with self.subTest(reason=reason), warnings.catch_warnings():
                warnings.filterwarnings("ignore", message="Duplicate name:", category=UserWarning)
                self.archive(members)
                with ZipFile(self.path) as archive, self.assertRaisesRegex(ValueError, reason):
                    inspect_flowave.inspect_runs(archive, {"ETA0001"})

    def test_malformed_measurements_are_rejected(self):
        cases = (
            (FORCE.replace(b"Fz", b"Fx"), "invalid header"),
            (FORCE.replace(b"[N]", b"[Pa]"), "invalid units"),
            (FORCE.replace(b"-123 ", b""), "wrong column count"),
            (FORCE.replace(b"-123", b"nan"), "expected finite numeric values"),
            (FORCE.replace(b"-123", b"word"), "expected finite numeric values"),
            (FORCE.rsplit(b"\n", 2)[0] + b"\n", "no measurement rows"),
        )
        for table, reason in cases:
            with self.subTest(reason=reason):
                members = files("ETA0001")
                members["DataShareET/FP/ETA0001.txt"] = table
                self.archive(members.items())
                with ZipFile(self.path) as archive, self.assertRaisesRegex(ValueError, reason):
                    inspect_flowave.inspect_runs(archive, {"ETA0001"})

    def test_archive_digest_is_checked_before_zip_inspection(self):
        self.archive(files("ETA0001").items())
        original = self.path.read_bytes()
        dataset = {"id": inspect_flowave.DATASET, "file": [{
            "path": self.path.name, "bytes": len(original), "sha256": hashlib.sha256(original).hexdigest(),
            "url": "https://example.test/fixture.zip",
        }]}
        with (
            patch.object(fetch_data, "load", return_value=[dataset]),
            patch.object(inspect_flowave, "EXPECTED_RUNS", {"ETA0001"}),
        ):
            report = inspect_flowave.inventory(self.cache)
            self.assertEqual(report["runs_by_condition"], {"wave-only": 1})
            self.assertIsNone(report["instruments"]["WG"]["timestamp_column"])
            self.path.write_bytes(b"!" + original[1:])
            with patch.object(inspect_flowave, "ZipFile") as open_zip:
                with self.assertRaisesRegex(ValueError, "SHA-256 differs"):
                    inspect_flowave.inventory(self.cache)
                open_zip.assert_not_called()

    def test_registered_source_is_opt_in_and_staged_offline(self):
        datasets = fetch_data.load(fetch_data.ROOT / "data" / "manifest.toml")
        dataset, = fetch_data.select(datasets, [inspect_flowave.DATASET])
        self.assertNotIn(dataset, fetch_data.select(datasets, []))
        self.assertEqual(dataset["license"], "CC BY 4.0")
        entry, = dataset["file"]
        self.assertTrue(entry["stage_only"])
        self.assertTrue(fetch_data.file_errors(dict(entry, stage_only=False), set()))
        with (
            contextlib.redirect_stdout(io.StringIO()) as output,
            patch.object(fetch_data.urllib.request, "build_opener") as network,
        ):
            result = fetch_data.run(["--check", "--cache", str(self.cache), inspect_flowave.DATASET])
        self.assertEqual(result, 1)
        self.assertIn("DataShareET.zip", output.getvalue())
        self.assertEqual(list(self.cache.iterdir()), [])
        network.assert_not_called()


if __name__ == "__main__":
    unittest.main()

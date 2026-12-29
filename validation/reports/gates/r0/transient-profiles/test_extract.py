"""Run controls against the originals and deliberately invalid inputs."""

import argparse
import csv
from io import StringIO
import json
from pathlib import Path
import tomllib
import unittest

import extract


class ExtractionControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.originals, _ = extract.read_pinned(cls.cache)
        cls.info = extract.sheet(cls.originals[extract.TRANSIENT], "Info")
        cls.cells = extract.sheet(cls.originals[extract.TRANSIENT], "Exp1")
        cls.times = extract.check_transient_headers(cls.info, cls.cells)
        cls.profiles = extract.extract_profiles(cls.cells, cls.times)
        cls.tables = extract.outputs(cls.cache)
        cls.probes = {
            (float(row["x_m"]), int(row["t_s"])): row
            for row in csv.DictReader(StringIO(cls.tables["probes.csv"]))
        }

    def test_pinned_snapshot_rows_and_corrected_depth(self):
        profiles = self.profiles
        self.assertEqual([len(points) for points, _ in profiles.values()], [82, 139] + [176] * 15)
        self.assertEqual([count for _, count in profiles.values()], [0, 36] + [0] * 15)
        point = profiles[1][0][-1]
        self.assertEqual((point.row, point.x_m, point.zs_m, point.zb_m),
                         (142, 12.737764, 0.0163953798898658, -0.015808942449528466))
        self.assertEqual(round(point.depth_m, 9), 0.032204322)
        self.assertTrue(all(points[-1].depth_m > 0 for points, _ in profiles.values()))

    def test_missing_surface_never_creates_a_depth_or_dry_timestamp(self):
        for x_m, t_s in ((10, 0), (12, 0), (13, 0), (13, 1), (14, 1)):
            with self.subTest(x=x_m, t=t_s):
                record = self.probes[x_m, t_s]
                self.assertEqual(record["status"], "outside_observed_surface")
                for field in ("depth_m", "zs_m", "zb_m", "left_source_row", "right_source_row"):
                    self.assertEqual(record[field], "")
        summaries = json.loads(self.tables["summary.json"])["probes"]
        self.assertEqual([probe["positive_depth_recorded_by_s"] for probe in summaries], [1, 1, 2, 2])
        self.assertTrue(all(probe["last_explicit_dry_sample_s"] is None for probe in summaries))
        last_interval = summaries[-1]["initial_condition_interval"]
        self.assertEqual(last_interval, {"open_lower_s": 0, "closed_upper_s": 2})

    def test_spatial_gap_and_bounds(self):
        for t_s in range(1, 17):
            record = self.probes[11.25, t_s]
            self.assertEqual((record["status"], record["depth_m"]), ("spatial_gap", ""))
        points, _ = self.profiles[2]
        for x_m in (5, 7.5, 11.25):
            self.assertEqual(extract.sample(points, x_m)[0], "spatial_gap")
        first, second, third = points[:3]
        x_m = (first.x_m + second.x_m) / 2
        self.assertEqual(extract.sample([first, third], x_m)[0], "spatial_gap")
        self.assertEqual(extract.sample(points, 3.0)[0], "outside_observed_surface")
        self.assertEqual(extract.sample(points, 15.0)[0], "outside_observed_surface")
        status, zs_m, zb_m, left, right = extract.sample(points, first.x_m)
        self.assertEqual((status, zs_m, zb_m, left, right), ("exact", first.zs_m, first.zb_m, 4, 4))

    def test_gate_and_outlet_are_excluded(self):
        self.assertEqual(extract.sample(self.profiles[0][0], 9.275)[0], "spatial_linear")
        for t_s in self.times:
            self.assertEqual(self.probes[9.275, t_s]["status"], "gate_excluded")
            self.assertEqual(self.probes[15, t_s]["status"], "outlet_excluded")

    def test_m01_cannot_substitute_for_transient_data(self):
        steady = self.originals[extract.STEADY]
        with self.assertRaisesRegex(ValueError, "unsteady workbook"):
            extract.check_transient_headers(extract.sheet(steady, "Info"), extract.sheet(steady, "Exp1"))
        with self.assertRaisesRegex(ValueError, "missing corrected-datum"):
            extract.check_transient_headers(self.info, extract.sheet(steady, "Exp1"))

    def test_wrong_version_or_source_bytes_are_rejected(self):
        with (extract.HERE.parent / "measurements/cordoba.toml").open("rb") as stream:
            members = tomllib.load(stream)["member"]
        member = next(choice for choice in members if choice["dataset"] == extract.TRANSIENT)
        data = bytearray(self.originals[extract.TRANSIENT])
        data[100] ^= 1
        with self.assertRaisesRegex(ValueError, "digest mismatch"):
            extract.verify_member(data, member)
        with self.assertRaisesRegex(ValueError, "size mismatch"):
            extract.verify_member(self.originals[extract.STEADY], member)

    def test_time_and_datum_changes_are_rejected(self):
        for cell, replacement, error in (
            ("B3", "h (m)", "datum fields"),
            ("F3", "zb (cm)", "units"),
            ("AW2", "t = 15 s", "timestamps"),
        ):
            with self.subTest(cell=cell), self.assertRaisesRegex(ValueError, error):
                extract.check_transient_headers(self.info, {**self.cells, cell: replacement})
        with self.assertRaisesRegex(ValueError, "incomplete georeferenced triple"):
            extract.extract_profiles({**self.cells, "E142": None}, self.times)

    def test_sampled_peaks_use_the_observed_integer_times(self):
        summaries = json.loads(self.tables["summary.json"])["probes"]
        actual = [(row["sampled_peak_time_s"], round(row["sampled_peak_depth_m"], 6)) for row in summaries]
        self.assertEqual(actual, [(8, 0.252865), (8, 0.233713), (9, 0.222625), (9, 0.211234)])
        for row in summaries:
            peak = self.probes[row["x_m"], row["sampled_peak_time_s"]]
            self.assertEqual(float(peak["zs_m"]) - float(peak["zb_m"]), row["sampled_peak_depth_m"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, default=extract.ROOT / "data/cache")
    options, remaining = parser.parse_known_args()
    ExtractionControls.cache = options.cache
    unittest.main(argv=[__file__, *remaining])

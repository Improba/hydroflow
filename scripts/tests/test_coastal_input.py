"""Controls for the coastal Study adapter using a small asymmetric grid."""

import hashlib
import json
from pathlib import Path
import struct
import tempfile
import unittest
from unittest.mock import patch

from scripts.research import coastal_input


class CoastalInputTest(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.source = self.root / "source"
        self.source.mkdir()
        self.destination = self.root / "study.json"
        self.pin = self.root / "pin.json"
        patched = patch.multiple(coastal_input, PIN=self.pin, COLUMNS=2, ROWS=3)
        patched.start()
        self.addCleanup(patched.stop)
        self.case = {
            "nx": 2, "ny": 3, "dx": 10, "x0": 999999.75, "y0": 6264000.25,
            "crs": "EPSG:2154", "ordre": "ligne sud vers nord",
            "g": 9.81, "CFL": 0.5, "h_sec": 1e-6, "n": 0.035,
            "bords": {"nord": {"type": "mur"}, "sud": {"type": "sortie_libre"},
                      "est": {"type": "sortie_libre"}, "ouest": {"type": "mur"}},
        }
        self.payloads = {
            "cas.json": json.dumps(self.case).encode("utf-8"),
            "z.f32": struct.pack("<6f", -3, -2, 1, 2, 3, 4),
            "h0.f32": struct.pack("<6f", 0, 0, 3, 4, 0.1, 0.2),
            "hu0.f32": struct.pack("<6f", 0, 0, 7, -8, 9, -10),
            "hv0.f32": struct.pack("<6f", 0, -0.0, -11, 12, -13, 14),
        }
        for name, payload in self.payloads.items():
            (self.source / name).write_bytes(payload)
        self.pin_inputs()

    def pin_inputs(self):
        self.digests = {
            name: hashlib.sha256((self.source / name).read_bytes()).hexdigest()
            for name in self.payloads
        }
        self.pin.write_text(json.dumps({"variantes": {"ref": {
            "cas_source": self.case, "entrees_sha256": self.digests,
        }}}), encoding="utf-8")

    def test_north_first_study_preserves_all_binary32_values(self):
        metadata = coastal_input.write_valley(self.source, self.destination, 3600, 6)
        data = self.destination.read_bytes()
        study = json.loads(data)
        domain, conditions = study["domain"], study["conditions"]
        self.assertEqual(study["model"], "swe_2d")
        self.assertEqual(domain["projected_crs"], {"epsg": 2154})
        self.assertEqual(domain["vertical_datum"], {"kind": "epsg", "epsg": 5720})
        self.assertEqual(domain["grid"], {
            "columns": 2, "rows": 3, "origin_easting_m": 999999.75, "origin_northing_m": 6264030.25,
            "origin_corner": "north_west", "axis_order": "easting_northing",
            "row_order": "north_to_south", "pixel_registration": "cell_corner", "missing_data": "reject",
            "cell_width_m": 10, "cell_height_m": 10,
        })
        self.assertEqual(domain["terrain"]["elevation_m"], [3, 4, 1, 2, -3, -2])
        depth = [float.fromhex("0x1.99999ap-4"), float.fromhex("0x1.99999ap-3"), 3, 4, 0, 0]
        self.assertEqual(conditions["initial"]["depth_m"], depth)
        self.assertEqual(conditions["initial"]["qx_m2_s"], [9, -10, 7, -8, 0, 0])
        self.assertEqual(struct.pack("<6d", *conditions["initial"]["qy_m2_s"]),
                         struct.pack("<6d", -13, 14, -11, 12, 0, -0.0))
        wall = {"kind": "wall"}
        outflow = {"kind": "hydraulic", "value": "outflow"}
        self.assertEqual(conditions["boundaries"], [
            {"edge": "north", "start_index": 0, "end_index_exclusive": 2, "condition": wall},
            {"edge": "east", "start_index": 0, "end_index_exclusive": 3, "condition": outflow},
            {"edge": "south", "start_index": 0, "end_index_exclusive": 2, "condition": outflow},
            {"edge": "west", "start_index": 0, "end_index_exclusive": 3, "condition": wall},
        ])
        self.assertEqual(conditions["duration_s"], 3600)
        self.assertEqual(study["outputs"]["every_steps"], 60)
        self.assertEqual(study["numerics"]["threads"], 6)
        self.assertEqual(study["numerics"]["manning"]["default"]["n"], 0.035)
        self.assertEqual((metadata["duration_s"], metadata["threads"], metadata["frames"]), (3600, 6, 61))
        self.assertEqual(metadata["inputs_sha256"], self.digests)
        self.assertEqual(metadata["sha256"], hashlib.sha256(data).hexdigest())
        self.assertEqual(metadata["bytes"], len(data))
        packed = struct.pack("<6d", *depth)
        self.assertEqual(metadata["initial_depth_sha256"], hashlib.sha256(packed).hexdigest())

    def test_each_payload_requires_its_pin(self):
        for name, original in self.payloads.items():
            with self.subTest(name=name):
                path = self.source / name
                path.write_bytes(original + b"\x00")
                with self.assertRaisesRegex(ValueError, rf"{name} has SHA-256"):
                    coastal_input.write_valley(self.source, self.destination, 60, 1)
                self.assertFalse(self.destination.exists())
                path.write_bytes(original)

    def test_rejects_unexpected_order_even_if_pinned(self):
        self.case["ordre"] = "ligne nord vers sud"
        (self.source / "cas.json").write_text(json.dumps(self.case), encoding="utf-8")
        self.pin_inputs()
        with self.assertRaisesRegex(ValueError, "unexpected coastal grid shape or registration"):
            coastal_input.write_valley(self.source, self.destination, 60, 1)
        self.assertFalse(self.destination.exists())

    def test_rejects_truncated_field_even_if_pinned(self):
        (self.source / "h0.f32").write_bytes(self.payloads["h0.f32"][:-4])
        self.pin_inputs()
        with self.assertRaisesRegex(ValueError, "h0.f32 has 20 bytes, expected 24"):
            coastal_input.write_valley(self.source, self.destination, 60, 1)
        self.assertFalse(self.destination.exists())

    def test_rejects_parameters_outside_trial(self):
        for duration, workers in ((120, 1), (60.0, 1), (60, 2), (60, True)):
            with self.subTest(duration=duration, workers=workers), self.assertRaises(ValueError):
                coastal_input.write_valley(self.source, self.destination, duration, workers)
            self.assertFalse(self.destination.exists())

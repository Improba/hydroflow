"""Convert the pinned R0 Reyran coastal reference into a local CLI study."""

from array import array
import hashlib
import json
from pathlib import Path
import struct
import sys


ROOT = Path(__file__).resolve().parents[2]
PIN = ROOT / "validation/reports/gates/r0/reyran-vallee-mer.json"
FIELDS = ("z.f32", "h0.f32", "hu0.f32", "hv0.f32")
COLUMNS, ROWS, CELL_M = 600, 1600, 10
PERIOD_S = 60
SOURCE_ORDER = "ligne sud vers nord"


def _read_reference(source):
    reference = json.loads(PIN.read_bytes())["variantes"]["ref"]
    expected = reference["entrees_sha256"]
    if set(expected) != {"cas.json", *FIELDS}:
        raise ValueError("R0 coastal reference must pin cas.json and the four fields")

    payloads, digests = {}, {}
    for name in ("cas.json", *FIELDS):
        data = (source / name).read_bytes()
        digest = hashlib.sha256(data).hexdigest()
        if digest != expected[name]:
            raise ValueError(f"{name} has SHA-256 {digest}, expected {expected[name]}")
        payloads[name], digests[name] = data, digest

    case = json.loads(payloads.pop("cas.json"))
    if case != reference["cas_source"]:
        raise ValueError("cas.json metadata disagrees with the R0 coastal reference")
    if (case["nx"], case["ny"], case["dx"], case["crs"], case["ordre"]) != (
        COLUMNS, ROWS, CELL_M, "EPSG:2154", SOURCE_ORDER
    ):
        raise ValueError("cas.json has unexpected coastal grid shape or registration")

    for name, data in payloads.items():
        if len(data) != 4 * COLUMNS * ROWS:
            raise ValueError(f"{name} has {len(data)} bytes, expected {4 * COLUMNS * ROWS}")
    return case, payloads, digests


def _north_first(data):
    row = struct.Struct(f"<{COLUMNS}f")
    values = []
    # Reverse rows only. Unpacking float32 into Python float widens each value exactly.
    for row_index in reversed(range(ROWS)):
        values.extend(row.unpack_from(data, row_index * row.size))
    return values


def _study(case, payloads, duration, workers):
    bed, depth, east, north = (_north_first(payloads[name]) for name in FIELDS)
    translated = {"mur": {"kind": "wall"}, "sortie_libre": {"kind": "hydraulic", "value": "outflow"}}
    sides = (("north", "nord", COLUMNS), ("east", "est", ROWS),
             ("south", "sud", COLUMNS), ("west", "ouest", ROWS))
    boundaries = [
        {"edge": edge, "start_index": 0, "end_index_exclusive": count,
         "condition": translated[case["bords"][source_edge]["type"]]}
        for edge, source_edge, count in sides
    ]
    dimensions = {"kind": "horizontal_grid", "vertical": {"kind": "depth_average"}}
    return {
        "schema_version": 1,
        "name": "Reyran valley, fictional release",
        "model": "swe_2d",
        "domain": {
            "projected_crs": {"epsg": 2154},
            "vertical_datum": {"kind": "epsg", "epsg": 5720},
            "grid": {
                "columns": COLUMNS, "rows": ROWS,
                "origin_easting_m": case["x0"], "origin_northing_m": case["y0"] + ROWS * CELL_M,
                "origin_corner": "north_west", "pixel_registration": "cell_corner",
                "axis_order": "easting_northing", "row_order": "north_to_south",
                "cell_width_m": CELL_M, "cell_height_m": CELL_M, "missing_data": "reject",
            },
            "terrain": {"kind": "grid", "elevation_m": bed},
            "terrain_metadata": {"bed": {
                "kind": "assumption",
                "description": "R0 reference bed from IGN LiDAR HD with an assumed seabed on tile 1004-6265.",
            }},
        },
        "conditions": {
            "start_time_utc": "2026-01-01T00:00:00Z",
            "duration_s": duration,
            "boundaries": boundaries,
            "initial": {"depth_m": depth, "qx_m2_s": east, "qy_m2_s": north},
        },
        "numerics": {
            "gravity": case["g"], "cfl": case["CFL"], "dry_depth": case["h_sec"], "threads": workers,
            "manning": {
                "default": {"n": case["n"], "source": "Assumed uniform roughness in the pinned R0 reference"},
                "zones": [], "zone_ids": [],
            },
        },
        "outputs": {
            "every_steps": PERIOD_S,
            "fields": [{"name": name, "unit": unit, "dimensions": dimensions} for name, unit in (
                ("depth", "m"), ("velocity_east", "m/s"), ("velocity_north", "m/s"),
            )],
        },
    }


def write_valley(source: Path, destination: Path, duration: int, workers: int) -> dict:
    """Write a new Study file and return its input and archive fingerprints."""
    if type(duration) is not int or duration not in (60, 3600):
        raise ValueError("duration must be 60 or 3600 seconds")
    if type(workers) is not int or workers not in (1, 6):
        raise ValueError("workers must be 1 or 6")

    case, payloads, digests = _read_reference(source)
    study = _study(case, payloads, duration, workers)
    depth = array("d", study["conditions"]["initial"]["depth_m"])
    if sys.byteorder == "big":
        depth.byteswap()
    encoded = (json.dumps(study, separators=(",", ":"), allow_nan=False) + "\n").encode("utf-8")
    with destination.open("xb") as stream:
        stream.write(encoded)
    return {
        "sha256": hashlib.sha256(encoded).hexdigest(),
        "inputs_sha256": digests,
        "bytes": len(encoded),
        "duration_s": duration,
        "threads": workers,
        "initial_depth_sha256": hashlib.sha256(depth).hexdigest(),
        "columns": COLUMNS,
        "rows": ROWS,
        "output_period_s": PERIOD_S,
        "frames": 1 + duration // PERIOD_S,
    }

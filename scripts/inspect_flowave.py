#!/usr/bin/env python3
"""Inventory the registered FloWave measurement archive offline."""

import argparse
from collections import Counter
import hashlib
import json
from math import isfinite
import os
from pathlib import Path
import re
from zipfile import BadZipFile, ZipFile

import fetch_data

DATASET = "flowave-datashare-3120"
METHODS = "https://doi.org/10.3390/data6100103"

# Methods section 2.2 and Tables 2 through 4 give the run IDs and capture lengths.
SERIES_COUNTS = {"ETA": 11, "ETB": 11, "ETC": 9, "ETD": 12, "ETE": 11, "ETF": 11, "ETG": 9}
EXPECTED_RUNS = frozenset(
    f"{series}{index:04d}" for series, count in SERIES_COUNTS.items() for index in range(1, count + 1)
)
QUIET_RUNS = {"ETD0001", "ETD0012"}
MEMBER = re.compile(r"DataShareET/(FP|WG|Vec)/(ET[A-G][0-9]{4})\.txt")

# Methods Tables 5 through 7 give the nominal rates and column definitions.
INSTRUMENTS = {
    "FP": (256, "Fx Fy Fz Mx My Mz".split(), "[N] [N] [N] [Nm] [Nm] [Nm]".split()),
    "WG": (128, [f"WG{n}" for n in range(1, 10)], ["[mm]"] * 9),
    "Vec": (
        100,
        ["VelX", "VelY", "VelZ1", "VelZ2"]
        + [f"{quantity}{n}" for quantity in ("CorBeam", "AmpBeam") for n in range(1, 5)],
        ["[m/s]"] * 4 + ["[%]"] * 4 + ["[dB]"] * 4,
    ),
}
MEASUREMENT_FOLDERS = tuple(f"DataShareET/{kind}/" for kind in INSTRUMENTS)


def index_members(archive, expected_runs):
    expected = {(run, instrument) for run in expected_runs for instrument in INSTRUMENTS}
    members = {}
    for member in archive.infolist():
        match = MEMBER.fullmatch(member.filename)
        if match is None:
            if not member.is_dir() and member.filename.startswith(MEASUREMENT_FOLDERS):
                raise ValueError(f"unexpected measurement member {member.filename}")
            continue
        instrument, run = match.groups()
        key = run, instrument
        if key not in expected or key in members:
            raise ValueError(f"unexpected or duplicate measurement member {member.filename}")
        members[key] = member
    if missing := sorted(expected - members.keys()):
        names = ", ".join(f"{run}/{kind}" for run, kind in missing)
        raise ValueError(f"missing measurement members: {names}")
    return members


def inspect_member(archive, member, instrument, nominal_seconds):
    rate, header, units = INSTRUMENTS[instrument]
    digest = hashlib.sha256()
    rows = 0
    with archive.open(member) as table:
        for expected, label in ((header, "header"), (units, "units")):
            line = table.readline()
            if line.split() != [field.encode("ascii") for field in expected]:
                raise ValueError(f"{member.filename}: invalid {label}")
            digest.update(line)
        for rows, line in enumerate(table, 1):
            fields = line.split()
            if len(fields) != len(header):
                raise ValueError(f"{member.filename}, row {rows}: wrong column count")
            try:
                finite = all(map(isfinite, map(float, fields)))
            except ValueError:
                finite = False
            if not finite:
                raise ValueError(f"{member.filename}, row {rows}: expected finite numeric values")
            digest.update(line)
    if not rows:
        raise ValueError(f"{member.filename}: no measurement rows")
    nominal_rows = rate * nominal_seconds
    return {
        "path": member.filename,
        "bytes": member.file_size,
        "sha256": digest.hexdigest(),
        "rows": rows,
        "nominal_rows": nominal_rows,
        "rows_minus_nominal": rows - nominal_rows,
    }


def inspect_runs(archive, expected_runs):
    members = index_members(archive, expected_runs)
    runs = {}
    for run in sorted(expected_runs):
        series = run[:3]
        if series == "ETD":
            seconds = 300
            condition = "quiet" if run in QUIET_RUNS else "current-only"
        else:
            seconds = 80
            condition = "wave-only" if series in ("ETA", "ETB", "ETC") else "wave-current"
        runs[run] = {
            "condition": condition,
            "nominal_capture_s": seconds,
            "measurements": {
                kind: inspect_member(archive, members[run, kind], kind, seconds) for kind in INSTRUMENTS
            },
        }
    return runs


def inventory(cache):
    manifest = fetch_data.ROOT / "data" / "manifest.toml"
    dataset, = fetch_data.select(fetch_data.load(manifest), [DATASET])
    entry, = dataset["file"]
    path = fetch_data.locate(cache, entry["path"])
    if not path.is_file():
        raise ValueError(f"{path}: stage the registered archive using docs/data/sources.md")
    with path.open("rb") as stream:
        if os.fstat(stream.fileno()).st_size != entry["bytes"]:
            raise ValueError(f"{path}: byte count differs from the data manifest")
        if hashlib.file_digest(stream, "sha256").hexdigest() != entry["sha256"]:
            raise ValueError(f"{path}: SHA-256 differs from the data manifest")
        with ZipFile(stream) as archive:
            runs = inspect_runs(archive, EXPECTED_RUNS)
    return {
        "dataset": DATASET,
        "archive": {field: entry[field] for field in ("path", "bytes", "sha256", "url")},
        "methods": METHODS,
        "instruments": {
            kind: {"nominal_rate_hz": rate, "columns": header, "units": units, "timestamp_column": None}
            for kind, (rate, header, units) in INSTRUMENTS.items()
        },
        "runs_by_condition": Counter(run["condition"] for run in runs.values()),
        "runs": runs,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--cache", type=Path, default=Path(os.environ.get("DATA_CACHE") or fetch_data.ROOT / "data" / "cache")
    )
    options = parser.parse_args()
    try:
        report = inventory(options.cache)
    except (ValueError, OSError, BadZipFile, fetch_data.DataError) as error:
        parser.exit(1, f"FloWave inventory: {error}\n")
    print(json.dumps(report, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()

"""Inspect pinned laboratory deposits offline. Print a deterministic JSON record."""

import argparse
import csv
import hashlib
import json
import re
import subprocess
from collections import defaultdict
from decimal import Decimal
from pathlib import Path
from statistics import mean
from zipfile import ZipFile

import h5py
import numpy as np


ARCHIVES = {
    "Dataset 1.rar": "391eac58de57242cb3326477587646f2aa52f41a1a58c2299d7f58c1a123e4a7",
    "ModelsParameters.rar": "fdc12c10e2e8808df42b457121c075c8af95a2b141b1819d4af463d734bb7f96",
    "Processed_data.zip": "a457eda5160f3de3c0ba4f9215dab7e30ab4e5c0e0e85441d0e6f3c530d96c58",
}
DESCRIPTION = "bd2987b477104f0ba349aba124a469e7ac7fa712479e57fcdb35edf4a6f8c194"
HDF = {
    "ExpDistrict_Fr0_2.h5": "a2eeca12e39626a543f85dcb9b09d99e2c609356c2d04c4ad8fc826909b06d1b",
    "ExpDistrict_Fr0_6.h5": "5dbfab71b23c27f89a05eb09e8f92b66a3d478eccfc80db8b897655e2b83ee97",
    "ModelGeometry.h5": "620962c6868c9b10bbeaffc4d04b607a01a68664611faebf1b6d587a447f62c5",
    "RatingCurve.h5": "042ef4bed9f6efc49b75968e32510f1ef3b20f3c0b8528f01a2a9acb6a66a1f3",
}


def check(condition, message):
    if not condition:
        raise ValueError(message)


def verify_digest(path, expected):
    with path.open("rb") as source:
        actual = hashlib.file_digest(source, "sha256").hexdigest()
    check(actual == expected, f"Unexpected SHA-256 for {path.name}")


def district(path):
    missing = defaultdict(list)
    sample_counts = []
    time_steps = []
    share_errors = []
    signal_count = 0
    with h5py.File(path) as source:
        groups = sorted(source)
        fields = sorted(source[groups[0]])
        for name in groups:
            group = source[name]
            check(sorted(group) == fields, name)
            absent = []
            for field in fields:
                data = group[field][...]
                if data.shape == (1, 1) and np.isnan(data[0, 0]):
                    absent.append(field)
                    continue
                check(np.isfinite(data).all(), f"Mixed or infinite data at {name}/{field}")
                if field.endswith("_i"):
                    check(data.shape[0] == 2 and data.shape[1] > 1, field)
                    steps = np.diff(data[0])
                    check(np.all(steps > 0), f"Time order at {name}/{field}")
                    time_steps.extend((steps.min(), steps.max()))
                    sample_counts.append(data.shape[1])
                    signal_count += 1
                else:
                    check(data.shape == (1, 1), field)
            if absent:
                missing[tuple(absent)].append(name)
            flows = np.array([group["Q" + index][0, 0] for index in "123"])
            shares = np.array([group["QR" + index][0, 0] for index in "123"])
            share_errors.append(float(np.max(np.abs(100 * flows / sum(flows) - shares))))
    return {
        "groups": groups,
        "scalar_fields": [key for key in fields if not key.endswith("_i")],
        "series_fields": [key for key in fields if key.endswith("_i")],
        "nonempty_series": signal_count,
        "samples_per_nonempty_series_range": [min(sample_counts), max(sample_counts)],
        "timestamp_increments_range_rounded": [round(float(f(time_steps)), 6) for f in (min, max)],
        "largest_outlet_share_reconstruction_difference_percentage_points": max(share_errors),
        "missing_values": [{"fields": keys, "groups": names} for keys, names in missing.items()],
    }


def parameters(directory):
    with h5py.File(directory / "ModelGeometry.h5") as source:
        geometry = source["District_Model"]
        x, y = (geometry[k][...].ravel() for k in ("x", "y"))
        check(len(x) == len(y) and np.isfinite([x, y]).all(), "District geometry")
        pairs = list(zip(x, y))
    with h5py.File(directory / "RatingCurve.h5") as source:
        curves = {}
        for name, group in source.items():
            arrays = {key: ds[...] for key, ds in group.items()}
            check(all(np.isfinite(a).all() for a in arrays.values()), name)
            curves[name] = {key: list(a.shape) for key, a in arrays.items()}
    return {"district_xy_in_file_order": pairs, "rating_curve_shapes": curves}


def table_rows(pdf):
    text = subprocess.check_output(
        ["pdftotext", "-layout", "-f", "8", "-l", "8", str(pdf), "-"], text=True
    )
    row = re.compile(r"^\s*([12])\s+(Free|Submerged)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s*$", re.M)
    rows = row.findall(text)
    check(len(rows) == 18, "Expected 18 rows in Table 2")
    return rows


def section(points, extremum):
    y = [point[2] for point in points]
    edge = extremum(y)
    selections = [[p for p in points if abs(p[2] - edge) <= band] for band in (8, 10, 12)]
    check(selections[0] == selections[1] == selections[2], "Ambiguous edge section")
    selected = selections[1]
    return len(selected), mean(p[3] for p in selected)


def weirs(path, pdf):
    published = table_rows(pdf)
    cases = []
    with ZipFile(path) as archive:
        geometry = {}
        for member in sorted(archive.namelist()):
            if member.endswith("_Geometry.pdf"):
                geometry[member] = hashlib.sha256(archive.read(member)).hexdigest()
                continue
            match = re.search(r"/W([1-9])Test([12])_Result\.txt$", member)
            if not match:
                continue
            weir, test = map(int, match.groups())
            number, regime, flow, downstream, upstream = published[(weir - 1) * 2 + test - 1]
            raw = archive.read(member)
            lines = raw.decode("utf-8-sig").splitlines()
            check(int(number) == test and lines[1].endswith(": " + regime), member)
            check(lines[3] == "Average flow (l/s): " + flow, member)
            check(lines[4] == "Average water level at Y=0 section (mm): " + downstream, member)
            check(lines[6].split(",")[:4] == ["MeshPoint", "X-axis(mm)", "Y-axis(mm)", "Z-axis(mm)-mean"],
                  member)
            points = [list(map(Decimal, row)) for row in csv.reader(lines[7:])]
            check(all(i == p[0] and len(p) == 7 for i, p in enumerate(points, 1)), member)
            low_count, low = section(points, min)
            high_count, high = section(points, max)
            # Table 2 is rounded to 0.01 mm and the point means are rounded to 0.001 mm.
            rounding = Decimal("0.0055")
            check(abs(low - Decimal(downstream)) <= rounding, f"Downstream section {member}")
            check(abs(high - Decimal(upstream)) <= rounding, f"Upstream section {member}")
            cases.append({
                "member": member, "sha256": hashlib.sha256(raw).hexdigest(),
                "points": len(points), "flow_L_s": flow, "regime": regime,
                "table_downstream_mm": downstream, "table_upstream_mm": upstream,
                "low_y_count": low_count, "high_y_count": high_count,
                "low_y_mean_mm": str(round(low, 4)), "high_y_mean_mm": str(round(high, 4)),
            })
    check(len(cases) == 18 and len(geometry) == 9, "Incomplete processed archive")
    return {"tests": cases, "geometry_pdf_sha256": geometry}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="family", required=True)
    urban = modes.add_parser("district")
    urban.add_argument("archives", type=Path)
    urban.add_argument("hdf5_members", type=Path)
    weir = modes.add_parser("weirs")
    weir.add_argument("archives", type=Path)
    weir.add_argument("description_pdf", type=Path)
    args = parser.parse_args()
    if args.family == "district":
        archives = {k: v for k, v in ARCHIVES.items() if k.endswith(".rar")}
        for name, expected in archives.items():
            verify_digest(args.archives / name, expected)
        for name, expected in HDF.items():
            verify_digest(args.hdf5_members / name, expected)
        record = {
            "archive_sha256": archives, "hdf5_member_sha256": HDF,
            "district": {k: district(args.hdf5_members / k) for k in HDF if k.startswith("ExpDistrict")},
            "parameters": parameters(args.hdf5_members),
        }
    else:
        archive = args.archives / "Processed_data.zip"
        verify_digest(archive, ARCHIVES[archive.name])
        verify_digest(args.description_pdf, DESCRIPTION)
        record = {
            "archive_sha256": ARCHIVES[archive.name], "description_pdf_sha256": DESCRIPTION,
            **weirs(archive, args.description_pdf),
        }
    print(json.dumps(record, indent=2, allow_nan=False))


if __name__ == "__main__":
    main()

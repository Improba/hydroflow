"""Replay the published Córdoba Exp1 snapshot observations, offline."""

import argparse
import csv
from dataclasses import dataclass
from hashlib import sha256
from io import BytesIO, StringIO
import json
from math import isfinite
from pathlib import Path, PurePosixPath
import posixpath
import re
import tomllib
from xml.etree import ElementTree
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
STEADY = "cordoba-jumps-zenodo-10581318"
TRANSIENT = "cordoba-transient-zenodo-10581318"
XML = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
WINDOW_JOINS = {(22, 23), (55, 56), (117, 118)}
PROBES_M = (10.0, 12.0, 13.0, 14.0)
DIAGNOSTICS = {9.275: "gate_excluded", 11.25: None, 15.0: "outlet_excluded"}


@dataclass(frozen=True)
class Point:
    row: int
    x_m: float
    zs_m: float
    zb_m: float

    @property
    def depth_m(self):
        return self.zs_m - self.zb_m


def require(condition, message):
    if not condition:
        raise ValueError(message)


def verify_member(data, member):
    require(len(data) == member["bytes"], f"{member['dataset']}: workbook size mismatch")
    require(sha256(data).hexdigest() == member["sha256"], f"{member['dataset']}: workbook digest mismatch")


def read_pinned(cache):
    with (ROOT / "data/manifest.toml").open("rb") as stream:
        manifest = tomllib.load(stream)
    with (HERE.parent / "measurements/cordoba.toml").open("rb") as stream:
        qualification = tomllib.load(stream)
    datasets = {record["id"]: record for record in manifest["dataset"]}
    members = {member["dataset"]: member for member in qualification["member"]}
    originals = {}
    provenance = {}
    for key in (TRANSIENT, STEADY):
        dataset = datasets[key]
        member = members[key]
        (file,) = dataset["file"]
        expected_path = PurePosixPath("data", key, PurePosixPath(member["path"]).name)
        require(dataset["source"] == f"ROLLER {qualification['version']}, DOI {qualification['doi']}",
                f"{key}: source mismatch")
        for field in ("attribution", "license", "license_url"):
            require(dataset[field] == qualification[field], f"{key}: {field} mismatch")
        require(PurePosixPath(file["path"]) == expected_path and file["archive_member"] == member["path"],
                f"{key}: archive path mismatch")
        for field in ("bytes", "sha256"):
            require(file[field] == member[field], f"{key}: {field} pin mismatch")
        data = (cache / expected_path).read_bytes()
        verify_member(data, member)
        originals[key] = data
        provenance[key] = {"member": member["path"], "sha256": member["sha256"]}
    attribution_fields = ("attribution", "doi", "version", "license", "license_url")
    attribution = {key: qualification[key] for key in attribution_fields}
    return originals, {"attribution": attribution, "workbooks": provenance}


def sheet(workbook_bytes, name):
    with ZipFile(BytesIO(workbook_bytes)) as workbook:
        metadata = ElementTree.fromstring(workbook.read("xl/workbook.xml"))
        entries = metadata.findall(f"{{{XML}}}sheets/{{{XML}}}sheet")
        (entry,) = [item for item in entries if item.attrib["name"] == name]
        relationships = ElementTree.fromstring(workbook.read("xl/_rels/workbook.xml.rels"))
        (target,) = [item.attrib["Target"] for item in relationships
                     if item.attrib["Id"] == entry.attrib[f"{{{REL}}}id"]]
        path = target[1:] if target.startswith("/") else posixpath.join("xl", target)
        strings = ElementTree.fromstring(workbook.read("xl/sharedStrings.xml"))
        shared = ["".join(node.text or "" for node in item.iter(f"{{{XML}}}t")) for item in strings]
        content = ElementTree.fromstring(workbook.read(path))
    cells = {}
    for cell in content.iter(f"{{{XML}}}c"):
        address = cell.attrib["r"]
        require(cell.find(f"{{{XML}}}f") is None, f"{name}!{address}: formula in observed sheet")
        value = cell.findtext(f"{{{XML}}}v")
        if value is None:
            continue
        kind = cell.get("t", "n")
        require(kind in {"s", "n"}, f"{name}!{address}: unexpected cell type {kind}")
        cells[address] = shared[int(value)] if kind == "s" else float(value)
    return cells


def column(number):
    if number <= 26:
        return chr(64 + number)
    return "A" + chr(64 + number - 26)


def check_transient_headers(info, cells):
    description = info.get("A1", "")
    require("unsteady conditions" in description and "Vertical coordinate is corrected" in description,
            "Exp1 needs the unsteady workbook in the corrected datum")
    require(cells.get("A1") == "Corrected data", "Exp1 missing corrected-datum header")
    timestamps = []
    for index in range(17):
        cols = tuple(column(3 * index + offset) for offset in (1, 2, 3))
        match = re.fullmatch(r"t = ([0-9]+) s", str(cells.get(cols[0] + "2")))
        require(match is not None, f"Exp1 {cols[0]}: missing workbook timestamp")
        timestamps.append(int(match[1]))
        headers = tuple(cells.get(col + "3") for col in cols)
        require(headers == ("x (m)", "zs (m)", "zb (m)"), f"Exp1 {cols[0]}: incorrect datum fields or units")
    require(timestamps == list(range(17)), "Exp1 workbook timestamps must be 0 through 16 s")
    return timestamps


def extract_profiles(cells, timestamps):
    final_row = max(int(re.search(r"[0-9]+$", address)[0]) for address in cells)
    profiles = {}
    for index, timestamp in enumerate(timestamps):
        cols = tuple(column(3 * index + offset) for offset in (1, 2, 3))
        points = []
        bed_only = 0
        for row in range(4, final_row + 1):
            values = tuple(cells.get(f"{col}{row}") for col in cols)
            if values == (None, None, None):
                continue
            x, zs, zb = values
            require(all(value is None or (isinstance(value, float) and isfinite(value)) for value in values),
                    f"t={timestamp} s row {row}: expected finite numeric cells")
            if x is None and zs is None and zb is not None:
                bed_only += 1
                continue
            require(None not in values, f"t={timestamp} s row {row}: incomplete georeferenced triple")
            require(not points or x > points[-1].x_m, f"t={timestamp} s row {row}: non-increasing x")
            points.append(Point(row, x, zs, zb))
        require(points, f"t={timestamp} s: expected at least one corrected triple")
        profiles[timestamp] = points, bed_only
    return profiles


def sample(points, x_m):
    for point in points:
        if point.x_m == x_m:
            return "exact", point.zs_m, point.zb_m, point.row, point.row
    for left, right in zip(points, points[1:]):
        if left.x_m < x_m < right.x_m:
            rows = left.row, right.row
            if rows in WINDOW_JOINS or right.row != left.row + 1:
                return "spatial_gap", None, None, *rows
            weight = (x_m - left.x_m) / (right.x_m - left.x_m)
            zs_m = left.zs_m + weight * (right.zs_m - left.zs_m)
            zb_m = left.zb_m + weight * (right.zb_m - left.zb_m)
            return "spatial_linear", zs_m, zb_m, *rows
    return "outside_observed_surface", None, None, None, None


def samples_and_summary(profiles):
    samples = []
    summaries = []
    for x_m in sorted((*PROBES_M, *DIAGNOSTICS)):
        observed = []
        mask = DIAGNOSTICS.get(x_m)
        for t_s, (points, _) in profiles.items():
            status, zs_m, zb_m, left, right = (mask, None, None, None, None) if mask else sample(points, x_m)
            depth_m = zs_m - zb_m if zs_m is not None else None
            samples.append((x_m, t_s, status, left, right, zs_m, zb_m, depth_m))
            if depth_m is not None:
                observed.append((t_s, depth_m))
        if x_m not in PROBES_M:
            continue
        first_positive = next((t for t, depth in observed if depth > 0), None)
        peak = max(observed, key=lambda pair: pair[1], default=(None, None))
        condition_interval = None
        if first_positive is not None and first_positive > 0:
            condition_interval = {"open_lower_s": 0, "closed_upper_s": first_positive}
        summaries.append({
            "x_m": x_m,
            "observed_count": len(observed),
            "positive_depth_recorded_by_s": first_positive,
            "initial_condition_interval": condition_interval,
            "last_explicit_dry_sample_s": None,
            "sampled_peak_time_s": peak[0],
            "sampled_peak_depth_m": peak[1],
        })
    return samples, summaries


def csv_text(header, rows):
    stream = StringIO()
    writer = csv.writer(stream, lineterminator="\n")
    writer.writerow(header)
    writer.writerows(rows)
    return stream.getvalue()


def spatial_gaps(profiles):
    widths = {rows: [] for rows in sorted(WINDOW_JOINS)}
    local = []
    for points, _ in profiles.values():
        for left, right in zip(points, points[1:]):
            rows = left.row, right.row
            width = right.x_m - left.x_m
            if rows in widths:
                widths[rows].append(width)
            elif right.row == left.row + 1:
                local.append(width)
    joins = [
        {"source_rows": rows, "present_samples": len(values),
         "width_min_m": min(values), "width_max_m": max(values)}
        for rows, values in widths.items()
    ]
    return {"joins": joins, "largest_local_spacing_m": max(local)}


def outputs(cache):
    originals, provenance = read_pinned(cache)
    steady_info = sheet(originals[STEADY], "Info")["A1"]
    require("steady state conditions" in steady_info and "averaging" in steady_info,
            "M01 source is not the steady workbook")
    transient = originals[TRANSIENT]
    cells = sheet(transient, "Exp1")
    timestamps = check_transient_headers(sheet(transient, "Info"), cells)
    profiles = extract_profiles(cells, timestamps)
    samples, summary = samples_and_summary(profiles)
    ends = []
    for t_s, (points, bed_only) in profiles.items():
        end = points[-1]
        ends.append((
            t_s, len(points), bed_only, points[0].x_m, end.row, end.x_m, end.zs_m, end.zb_m, end.depth_m,
        ))
    snapshot_fields = (
        "t_s", "corrected_triples", "bed_only_without_x_or_zs", "first_x_m", "last_source_row",
        "last_observed_x_m", "last_zs_m", "last_zb_m", "last_depth_m",
    )
    sample_fields = ("x_m", "t_s", "status", "left_source_row", "right_source_row", "zs_m", "zb_m", "depth_m")
    report = {
        **provenance,
        "sheet": "Exp1",
        "dataset_used_for_observations": TRANSIENT,
        "comparison_window_s": [timestamps[0], timestamps[-1]],
        "spatial_gaps": spatial_gaps(profiles),
        "gate_location_m": 9.275,
        "outlet_location_m": 15.0,
        "arrival_intervals": (
            "Conditional on the published initially dry setup and its alignment with t = 0 s"
        ),
        "probes": summary,
    }
    return {
        "snapshots.csv": csv_text(snapshot_fields, ends),
        "probes.csv": csv_text(sample_fields, samples),
        "summary.json": json.dumps(report, indent=2, allow_nan=False) + "\n",
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, default=ROOT / "data/cache")
    parser.add_argument("--output", type=Path, default=HERE)
    parser.add_argument("--write", action="store_true", help="write the tables instead of checking them")
    options = parser.parse_args()
    for name, result in outputs(options.cache).items():
        target = options.output / name
        if options.write:
            target.write_bytes(result.encode("utf-8"))
        else:
            require(target.read_bytes() == result.encode("utf-8"), f"{name}: replay differs")
        print(f"{'Wrote' if options.write else 'Verified'} {name}")


if __name__ == "__main__":
    main()

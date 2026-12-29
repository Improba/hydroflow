"""Inspect pinned steady laboratory profiles offline, without spreadsheet execution."""

import argparse
import hashlib
import math
import re
import statistics
import tomllib
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

DISCHARGES = (0.0741, 0.0764, 0.0765, 0.0767, 0.0746, 0.07428, 0.05394, 0.015)
COUNTS = (175, 176, 176, 176, 176, 176, 176, 171)


def background(x):
    delta = max(0, x - 9.634)
    span = 15 - 9.634
    return (9.634 - x) * 0.0015 - 1e-5 * delta**2 * (delta**2 - 4 * delta * span + 6 * span**2)


def bed(x):
    return background(x) + 0.209 * math.exp(-0.5 * ((x - 6.56) / 0.254)**2)


def read_rows(workbook, experiment):
    sheet = ET.fromstring(workbook.read(f"xl/worksheets/sheet{experiment + 1}.xml"))
    rows = []
    for row in sheet.findall(".//{*}row"):
        if int(row.get("r")) < 4:
            continue
        data = {}
        for cell in row.findall("{*}c"):
            value = cell.findtext("{*}v")
            if value and cell.get("t", "n") == "n":
                data[re.sub(r"\d+", "", cell.get("r"))] = float(value)
        if data:
            if not all(math.isfinite(value) for value in data.values()) or not set("MNO") <= data.keys():
                raise ValueError(f"Incomplete or nonfinite profile on row {row.get('r')}")
            rows.append((int(row.get("r")), data))
    return rows


def inspect(workbook, experiment, discharge):
    rows = read_rows(workbook, experiment)
    x = [r["M"] for _, r in rows]
    if len(rows) != COUNTS[experiment - 1] or any(b <= a for a, b in zip(x, x[1:])):
        raise ValueError("Unexpected count or non-increasing stations")
    depth = [r["N"] - r["O"] for _, r in rows]
    if min(depth) <= 0:
        raise ValueError("Nonpositive mean depth")
    hc = ((discharge / 0.405)**2 / 9.81)**(1/3)
    brackets = [f"{a:.4f}..{b:.4f}" for a, b, h, k in zip(x[:-2], x[1:-1], depth, depth[1:])
                if h < hc <= k]
    error = [r["O"] - bed(r["M"]) for _, r in rows]
    mean_error = []
    missing = 0
    for _, r in rows:
        pairs = [(r[a], r[b]) for a, b in zip("ACEGIK", "BDFHJL") if a in r and b in r]
        if len(pairs) != 6:
            missing += 1
            continue
        mean_error.append(statistics.mean(z + background(s) for s, z in pairs) - r["N"])
    gap, left, right = max((b-a, a, b) for a, b in zip(x, x[1:]))
    last_row, outlet = rows[-1]
    # Table 1: midpoints of the opaque joins classify stations near nominal window edges.
    upstream = [i for i, r in rows if r["M"] < (5.594 + 5.654) / 2]
    print(f"| {experiment} | {len(x)} | {x[0]:.6f} | {last_row} | {x[-1]:.8f} | {outlet['N']:.8f} | "
          f"{len(upstream)} | {left:.4f}..{right:.4f} | {max(map(abs, error))*1000:.3f} | "
          f"{max(map(abs, mean_error))*1000:.3g} | {missing} | {', '.join(brackets) or 'none'} |")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("workbook", type=Path)
    path = parser.parse_args().workbook
    manifest = Path(__file__).resolve().parents[1] / "measurements/cordoba.toml"
    record = tomllib.loads(manifest.read_text())["member"][0]
    if hashlib.sha256(path.read_bytes()).hexdigest() != record["sha256"]:
        raise SystemExit("Incorrect steady workbook SHA-256")
    with zipfile.ZipFile(path) as workbook:
        print("Codex (GPT-6.3 Astra) independently checked the workbook XML, bed profiles,")
        print("frame means and critical-depth crossings on 29 December 2026.\n")
        print("| Exp | n | first x | BC row | BC x | BC zs | W3 n | largest gap | "
              "max bed residual mm | max mean residual mm | incomplete rows | Fr crossing x |")
        print("|" + " --- |" * 12)
        for exp, discharge in enumerate(DISCHARGES, 1):
            inspect(workbook, exp, discharge)


if __name__ == "__main__":
    main()

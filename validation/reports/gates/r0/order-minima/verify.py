"""Recompute finite-grid minima from proof endpoints before checking independent observations."""
from fractions import Fraction as Q
from hashlib import sha256
from itertools import pairwise
import json
from math import isfinite, log2
from pathlib import Path
import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
# Canonical cases from ea443cdd, excluding only review, promotion and threshold fields.
CASES = {
    "a12": "cd504bceacb72664b79fe6a57f60dc303bbd6268fb11910dc7565c9fb74d8010",
    "l01": "33a6cfc807eddbffee9b5624b6a5e217abedcbb0405610e4bbe8be79e5f2fcb7",
    "l10": "bc10fbf746c4eb4e87c5ee4680e4ab7ac58b8595b6adcbe3282b96deb7924c1c",
}
PROOFS = {
    "order-certificate": "33dbd902ace71038e3b2b10b516bea46599e95284b97c82b1b6463ddcf876e43",
    "wet-shock": "852a7c43178410d23e18cdf944a7c908146bfa13f31f189078cc9ab0915170d4",
    "dry-front": "dd1d0206f27dba3887d5c57bbb3f71d67cc6ff4eb07fafbbd94b5ae47e1c43d8",
    "vortex-orders": "80e735055caeb3ac5b3d5357ffeabf88f0cbb75d5ec67f740c0723b6ce0003a6",
}


def require(ok, detail):
    if not ok:
        raise ValueError(detail)


def read(path, digest):
    data = path.read_bytes()
    require(sha256(data).hexdigest() == digest, path)
    return data.decode()


def case(prefix):
    file, = (ROOT / "validation/cases").glob(f"{prefix}-*/case.toml")
    data = tomllib.loads(file.read_text())
    del data["status"], data["verification"]
    limits = {}
    for metric in data["metric"]:
        limit, = metric.pop("threshold")
        limits[metric["name"]] = limit
    require(sha256(json.dumps(data, sort_keys=True).encode()).hexdigest() == CASES[prefix], file)
    read(ROOT / data["model"], "9ae2cdbe7b46a347cc74104f2e302862e3b06d8a18f40de5070daf3690d8d6b7")
    for item in data["reference"]["files"]:
        read(ROOT / item["path"], item["sha256"])
    return data, limits


def rows(proof):
    data = read(HERE.parent / proof / "results.txt", PROOFS[proof])
    return [line.split() for line in data.splitlines()]


def strip(proof, grids):
    # Active-strip decimal endpoints identify binary64 numbers.
    # The dry-front program prints outward decimal bounds directly.
    bounds, controls = [], []
    endpoint = Q if proof == "dry-front" else lambda x: Q(float(x))
    for row in rows(proof):
        if row[0].isdigit() and len(row) == 7:
            controls.append(endpoint(row[-1]))  # dry-front adjacent ratios
        elif row[0].isdigit():
            require(int(row[0]) == grids[len(bounds)], proof)
            bounds.append((int(row[1]), endpoint(row[-2]), endpoint(row[-1])))
        elif row[0] in ("constant-depth", "ratio"):
            controls.append(endpoint(row[-1]))
    return bounds, controls


def vortex(field, grids):
    records = {"flat": [], "curved": []}
    for row in rows("vortex-orders"):
        if row[0] in records and row[1].isdigit():
            series = records[row[0]]
            require(int(row[1]) == grids[len(series)], field)
            steps = int(row[2])
        elif row[0] == field:
            series.append((steps, Q(row[1]), Q(row[2])))
    return records["curved"], records["flat"]


def criterion(bounds, smooth):
    require(all(0 < lo <= hi for _, lo, hi in bounds), "invalid enclosure")
    ratios = [a[1]/b[2] for a, b in pairwise(bounds)]
    require(len(ratios) >= 2, "short grid sequence")
    # r >= 2^(k/10) iff r^10 >= 2^k. All quantities here are rational.
    smallest = min(ratios)**10
    k = 8 if smooth else max(i for i in range(11) if smallest >= 2**i)
    require(k > 0 and smallest >= 2**k, "unproved criterion")
    return k


def slopes(values):
    require(len(values) >= 3 and all(isfinite(x) and x > 0 for x in values), "invalid series")
    return [log2(a/b) for a, b in pairwise(values)]


def negative_tests():
    for value in (0, -1, float("nan"), float("inf")):
        try:
            slopes([2, value, 1])
        except ValueError:
            continue
        raise ValueError("invalid error accepted")
    require(min(slopes([4, 4, 2])) == 0, "last pair only")
    try:
        criterion([(1, Q(1), Q(2))]*3, True)
    except ValueError:
        return
    raise ValueError("overlapping enclosures accepted")


def check(prefix, metric, limit, source, proof, name, field=None):
    grids = metric["grids"]
    require(all(2*a == b for a, b in pairwise(grids)), "grid ratio")
    if field is None:
        bounds, upper = strip(proof, grids)
    else:
        bounds, degraded = vortex(field, grids)
        upper = [a[2]/b[1] for a, b in pairwise(degraded)]
    k = criterion(bounds, prefix != "l01")
    require(len(upper) == len(grids)-1 and min(upper)**10 < 2**k, "control inconclusive")
    require((limit["config"], limit["kind"], limit["basis"]) == ("order1", "min", "theory"), name)
    require(limit["value"] == k/10 and source in limit["justification"], metric["name"])

    independent = json.loads(read(
        HERE / "series.json", "ebf03c79b5f4892cd2ff5a6219d5453917e07e10c36844aa88e1498aed489e6c"
    ))[name]
    nominal, control = [], []
    updates = 0
    for i, (n, record, (steps, lo, hi)) in enumerate(zip(grids, independent, bounds, strict=True)):
        require(n == record["N"], name)
        if field is None:
            require(record["steps"] == [steps, steps], name)
            nominal.append(max(record["errors_xy"]))
            control.append(record["control"])
            updates += 2*4*n*steps
        else:
            index = ["h", "qx", "qy"].index(field)
            nominal.append(record["curved"]["errors"][index])
            control.append(record["flat"]["errors"][index])
            count, a, b = degraded[i]
            require(count == record["flat"]["steps"] and a <= control[-1] <= b, "flat replay")
            require(record["curved"]["steps"] == steps, name)
            updates += n*n*steps
        require(lo <= nominal[-1] <= hi, f"{name} {field} {n} outside bounds")

    bad, good = slopes(control), slopes(nominal)
    require(min(bad) < k/10 <= min(good), "failed discrimination")
    return {
        "case": prefix, "metric": metric["name"], "theory_min": k/10,
        "grids": grids, "oracle_orders": good, "oracle_min": min(good),
        "control_orders": bad, "control_min": min(bad),
        "updates_per_run_across_grids": updates,
    }


def verify():
    negative_tests()
    mapping = {
        "a12": [("projet2026strip", "order-certificate", "simple_wave")],
        "l01": [("projet2026shock", "wet-shock", "stoker"),
                ("projet2026dryfront", "dry-front", "ritter")],
        "l10": [("projet2026vortexorders", "vortex-orders", "vortex", x) for x in ("h", "qx", "qy")],
    }
    output = []
    for prefix, witnesses in mapping.items():
        data, limits = case(prefix)
        for metric, witness in zip(data["metric"], witnesses, strict=True):
            output.append(check(prefix, metric, limits[metric["name"]], *witness))
    print(json.dumps(output, indent=2, allow_nan=False))


if __name__ == "__main__":
    verify()

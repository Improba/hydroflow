"""Pack or verify the fixed zoom evidence offline. Never launch a solver or modify the trial."""

import argparse
import hashlib
import json
from pathlib import Path
import re
from struct import pack

import zoom_reference as exact
import zoom_scores as scores
from zoom_trace import read_history

ROOT = Path(__file__).resolve().parents[2]
REPORT = ROOT / "validation/reports/gates/d3/zoom"
REVISION = "e52b341233cdcc870b9ac63ed0bb785338e38576"
NAMES = ("reference", "accuracy", "synthetic", "mutations", "decision")
COMPONENTS = ("mass", "advection", "pressure", "tangent", "source", "normal")


def require(ok, label):
    if not ok:
        raise ValueError(label)


def read(path):
    return json.loads(path.read_bytes())


def digest(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def encode(data):
    return json.dumps(data, sort_keys=True, separators=(",", ":"), allow_nan=False).encode() + b"\n"


def under(root, key):
    path = (root / key).resolve()
    require(path.is_relative_to(root.resolve()) and path.is_file(), "invalid evidence file")
    return path


def archive(part, record=None):
    """Match actual files, manifest, CLI response and (when traced) run receipt."""
    manifest = read(part / "response.json")
    folder, = (part / "store").glob("run-*")
    require(manifest == read(folder / "manifest.json") and manifest["run_id"] == folder.name,
            "manifest or run mismatch")
    require(manifest["engine"]["threads"] == 1 and manifest["engine"]["precision"] == "f64",
            "different worker count or precision")
    files = {}
    for item in manifest["artefacts"]:
        path = under(folder, item["path"])
        require(path.stat().st_size == item["size_bytes"] and digest(path) == item["sha256"],
                "changed artefact")
        if item["path"] not in ("events.jsonl", "study.resolved.json"):
            files[item["path"]] = item["sha256"]
    study = digest(part / "study.json")
    resolved = digest(folder / "study.resolved.json")
    require(resolved == manifest["resolved_study_sha256"], "resolved study")
    if record:
        history = part / "history.bin"
        require(record["id"] == folder.name and record["request_sha256"] == study
                and record["resolved_sha256"] == resolved
                and record["manifest_sha256"] == digest(folder / "manifest.json")
                and record["history_bytes"] == history.stat().st_size
                and record["history_sha256"] == digest(history)
                and record["exit"] == manifest["exit_code"]
                and record["archive_bytes"] == sum(p.stat().st_size for p in folder.rglob("*")
                                                   if p.is_file()), "run receipt")
        if "steps" in record:
            require(record["steps"] == manifest["diagnostics"]["step_count"], "step count")
        record["id"] = hashlib.sha256(folder.name.encode()).hexdigest()
    fields = dict(files=files, diagnostics=manifest["diagnostics"], warnings=manifest["warnings"],
                  resolved=resolved)
    return dict(study=study, fields=fields)


def request(folder, row, warm, timed):
    name = row["name"]
    receipt = read(folder / "receipt.json")
    require(receipt == {k: row[k] for k in receipt}, "request receipt")
    if timed:
        timing = {k: v for k, v in row.items() if k not in ("valid", "verification_sha256")}
        require(timing == read(folder / "timing.json"), "timing changed")
    for key, pin, field in (("outputs", "output_sha256", "outputs"),
                            ("verification", "verification_sha256", "audits")):
        path = folder / (key+".json")
        require(digest(path) == row[pin] and read(path) == warm[field][name], "repeat changed")
    for i, record in enumerate(row["runs"]):
        checked = archive(folder / str(i), record)
        require(checked == warm["numerical"][name][i], "archive changed")


def adverse(work):
    tests = read(work / "adverse.json")
    records = {r["id"]: (p.parent, r) for p in (work / "adverse").glob("*/verification.json")
               for r in [read(p)]}
    for key, test in tests.items():
        folder, saved = records.pop(test["id"])
        if key.startswith("discharge-"):
            x = key.split("-")[1]
            pairs = zip(saved["stage_m"][x], tests["fine"]["stage_m"][x], strict=True)
            saved["max_stage_difference_m"] = max(abs(a-b) for a, b in pairs)
        require(test == saved, "adverse record changed")
        archive(folder, test)
    require(not records, "unreported challenge")
    return tests


def compress(folder, cut):
    """One donor interval per row. Keep actual dt and the two applied normal fluxes."""
    a, b = [read_history(folder / str(i) / "history.bin", include_state=False, include_walls=False)
            for i in range(2)]
    rows = []
    steps = iter(b.steps)
    for donor in a.steps:
        f = donor.faces[cut][0]
        h, u, v = f.trace_left
        q, normal, nr, tangent = f.flux
        require(f.left[0] == h and normal == nr and v == tangent == 0., "unsupported donor")
        payload, clock = None, []
        while True:
            local = next(steps)
            g = local.faces["west"][0]
            current = [g.trace_left[1], g.flux[1]]
            if payload is None:
                payload = current
            require(payload == current and g.trace_left == (h, current[0], 0.)
                    and g.flux == (q, current[1], current[1], 0.), "variable local inlet")
            require(local.start+local.dt == local.end <= donor.end, "lossy local clock")
            clock.append(local.dt)
            if donor.end == local.end:
                break
        rows.append([donor.end, donor.dt, h, q, u, normal, *payload, clock])
    require(next(steps, None) is None, "trailing local steps")
    return rows


def collect(work):
    pins = read(work / "before-timing.json")
    for key, value in pins.items():
        require(digest(under(work, key)) == value, "pre-timing pin")
    build = read(work / "build.json")
    require(build["revision"] == REVISION and digest(work / "trace.diff") == build["patch"],
            "trial revision or instrumentation")
    for key, value in build["binaries"].items():
        require(digest(under(work, key)) == value, "binary changed")
    for key, value in build["files"].items():
        require(digest(under(ROOT, key)) == value, "source changed: "+key)
    report = {name: read(work / (name+".json")) for name in NAMES}
    warm = read(work / "warm.json")
    stock = read(work / "stock.json")
    for name in "CF":
        original = archive(work / ("stock-"+name))
        require(original["fields"] == stock[name], "stock mismatch")
        for key in ("CAB" if name == "C" else "F"):
            require(original == warm["numerical"][key][0], "instrumented run differs")
    timed = read(work / "requests.json")["rows"]
    for row in warm["warm"].values():
        request(work / ("warm-"+row["name"]), row, warm, False)
    for i, row in enumerate(timed, 1):
        request(work / f"request-{i}", row, warm, True)
    source = dict(trial=build, environment=read(work / "environment.json"),
                  started=read(work / "start.json"), raw_sha256={p.name: digest(p)
                  for p in sorted(work.glob("*.json"))}, stock_matches_instrumented=["C", "F"],
                  numerical_sha256={k: [scores.output_sha256(r) for r in records]
                                    for k, records in warm["numerical"].items()})
    report.update(provenance=source, series=warm["outputs"], ledger=warm["audits"],
                  requests=dict(rows=timed, warm=warm["warm"]), adverse=adverse(work))
    for key, x in (("A", 128), ("B", 160)):
        report["transfer-"+key.lower()] = compress(work / ("warm-"+key), x)
    return report


class Sum:
    """Compensated accumulation of the two transferred amounts."""

    def __init__(self):
        self.value = self.carry = 0.

    def add(self, x):
        a = self.value
        self.value = a+x
        self.carry += (a-self.value)+x if abs(a) >= abs(x) else (x-self.value)+a
        return self.value+self.carry


def replay(rows, width, emit):
    """Rebuild the six component records and the exact binary prefix digest."""
    sha = hashlib.sha256()
    totals = [(Sum(), Sum()) for _ in COMPONENTS]
    worst = dict.fromkeys(COMPONENTS, 0.)
    prefix = worst.copy()
    start = end = 0.
    for stop, dt, h, q, u, normal, velocity, applied, clock in rows:
        pressure = .5*9.81*h**2
        left = (q, h*u**2, pressure, 0., 0., normal)
        right = (q, h*velocity**2, pressure, 0., 0., applied)
        for local_dt in clock:
            t = end
            end += local_dt
            require(start <= t < end <= stop, "step coverage")
            share = dt*((end-t)/(stop-start))
            records = []
            for key, p, r, (out, into) in zip(COMPONENTS, left, right, totals, strict=True):
                a, b = p*width*share, r*width*local_dt
                delta = out.add(a)-into.add(b)
                sha.update(pack("<5d", end, a, b, a-b, delta))
                worst[key] = max(worst[key], abs(a-b))
                prefix[key] = max(prefix[key], abs(delta))
                records.append([key, a, b, a-b, delta])
            if emit:
                print(json.dumps([end, width, records], separators=(",", ":")))
        require(stop == end, "missed donor knot")
        start = stop
    require(end == 36., "truncated ledger")
    return dict(history_sha256=sha.hexdigest(), interval_max_abs=worst, prefix_max_abs=prefix)


def check(report, expand=None):
    ref = exact.reference()
    require(report["reference"] == ref and scores.controls(ref) == report["synthetic"]["scores"],
            "reference or control mismatch")
    comparison = scores.compare(report["series"], ref)
    require(comparison == report["accuracy"], "accuracy mismatch")
    timing = report["requests"]
    for row in [*timing["rows"], *timing["warm"].values()]:
        name = row["name"]
        require(row["valid"] and row["verification_sha256"] == scores.output_sha256(report["ledger"][name])
                and row["output_sha256"] == comparison[name]["output_sha256"], "unmatched result")
    require(scores.decision(timing["rows"], comparison, True) == report["decision"], "decision mismatch")
    for key, record in report["adverse"].items():
        require(record["audit"]["eligible"] == (key == "plain"), "adverse eligibility")
        if key.startswith("wall-"):
            dx = float(key.split("-")[1])
            for cut, values in record["arrivals"].items():
                require(len(values) == 8/dx, "missing arrival")
                for point in values:
                    require(point == exact.arrival(int(cut), dx, point["observed_s"], point["dt_s"]),
                            "arrival mismatch")
    for name in ("A", "B"):
        data = report["transfer-"+name.lower()]
        target = report["ledger"][name]["transfer"]
        require(sum(len(row[-1]) for row in data)*32 == target["intersections"], "width coverage")
        for width in (.25, 1., 8.):
            require(replay(data, width, expand == name) == target["by_width_m"][str(width)],
                    f"ledger mismatch at {name}, {width}")
    raw = report["provenance"]["raw_sha256"]
    for name in (*NAMES, "build", "environment"):
        obj = report[name] if name in NAMES else report["provenance"]["trial" if name == "build" else name]
        require(scores.output_sha256(obj) == raw[name+".json"], "record mismatch: "+name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--collect", metavar="LABEL")
    parser.add_argument("--ledger", choices=["A", "B"])
    args = parser.parse_args()
    if args.collect:
        require(re.fullmatch("[a-zA-Z0-9-]+", args.collect), "invalid trial label")
        report = collect(ROOT / ".work" / args.collect)
        check(report)
        blobs = {k+".json": encode(v) for k, v in report.items()}
        for raw in blobs.values():
            require(not re.search(rb"/home/|/tmp/|run-[0-9a-f]{12}|\.work/", raw), "private path")
        pins = {k: hashlib.sha256(b).hexdigest() for k, b in blobs.items()}
        blobs["checksums.json"] = encode(pins)
        for name, blob in blobs.items():
            path = REPORT / name
            if path.exists():
                require(path.read_bytes() == blob, "refusing to overwrite "+name)
            else:
                with path.open("xb") as file:
                    file.write(blob)
    pins = read(REPORT / "checksums.json")
    for name, sha in pins.items():
        require(digest(under(REPORT, name)) == sha, "archive checksum: "+name)
    check({Path(k).stem: read(REPORT / k) for k in pins}, args.ledger)
    if not args.ledger:
        print(f"Verified {len(pins)} records, 16 timed publications and both transfer ledgers.")


if __name__ == "__main__":
    main()

"""Measure the preregistered horizontal zoom. No modification to the production engine."""

import argparse
from datetime import datetime, timezone
from pathlib import Path
import sys
import time
import traceback

sys.path.insert(0, str(Path(__file__).resolve().parent))

import zoom_build
import zoom_ledger as ledger
import zoom_reference
import zoom_run
import zoom_scores as scores
from zoom_adverse import adverse
from zoom_study import ROOT, digest, read, require, study, verify, write

# End of the second calendar day in Europe/Paris, counting 30 December as day one.
STOP = datetime(2026, 12, 31, 23, tzinfo=timezone.utc).timestamp()


def checkpoint(label):
    require(time.time() < STOP, "D3-0 window ended")
    print(datetime.now(timezone.utc).isoformat(), label, flush=True)


def stock(work):
    results = {}
    for name in "CF":
        folder = work / f"stock-{name}"
        _, dx = scores.LAYOUT[name][0]
        zoom_run.invoke(work / "stock/hydroflow", folder, study(dx), traced=False)
        results[name] = verify(folder)
    return results


def warm_up(work, binary, core, normal):
    warm, numerical, outputs, audits = {}, {}, {}, {}
    for name in scores.LAYOUT:
        checkpoint(f"warm {name}")
        folder = work / f"warm-{name}"
        row = zoom_run.measure(binary, folder, name, core)
        numerical[name], outputs[name], audits[name] = zoom_run.verify_request(folder, row)
        require(numerical[name][0]["fields"] == normal["F" if name == "F" else "C"],
                "Different uniform results with instrumentation")
        warm[name] = row
    return dict(warm=warm, numerical=numerical, outputs=outputs, audits=audits)


def controls(work, binary, core):
    reference = zoom_reference.reference()
    write(work / "reference.json", reference)
    checks = dict(scores=scores.controls(reference), ledger=ledger.controls())
    write(work / "synthetic.json", checks)
    checkpoint("stock D1")
    normal = stock(work)
    write(work / "stock.json", normal)
    checkpoint("wall and discharge")
    physical = adverse(binary, work / "adverse")
    write(work / "adverse.json", physical)
    warm = warm_up(work, binary, core, normal)
    mutations = {}
    for name in "AB":
        donor = zoom_run.load_bound(work / f"warm-{name}/0", warm["warm"][name]["runs"][0])
        cut = scores.LAYOUT[name][1][0]
        mutations[name] = ledger.mutations(donor, cut)
    write(work / "mutations.json", mutations)
    write(work / "warm.json", warm)
    comparison = scores.compare(warm["outputs"], reference)
    write(work / "accuracy.json", comparison)
    return warm, comparison


def experiment(work, core):
    zoom_build.freeze(work, core)
    binary = work / "observed/hydroflow"
    warm, comparison = controls(work, binary, core)
    pins = {f.name: digest(f) for f in work.glob("*.json")}
    write(work / "before-timing.json", pins)
    rows = []
    for i, name in enumerate(scores.ORDER):
        checkpoint(f"block {i//4 + 1}, request {i+1} {name}")
        folder = work / f"request-{i+1}"
        row = zoom_run.measure(binary, folder, name, core)
        write(folder / "timing.json", row)
        rows.append(row)
    for i, row in enumerate(rows):
        checkpoint(f"audit {i+1}")
        folder = work / f"request-{i+1}"
        require(row == read(folder / "timing.json"), "Changed timing receipt")
        name = row["name"]
        _, out, _ = zoom_run.verify_request(folder, row, warm["numerical"][name])
        require(out == warm["outputs"][name], "Published signal changed")
    require(all(digest(work / k) == v for k, v in pins.items()), "Changed trial pins")
    require(zoom_build.binaries(work) == read(work / "build.json")["binaries"], "Executable changed")
    require(zoom_build.identity()["revision"] == read(work / "build.json")["revision"], "Source changed")
    write(work / "requests.json", {"rows": rows})
    decision = scores.decision(rows, comparison, True)
    checkpoint("decision")
    write(work / "decision.json", decision)
    print("Benefit demonstrated:", decision["passed"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("task", choices=["zoom"])
    parser.add_argument("--label", default="zoom")
    parser.add_argument("--core", type=int, default=10)
    parser.add_argument("--stage", choices=["all", "build", "trial"], default="all")
    args = parser.parse_args()
    require(args.label.isascii() and args.label.replace("-", "").isalnum(), "Invalid label")
    work = ROOT / ".work" / args.label
    checkpoint("start")
    if args.stage in ("build", "all"):
        zoom_build.prepare(work)
    if args.stage in ("trial", "all"):
        require(not (work / "start.json").exists(), "Do not replace an earlier trial")
        write(work / "start.json", dict(started_utc=datetime.now(timezone.utc).isoformat()))
        try:
            experiment(work, args.core)
        except Exception:
            (work / "failure.txt").write_text(traceback.format_exc(), encoding="utf-8")
            raise


if __name__ == "__main__":
    main()

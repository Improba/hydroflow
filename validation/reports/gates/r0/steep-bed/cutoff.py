"""Probe whether TELEMAC's depth clipping matches L06's momentum-only cutoff."""

import argparse
import json
from pathlib import Path
import subprocess
import sys
import tomllib

import numpy as np


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("image")
    args = parser.parse_args()
    sys.path.insert(0, str(args.input))
    from replay import analyze, digest, generate

    setup_path = args.input / "a06.toml"
    cutoff_path = args.input / "l06.toml"
    ritter_path = args.input / "ritter.csv"
    a06 = tomllib.loads(setup_path.read_text())
    l06 = tomllib.loads(cutoff_path.read_text())
    ritter = np.loadtxt(ritter_path, delimiter=",")
    assert a06["reference"]["files"][0]["sha256"] == digest(ritter_path)
    setups = [(h, "NO") for h in l06["setup"]["dry_depth_thresholds_m"]]
    setups.append((max(l06["setup"]["dry_depth_thresholds_m"]), "YES"))
    result = []
    for cutoff, clipping in setups:
        folder = args.output / f"ritter-{cutoff:g}-clip-{clipping.lower()}"
        folder.mkdir()
        generated = generate(folder, a06["setup"], "x", 1.)
        with (folder / "strip.cas").open("a") as stream:
            stream.write(f"H CLIPPING = {clipping}\nMINIMUM VALUE OF DEPTH = {cutoff:.16g}\n")
        with (folder / "solver.log").open("x") as log:
            subprocess.run(["telemac2d.py", "strip.cas"], cwd=folder, stdout=log,
                           stderr=subprocess.STDOUT, check=True, timeout=600)
        try:
            row, _ = analyze(folder, a06["setup"], "x", generated, ritter)
        except ValueError as exc:
            files = ("grid.slf", "initial.slf", "walls.cli", "strip.cas", "result.slf", "solver.log")
            row = {"comparison_rejected": str(exc), "sha256": {name: digest(folder / name) for name in files}}
        result.append({"minimum_value_of_depth_keyword_m": cutoff, "h_clipping": clipping, **row})
        print(f"Completed {folder.name}", flush=True)
    data = {"image_id": args.image, "sha256": {p.name: digest(p) for p in
           (Path(__file__), args.input / "replay.py", setup_path, cutoff_path, ritter_path)}, "cases": result}
    (args.output / "cutoff-comparison.json").write_text(json.dumps(data, indent=2, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()

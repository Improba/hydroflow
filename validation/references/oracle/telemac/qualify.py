"""Comparer les résultats publics aux sorties de TELEMAC dans le conteneur, sans distribuer les cas."""
import hashlib
import json
import shutil
import subprocess
import sys
import time
from pathlib import Path

import numpy as np
from data_manip.formats.selafin import Selafin

EXAMPLES = Path("/opt/telemac/examples/telemac2d")
OUTPUT = Path("/results")
CASES = {
    "N1": ("dambreak", "ritter-hllc", 1e-4),
    "N2": ("dambreak", "ritter-nerd", 1e-4),
    "N3": ("malpasset", "malpasset-hllc", 1e-3),
}


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def compare(observed, expected, tolerance):
    scale = np.max(np.abs(expected))
    error = np.max(np.abs(observed - expected))
    return {"linf": float(error), "scale": float(scale), "threshold": float(tolerance * scale),
            "pass": bool(error <= tolerance * scale)}


def field(data, name):
    index = [var.strip() for var in data.varnames].index(name)
    return data.get_variables_at(len(data.tags["times"]) - 1, [index])[0].astype(np.float64)


def run(level):
    folder, case, tolerance = CASES[level]
    work = Path("/tmp") / level
    shutil.copytree(EXAMPLES / folder, work)
    steering = work / f"t2d_{case}.cas"
    reference = work / f"f2d_{case}.slf"
    result = work / f"r2d_{case}.slf"
    # Exiger une sortie nouvelle et la présence du résultat de référence d'origine.
    before = digest(reference)
    result.unlink(missing_ok=True)
    start = time.monotonic()
    with (OUTPUT / f"{level}.log").open("w") as log:
        subprocess.run(["telemac2d.py", steering.name], cwd=work, stdout=log,
                       stderr=subprocess.STDOUT, check=True, timeout=2700)
    seconds = time.monotonic() - start
    if before != digest(reference):
        raise ValueError("Le fichier de référence a changé")
    data, target = Selafin(str(result)), Selafin(str(reference))
    for key in ("meshx", "meshy", "ikle2"):
        if not np.array_equal(getattr(data, key), getattr(target, key)):
            raise ValueError(f"Grilles différentes ({key})")
    end = float(data.tags["times"][-1])
    if end != float(target.tags["times"][-1]):
        raise ValueError("Instants finaux différents")
    report = {
        "case": case, "level": level, "tolerance": tolerance,
        "duration_s": round(seconds, 3), "final_time_s": end, "nodes": int(data.npoin3),
        "sha256": {p.name: digest(p) for p in (steering, reference, result)},
        "image_id": sys.argv[2], "fields": {},
    }
    for variable in ("WATER DEPTH", "VELOCITY U", "VELOCITY V"):
        actual, expected = field(data, variable), field(target, variable)
        metrics = compare(actual, expected, tolerance)
        if level == "N1":
            shifted = actual + 10 * tolerance * metrics["scale"]
            metrics["negative_control_rejected"] = not compare(shifted, expected, tolerance)["pass"]
        analytic = "ANALYTIC SOL " + ("H" if variable == "WATER DEPTH" else variable[-1])
        if analytic in [name.strip() for name in data.varnames]:
            delta = np.abs(actual - field(data, analytic))
            metrics["analytic_same_grid"] = {"mean_abs": float(delta.mean()), "linf": float(delta.max())}
        report["fields"][variable] = metrics
    # V est informatif. Aucune condition ne porte sur un diagnostic supplémentaire.
    report["pass"] = all(report["fields"][key]["pass"] and
                         report["fields"][key].get("negative_control_rejected", True)
                         for key in ("WATER DEPTH", "VELOCITY U"))
    text = json.dumps(report, indent=2, allow_nan=False)
    (OUTPUT / f"{level}.json").write_text(text + "\n")
    print(text, flush=True)
    if not report["pass"]:
        sys.exit(1)


if __name__ == "__main__":
    run(sys.argv[1])

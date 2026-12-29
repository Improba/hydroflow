"""Offline L06 research replay. The hydraulic CLI is the sole time integrator."""
import argparse
import hashlib
import json
import math
import re
import struct
import subprocess
import sys
from importlib.metadata import version
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
ANALYTIC = ROOT / "validation/references/analytic"
BIN = ROOT / "target/ci/hydroflow"
PIN = "2b382b65239ea45971aa223705ed01a51d6b46e7a914a266f71f87dcf2cd378f"
CUTS = (1e-9, 1e-6, 1e-3)
BASE = CUTS[1]
FIELDS = ("h", "qx", "qy")
CASES = ("ritter-x", "ritter-y", "thacker")


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def field_hashes(fields):
    return {key: hashlib.sha256(np.asarray(value, dtype="<f8").tobytes()).hexdigest()
            for key, value in fields.items()}


def write(path, data):
    path.write_text(json.dumps(data, allow_nan=False, separators=(",", ":")) + "\n")


def bindings():
    protocol = HERE / "protocol.md"
    if digest(protocol) != PIN:
        raise ValueError("protocol hash mismatch")
    pins = dict(re.findall(r"^\| (validation/[^ ]+) \| ([a-f0-9]{64}) \|$", protocol.read_text(), re.M))
    for path, expected in pins.items():
        if digest(ROOT / path) != expected:
            raise ValueError(f"input hash mismatch: {path}")
    for requirement in (ROOT / "validation/references/requirements.txt").read_text().splitlines():
        package, pinned = requirement.split("==")
        if version(package) != pinned:
            raise ValueError(f"environment mismatch: {package}")
    return pins


def initial(case):
    if case == "thacker":
        sys.path.insert(0, str(ANALYTIC))
        import thacker_planar as ref

        edges = np.linspace(0, 4, 101)
        centers = (edges[:-1] + edges[1:]) / 2
        bed = ref.bed(*np.meshgrid(centers, centers))
        h, qx, qy = ref.cell_average(edges, edges, 0.0)
        nx, ny, dx, stop = 100, 100, 0.04, 4.485701465466374
    else:
        h = np.tile(np.where(np.arange(400) < 200, 0.005, 0.0), (4, 1))
        if case == "ritter-y":
            h = h.T
        ny, nx = h.shape
        bed, qx, qy = (np.zeros_like(h) for _ in range(3))
        dx, stop = 0.025, 6.0
    data = {"schema_version": 1, "nx": nx, "ny": ny, "dx": dx, "dy": dx, "gravity": 9.81,
            "cfl": 0.9, "stop": {"time": stop}}
    fields = dict(bed=bed, h=h, qx=qx, qy=qy)
    return data, {key: value.ravel() for key, value in fields.items()}


def projection(fields, cutoff):
    inactive = fields["h"] <= cutoff
    return dict(h=fields["h"], **{key: np.where(inactive, 0., fields[key]) for key in ("qx", "qy")})


def fixtures():
    results = []
    for s in (*CUTS, 0.01):
        h = np.array([np.nextafter(s, 0.), s, np.nextafter(s, np.inf)])
        raw = dict(h=h, qx=np.array([1., 2., 3.]), qy=np.array([-1., -2., -3.]))
        out = projection(raw, s)
        assert np.array_equal(out["qx"], [0., 0., 3.]) and np.array_equal(out["qy"], [0., 0., -3.])
        assert out["h"].tobytes() == h.tobytes()
        results.append(dict(s=s, masked=int(sum(h <= s)), raw={k: v.tolist() for k, v in raw.items()},
                            effective={k: v.tolist() for k, v in out.items()}))
    return results


def spread(errors):
    if len(errors) != 3 or any(v is None or not math.isfinite(v) for v in errors) or errors[1] <= 0:
        return None
    return max(abs(v-errors[1]) / errors[1] for v in (errors[0], errors[2]))


def inspect_trace(path, meta, raw, case, cutoff, ref):
    size = meta["nx"] * meta["ny"]
    stride = 16 + 24 * size
    times, inactive_counts, mass_changes = [], [], []
    expected = projection(raw, cutoff)
    initial_hashes = field_hashes(expected)
    area = meta["dx"] * meta["dy"]
    volume = float(np.sum(raw["h"]) * area)
    with path.open("rb") as stream:
        while packet := stream.read(stride):
            if len(packet) != stride:
                raise ValueError("partial trace record")
            step, t = struct.unpack_from("<Qd", packet)
            if step != len(times) or not math.isfinite(t) or (t <= times[-1] if times else t != 0.):
                raise ValueError("invalid accepted time or step")
            values = np.frombuffer(packet, dtype="<f8", offset=16).reshape(3, size)
            h, qx, qy = values
            inactive = h <= cutoff
            if (not np.isfinite(values).all() or (h < 0.).any()
                    or np.any(qx[inactive]) or np.any(qy[inactive])):
                raise ValueError(f"invalid state at step {step}")
            current = dict(zip(FIELDS, values))
            if step == 0 and field_hashes(current) != initial_hashes:
                raise ValueError("effective initial field mismatch")
            times.append(t)
            mass_changes.append(float(h.sum() * area - volume))
            inactive_counts.append(int(inactive.sum()))
    if not times or times[-1] != meta["stop"]["time"]:
        raise ValueError("missing final time")
    result = dict(times_s=times, volume_change_m3=mass_changes, inactive_cells=inactive_counts,
                  effective_initial=initial_hashes, final=field_hashes(current), raw_volume_m3=volume,
                  initial_suppressed={k: int(np.count_nonzero(raw[k][raw["h"] <= cutoff]))
                                      for k in ("qx", "qy")})
    if case == "thacker":
        result["error"] = float(np.abs(h-ref).sum() * area)
    else:
        def rows(array):
            grid = array.reshape(meta["ny"], meta["nx"])
            return grid if case == "ritter-x" else grid.T
        depth = rows(h)
        errors = np.abs(depth-ref).sum(axis=1) * meta["dx"]
        result.update(error=float(errors.max()), row_errors=errors.tolist(),
                      downstream_volume_m3=float(depth[:, 200:].sum() * area),
                      longitudinal_q=rows(qx if case == "ritter-x" else qy).tolist())
    return result


def summarize(arms):
    def group(kind, case, s):
        return arms[f"{kind}_{case}_{s:g}"]

    result = {}
    for family, members in (("ritter", CASES[:2]), ("thacker", CASES[2:])):
        for kind in ("nominal", "ignored"):
            errors = []
            for s in CUTS:
                values = [group(kind, case, s).get("error") for case in members]
                errors.append(max(values) if all(v is not None and math.isfinite(v) for v in values)
                              else None)
            baseline = errors[1]
            differences = [None if v is None or baseline is None else v-baseline for v in errors]
            result[f"{family}_{kind}"] = dict(errors=errors, signed_differences=differences,
                                              relative_spread=spread(errors))
    for case in CASES:
        baseline = group("nominal", case, BASE).get("trace_sha256")
        candidates = [group("ignored", case, s) for s in CUTS] + [group("repeat", case, BASE)]
        result[f"{case}_repeat_and_ignored_identical"] = bool(
            baseline and all(c.get("trace_sha256") == baseline for c in candidates))
    for case in CASES[:2]:
        fault = group("fault", case, 0.01)
        nominal = [group("nominal", case, s) for s in CUTS]
        observed = all("error" in a for a in [fault, *nominal])
        supported = (observed and fault["error"] > max(a["error"] for a in nominal)
                     and fault["downstream_volume_m3"] < nominal[-1]["downstream_volume_m3"])
        result[f"{case}_fault_prediction"] = "observed" if supported else "inconclusive"
    return result


def run(output, revision):
    pins = bindings()
    binary_hash = digest(BIN)
    output.mkdir(parents=True, exist_ok=False)
    arms = {}
    for case in CASES:
        meta, raw = initial(case)
        planar = case == "thacker"
        filename, column = ("thacker_planar", 2) if planar else ("ritter", 1)
        ref = np.loadtxt(ANALYTIC / "data" / f"{filename}.csv", delimiter=",", usecols=column)
        schedule = [("nominal", s, s) for s in CUTS] + [("repeat", BASE, BASE)]
        schedule += [("ignored", s, BASE) for s in CUTS]
        if not planar:
            schedule.append(("fault", 0.01, 0.01))
        for kind, label, effective in schedule:
            name = f"{kind}_{case}_{label:g}"
            arm = output / name
            arm.mkdir()
            study = arm / "input.json"
            write(study, dict(meta, dry_depth=effective, **{k: v.tolist() for k, v in raw.items()}))
            data = dict(label=label, effective=effective, revision=revision, raw=field_hashes(raw),
                        input_sha256=digest(study))
            try:
                cmd = [BIN, "verify-2d", study, arm / "out"]
                proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
                data.update(returncode=proc.returncode, stdout=proc.stdout, stderr=proc.stderr)
                proc.check_returncode()
                trace = arm / "out/trace.bin"
                data.update(inspect_trace(trace, meta, raw, case, effective, ref))
                data["trace_sha256"] = digest(trace)
            except (ValueError, OSError, subprocess.SubprocessError) as exc:
                data["failure"] = str(exc)
            arms[name] = data
            write(arm / "result.json", data)
    summary = summarize(arms)
    write(output / "summary.json", dict(status="research only", revision=revision, binary_sha256=binary_hash,
          protocol_sha256=PIN, replay_sha256=digest(Path(__file__)), inputs=pins, projection=fixtures(),
          arm_results=[name + "/result.json" for name in arms], observations=summary))
    return any("failure" in a for a in arms.values()) or not all(
        summary[f"{case}_repeat_and_ignored_identical"] for case in CASES)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("revision", help="source revision used to build the executable")
    args = parser.parse_args()
    sys.exit(run(args.output.resolve(), args.revision))

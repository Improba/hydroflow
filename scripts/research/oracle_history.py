"""Cross-check D5 reference states against all-step D1 trace digests, including interval chains."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import device_agreement as d

HISTORY = d.ROOT / "validation/reports/gates/d1/evidence/etendu.json"
RUNS = {
    "a02": ("a02-lac-au-repos-ile", "square-64"),
    "a03": ("a03-conservation-volume", "square-64"),
    **{f"a09-{axis}": ("a09-ecoulement-uniforme", f"{axis}-50") for axis in "xy"},
    **{f"r02-{axis}": ("r02-dry-bed-dam-break", f"{axis}-400") for axis in "xy"},
    **{f"l01-{kind}-{axis}": ("l01-convergence-ruptures", f"{kind}-{axis}-3200")
       for kind in ("stoker", "ritter") for axis in "xy"},
    **{f"l02-{kind}": ("l02-thacker-dix-periodes", kind) for kind in ("planar", "radial")},
}


def replay(cli, key, study, states, meta):
    """Regenerate the original all-step traces. Compare only the registered saves to the CPU fixture."""
    times = meta["times"]
    chain = key.startswith("l02-")
    steps = 0
    hashes = []
    remaining = range(1, len(times)) if chain else [len(times) - 1]
    for index in remaining:
        if chain:
            study["stop"] = {"time": times[index] - times[index - 1]}
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            request = folder / "input.json"
            request.write_text(json.dumps(study, allow_nan=False, separators=(",", ":")))
            root = folder / "result"
            raw = subprocess.check_output([cli, "verify-2d", request, root, "--threads", "1"])
            summary = json.loads(raw)
            step = summary["steps"]
            steps += step
            trace = root / "trace.bin"
            hashes.append(d.digest(trace))
            stride = 16 + states[0].nbytes
            d.require(trace.stat().st_size == (step + 1) * stride, "wrong all-step size")
            with trace.open("rb") as stream:
                if key in d.CONFIG["step_samples"]:
                    pairs = enumerate(range(len(times)))
                else:
                    pairs = [(0, index - 1), (step, index)]
                for ordinal, saved in pairs:
                    stream.seek(ordinal * stride)
                    n, seconds = struct.unpack("<Qd", stream.read(16))
                    expected = times[saved] - (times[index - 1] if chain else 0)
                    d.require(n == ordinal and seconds == expected, f"{key}: misaligned time")
                    payload = stream.read(stride - 16)
                    d.require(payload == states[saved].tobytes(), f"{key}: changed saved state {saved}")
            if chain:
                last = np.frombuffer(payload, dtype="<f8").reshape(3, -1)
                study.update(zip(("h", "qx", "qy"), last.tolist()))
    checksum = hashlib.sha256("".join(hashes).encode("ascii")).hexdigest() if chain else hashes[0]
    return steps, checksum


def verify(cli, folder, jobs=1):
    pins = d.read(d.PINS)
    d.require(d.freeze(folder) == pins and d.digest(cli) == pins["cli_sha256"], "unexpected CPU source")
    cases = d.read(folder / "manifest.json")["cases"]
    history = d.read(HISTORY)
    by_id = {row["id"]: row for row in history["cases"]}
    # Each CLI request retains its single-thread arithmetic. Only independent cases overlap.
    def verify_case(key):
        case, name = RUNS[key]
        historical, = (run for run in by_id[case]["runs"] if run["run_id"] == name)
        meta = cases[key]
        path = folder / "inputs" / f"{key}.json"
        d.require(d.digest(path) == meta["input_sha256"], f"{key}: changed input")
        states = d.fields(folder, key, meta)
        steps, checksum = replay(cli, key, d.read(path), states, meta)
        d.require(steps == meta["steps"] == historical["steps"], f"{key}: changed step count")
        d.require(checksum == historical["trace_sha256"], f"{key}: D1 trace mismatch {checksum}")
        print(key, steps, "verified", flush=True)
        return key, dict(case=case, run=name, steps=steps, trace_sha256=checksum,
                         identical_saves=len(states))

    with ThreadPoolExecutor(max_workers=jobs) as pool:
        checks = dict(pool.map(verify_case, RUNS))
    return dict(target="cpu", precision="f64", history_sha256=d.digest(HISTORY),
                pins_sha256=d.digest(d.PINS), checks=checks)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path)
    parser.add_argument("reference", type=Path)
    parser.add_argument("report", type=Path)
    parser.add_argument("--jobs", type=int, default=1, choices=range(1, 7))
    args = parser.parse_args()
    d.write(args.report, verify(args.cli.resolve(), args.reference, args.jobs))

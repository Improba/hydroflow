"""Measure resident D1 execution with the frozen inputs and D5-2 comparator."""

import argparse
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import device_agreement as gate
from device_agreement import digest, read, require, write

ROOT = HERE.parents[1]
CRATE = ROOT / "accelerators/cuda"
BINARY = CRATE / "target/release/examples/compare"
PINS = read(gate.PINS)


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def build(pin):
    require(git("rev-parse", "HEAD") == pin and not git("status", "--porcelain", "-uall"),
            "use an unmodified checkout at the full measurement commit")
    subprocess.run(["cargo", "build", "--release", "--frozen", "--features", "cuda",
                    "--example", "compare", "-j", "6"], cwd=CRATE, check=True)
    require(not BINARY.is_symlink() and BINARY.is_file(), "missing comparison executable")
    return dict(commit=pin, executable_sha256=digest(BINARY), matrix_sha256=digest(gate.MATRIX))


def inputs(key, args):
    folder = args.reference / "inputs"
    source = (args.scaling / key / "canonical.json" if key in gate.EXAMPLES
              else folder / f"{key}.json")
    hashes = {"input_sha256": digest(source)}
    if key.startswith("l02-"):
        hashes["schedule_sha256"] = digest(folder / f"{key}-times.json")
    require(gate.identity(key, hashes) == gate.identity(key, PINS["cases"][key]), "input mismatch")
    return source, hashes


def collect(key, attempt, folder, hashes, args):
    s = read(attempt / "summary.json")
    pinned = PINS["cases"][key]
    shape = (pinned["frames"], 3, pinned["ny"], pinned["nx"])
    require((attempt / "fields.bin").stat().st_size == 8 * np.prod(shape), "invalid field length")
    grid = np.memmap(attempt / "fields.bin", mode="r", dtype="<f8", shape=shape)
    dest = folder / f"{key}.npy"
    with dest.open("xb") as file:
        np.save(file, grid, allow_pickle=False)
    m = {k: s[k] for k in ("nx", "ny", "gravity", "dx", "dry_depth", "times", "steps", "balance")}
    m.update(hashes, fields_sha256=digest(dest))
    cpu = read(args.reference / "manifest.json")["cases"][key]
    with np.errstate(over="raise", divide="raise", invalid="raise"):
        result = gate.errors.compare(key, gate.fields(args.reference, key, cpu),
                                     gate.fields(folder, key, m), cpu, m, gate.CONFIG["limits"])
    write(attempt / "score.json", result)
    return m, result, s


def run(key, mode, root, campaign, args):
    folder = root / mode
    folder.mkdir(exist_ok=True)
    attempt = folder / key
    attempt.mkdir()
    source, hashes = inputs(key, args)
    require(digest(BINARY) == campaign["executable_sha256"], "binary changed")
    record = dict(key=key, mode=mode, start_unix=time.time(), **hashes)
    t = time.monotonic()
    with (attempt / "log").open("xb") as log:
        try:
            status = subprocess.run([BINARY, mode, key, source, attempt], stdout=log,
                                    stderr=subprocess.STDOUT, timeout=1800).returncode
        except subprocess.TimeoutExpired:
            status = "timeout"
    record.update(returncode=status, process_s=time.monotonic()-t)
    if status == 0:
        try:
            meta, result, s = collect(key, attempt, folder, hashes, args)
            write(attempt / "meta.json", meta)
            if mode == "cpu":
                require(s["effective_threads"] == (6 if key in ("gorge", "rougher") else 1),
                        "unexpected worker count")
            else:
                check_device(s, campaign)
            require(s["wall_s"] > 0 and 0 <= s["write_s"] <= s["wall_s"], "invalid timing")
            record.update(passed=result["passed"],
                          failed=[k for k, v in result["gates"].items() if not v],
                          steps=s["steps"], wall_s=s["wall_s"], write_s=s["write_s"],
                          fields_sha256=meta["fields_sha256"], score_sha256=digest(attempt / "score.json"),
                          effective_threads=s.get("effective_threads"), stats=s["stats"])
        except (ValueError, KeyError, TypeError, ArithmeticError, OSError) as exc:
            record.update(invalid=str(exc))
    write(attempt / "receipt.json", record)
    print(mode, key, round(record["process_s"], 3), status,
          record.get("failed", record.get("invalid", "abort")), flush=True)
    return record


def check_device(s, campaign):
    stats = s["stats"]
    require(stats["compact"] is True, "expected the product observation transport")
    require(stats["precision"] == "f64" and stats["launch_count"] == s["steps"],
            "unexpected precision or dispatch count")
    require(stats["adapter"]["name"] == "NVIDIA GeForce RTX 4070 Laptop GPU",
            "wrong reference adapter")
    require(stats["compiler"]["fmad"] is False, "contraction permitted")
    require(stats["adapter"] == campaign.setdefault("adapter", stats["adapter"]),
            "adapter changed between attempts")


def qualify(root, mode, campaign, args):
    folder = root / mode
    cases = {p.parent.name: read(p) for p in sorted(folder.glob("*/meta.json"))}
    manifest = {k: campaign[k] for k in ("commit", "matrix_sha256", "executable_sha256")}
    write(folder / "manifest.json", dict(**manifest, precision="f64", target=mode, cases=cases))
    for profile in ("standard", "etendu"):
        info = gate.attempt(args.reference, folder, PINS, profile, mode, "f64")
        write(folder / f"{profile}.json", info)
        campaign["profiles"][mode + "_" + profile] = dict(
            status=info["status"], sha256=digest(folder / f"{profile}.json"))
        print(mode, profile, info["status"], info.get("reason", ""), flush=True)


def paired(root, campaign, args):
    ratios = []
    expected = {r["mode"]: r["fields_sha256"] for r in campaign["cases"] if r["key"] == "gorge"}
    for index in range(3):
        path = root / f"pair{index + 1}"
        path.mkdir()
        times = {}
        for mode in (("gpu", "cpu") if index == 1 else ("cpu", "gpu")):
            r = run("gorge", mode, path, campaign, args)
            campaign["timed"].append(r)
            require(r.get("passed") and r["fields_sha256"] == expected[mode],
                    "timed attempt failed or fields changed")
            times[mode] = r["wall_s"]
        ratios.append(times["cpu"] / times["gpu"])
    campaign.update(cpu_over_gpu=ratios, median_speedup=statistics.median(ratios))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pin", required=True)
    for name in ("reference", "scaling", "output"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--pilot", choices=gate.ALL, help="diagnostic only, no profile verdict")
    args = parser.parse_args()
    require(set(os.sched_getaffinity(0)) == {0, 1, 3, 6, 8, 10} and os.nice(0) == 10,
            "wrong priority or affinity")
    require(gate.freeze(args.reference) == PINS, "changed reference")
    for key in gate.ALL:
        inputs(key, args)
    root = args.output.resolve()
    root.mkdir()
    campaign = dict(**build(args.pin), cases=[], profiles={}, timed=[], pilot=args.pilot,
                    affinity=sorted(os.sched_getaffinity(0)), nice=os.nice(0),
                    compiler=subprocess.check_output(["rustc", "-V"], cwd=CRATE, text=True).strip(),
                    lock_sha256=digest(CRATE / "Cargo.lock"), complete=False)
    write(root / "identity.json", campaign)
    try:
        for key in ([args.pilot] if args.pilot else gate.ALL):
            for mode in ("cpu", "gpu"):
                attempt = run(key, mode, root, campaign, args)
                campaign["cases"].append(attempt)
                if mode == "cpu":
                    require(attempt.get("passed"), f"CPU refused {key}")
        if not args.pilot:
            for mode in ("cpu", "gpu"):
                qualify(root, mode, campaign, args)
            require(all(p["status"] == "pass" for p in campaign["profiles"].values()),
                    "profile failure")
        require(all(r.get("passed") for r in campaign["cases"]), "unsuccessful comparison")
        if not args.pilot:
            paired(root, campaign, args)
        require(digest(BINARY) == campaign["executable_sha256"], "changed executable")
        campaign["complete"] = True
    except Exception as exc:
        campaign["error"] = str(exc)
        raise
    finally:
        write(root / "report.json", campaign)


if __name__ == "__main__":
    main()

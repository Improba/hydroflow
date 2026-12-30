"""Publish measured Q12-E evidence without workstation paths or transient host identifiers."""

import argparse
import json
from pathlib import Path
import statistics
import sys

if __package__:
    from . import time_distant as timer
else:
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import time_distant as timer


def receipt(path, space, sample, qualified, warm):
    require = timer.require
    require(timer.read_json(path / "receipt.json") == sample, "receipt differs from measurement record")
    require(sample["verified"] is True and sample["exit"] == 0 and sample["space"] == space
            and sample["warmup"] is warm and sample["trace_retained"] is warm, "invalid sample")
    require((path / "stderr.log").stat().st_size == 0, "unexpected solver diagnostics")
    require(timer.read_json(path / "stdout.json") == sample["work"] == qualified["work"]
            and sample["payload_bytes"] == qualified["work"]["bytes"], "work mismatch")
    require(sample["trace_sha256"] == qualified["trace_sha256"], "native fields changed")
    if warm:
        timer.match_file(path / "fields.bin", sample["trace_sha256"])
    elapsed = sample["elapsed_ns"]
    cpu = sample["child_cpu_ns"]
    require(type(elapsed) is int and type(cpu) is int and min(cpu, elapsed) > 0, "invalid timing")
    require(sample["outside_child_cpu_ns"] == max(elapsed - cpu, 0)
            and sample["dominant_interference"] is (2 * cpu < elapsed), "wrong interference flag")
    counters = ("peak_rss_kib", "involuntary_context_switches", "voluntary_context_switches")
    require(list(map(int, (path / "gnu-time.txt").read_text().split())) == [sample[k] for k in counters],
            "process counters differ")
    return {k: sample[k] for k in ("elapsed_ns", "child_cpu_ns", *counters, "dominant_interference")}


def publish(folder, freeze):
    require = timer.require
    state = timer.read_json(folder / "freeze.json", freeze)
    data = timer.read_json(folder / "runs/results.json")
    qualified = timer.read_json(timer.QUALIFICATION, state["qualification_sha256"])
    require(data["complete"] is True and data["freeze_sha256"] == freeze, "incomplete or different run")
    require(qualified["complete"] is True and qualified["decision"]["status"] == "cost_test_warranted"
            and state["eligibility"] == data["eligibility"]
            == timer.eligible(qualified["decision"]["probe_passes"]), "invalid eligibility")
    require(state["warmup_order"] == list(timer.SPACES) and state["scored_orders"] == timer.ROUNDS
            and [r["order"] for r in data["rounds"]] == timer.ROUNDS, "schedule mismatch")
    flagged, observations = [], {}
    for space in timer.SPACES:
        record = qualified["records"][space]
        samples = []
        for i, group in enumerate([data["warmup"], *(r["runs"] for r in data["rounds"])]):
            name = f"round-{i}-{space}" if i else f"warmup-{space}"
            sample = receipt(folder / "runs" / name, space, group[space], record, i == 0)
            samples.append(sample)
            if sample["dominant_interference"]:
                flagged.append(name)
        observations[space] = {
            "trace_sha256": record["trace_sha256"], "warmup": samples[0], "scored": samples[1:],
            "median_elapsed_ns": statistics.median(v["elapsed_ns"] for v in samples[1:]),
        }
    decision = timer.compare(data["rounds"], state["eligibility"], flagged)
    require(data["decision"] == decision, "paired decision mismatch")
    host = ("model", "cpu", "governor", "siblings", "kernel", "compiler", "python", "numpy", "gnu_time")
    return {
        "freeze_sha256": freeze, "results_sha256": timer.check.digest(folder / "runs/results.json"),
        "host": {k: state["host"][k] for k in host},
        **{k: state[k] for k in ("pin", "clock", "protocol", "qualification_pin", "qualification_sha256",
                                "warmup_order", "scored_orders", "eligibility", "interference_rule")},
        "started_utc": data["started_utc"], "finished_utc": data["finished_utc"],
        "observations": observations, "decision": decision,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--freeze-sha256", type=timer.digest_arg, required=True)
    args = parser.parse_args()
    print(json.dumps(publish(args.archive, args.freeze_sha256), sort_keys=True, indent=2, allow_nan=False))

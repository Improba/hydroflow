"""Audit field and diagnostic identity independently of build and run identifiers."""
import hashlib
import json
from pathlib import Path
import sys


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inventory(folder):
    run, = folder.glob("run-*/manifest.json")
    root = run.parent
    data = json.loads(run.read_bytes())
    require(data["state"] == "completed", "not a complete run")
    require(root.name == data["run_id"], "wrong run ID")
    require(digest(root / "study.resolved.json") == data["resolved_study_sha256"], "study hash")
    fields = {}
    for entry in data["artefacts"]:
        path = root / entry["path"]
        require(path.resolve().is_relative_to(root.resolve()), "invalid path")
        require(path.stat().st_size == entry["size_bytes"] and digest(path) == entry["sha256"],
                f"file inventory mismatch for {path}")
        if entry["kind"] == "field":
            fields[entry["path"]] = entry["sha256"]
    expected = {"fields/zarr.json"}
    for kind in ("depth", "velocity_east", "velocity_north"):
        expected.add(f"fields/{kind}/zarr.json")
        expected.update(f"fields/{kind}/c/{k}/0/0" for k in range(31))
    require(fields.keys() == expected, "incomplete field inventory")
    return data


def comparison(left, right):
    a, b = inventory(left), inventory(right)
    require(a["run_id"] != b["run_id"], "same run")
    require(a["engine"]["commit"] != b["engine"]["commit"], "same revision")
    identities = []
    for entry in (a, b):
        identities.append({
            "run_id": entry.pop("run_id"), "timestamps": entry.pop("timestamps"),
            "commit": entry["engine"].pop("commit"),
        })
    # Serialized numbers preserve the sign of zero.
    require(json.dumps(a, sort_keys=True) == json.dumps(b, sort_keys=True),
            "different manifest beyond run, timestamps and build revision")
    return {"runs": identities, "common_manifest": a}


if __name__ == "__main__":
    print(json.dumps(comparison(*(Path(arg) for arg in sys.argv[1:])), indent=2))

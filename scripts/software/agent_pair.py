"""Compare the agent and Studio runs of the fictional valley roughness exercise."""
from hashlib import sha256
import json
from pathlib import Path
import sys


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def read_archive(path, expected):
    runs = list(path.glob("run-*/manifest.json"))
    require(len(runs) == 1, "Expected exactly one run")
    root = runs[0].parent
    manifest = json.loads(runs[0].read_bytes())
    require(manifest["state"] == "completed" and manifest["exit_code"] == 0, "Incomplete run")
    require(root.name == manifest["run_id"], "Wrong archive")
    resolved = root / "study.resolved.json"
    require(json.loads(resolved.read_bytes()) == expected, "Unexpected study mutation")
    require(digest(resolved) == manifest["resolved_study_sha256"], "Wrong study digest")

    fields = {f"fields/{field['name']}/c/{i}/0/0"
              for field in expected["outputs"]["fields"] for i in range(21)}
    fields.add("fields/zarr.json")
    fields.update(f"fields/{field['name']}/zarr.json" for field in expected["outputs"]["fields"])
    files = {f.relative_to(root).as_posix() for f in (root / "fields").rglob("*") if f.is_file()}
    require(fields == files, "Unlisted, missing or unexpected field file")
    inventory = {}
    for entry in manifest["artefacts"]:
        if entry["kind"] != "field":
            continue
        name = entry["path"]
        require(name in fields and name not in inventory, "Unexpected or repeated path")
        file = root / name
        require(file.resolve().is_relative_to(root.resolve()), "File outside archive")
        require(file.stat().st_size == entry["size_bytes"], "Wrong file size")
        inventory[name] = digest(file)
        require(inventory[name] == entry["sha256"], "Wrong file hash")
    require(set(inventory) == fields, "Incomplete inventory")
    return {"run_id": root.name, "engine": manifest["engine"],
            "resolved_study_sha256": digest(resolved), "fields": inventory}


def compare(folder):
    source = Path("crates/hydroflow-server/examples/studio/fictional-valley.json")
    expected = json.loads(source.read_bytes())
    require(expected["numerics"]["manning"]["default"]["n"] == 0.03, "Unexpected baseline")
    expected["numerics"]["manning"]["default"]["n"] = 0.045
    studio = read_archive(folder / "studio", expected)
    agent = read_archive(folder / "agent", expected)
    receipt = json.loads((folder / "studio.json").read_bytes())["receipt"]
    require(studio["run_id"] == receipt["run_id"], "Wrong Studio run")
    require(studio["resolved_study_sha256"] == receipt["resolved_study_sha256"], "Wrong Studio study")
    require(studio["run_id"] != agent["run_id"], "Reused run")
    for key in ["engine", "resolved_study_sha256", "fields"]:
        require(studio[key] == agent[key], "Mismatch in " + key)
    return {"source_sha256": digest(source), "studio_run": studio["run_id"], "agent_run": agent["run_id"],
            "engine": agent["engine"], "resolved_study_sha256": studio["resolved_study_sha256"],
            "matching_fields": agent["fields"]}


if __name__ == "__main__":
    print(json.dumps(compare(Path(sys.argv[1])), indent=2, sort_keys=True))

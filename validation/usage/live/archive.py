"""Read the public version-1 hydraulic archive independently of Studio."""

import csv
import hashlib
import json
import math
import os
import re
import subprocess
from copy import deepcopy
from pathlib import Path, PurePosixPath

REPO = Path(__file__).resolve().parents[3]
RUN_ID = re.compile(r"[a-z0-9]+(?:-[a-z0-9]+)*")
SHA256 = re.compile(r"[a-f0-9]{64}")


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def reject_constant(value):
    raise ValueError(f"nonfinite JSON value: {value}")


def unique_pairs(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f"duplicate JSON key: {key}")
        result[key] = value
    return result


def decode_json(data):
    return json.loads(data, parse_constant=reject_constant, object_pairs_hook=unique_pairs)


def read_json(path):
    require(path.is_file() and not path.is_symlink(), f"expected regular file: {path}")
    return decode_json(path.read_bytes())


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False) + "\n", encoding="utf-8")


def sha256(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def json_value(value):
    """JSON source and Rust resolved records spell integral floats differently."""
    if isinstance(value, dict):
        return {key: json_value(item) for key, item in value.items()}
    if isinstance(value, list):
        return [json_value(item) for item in value]
    if type(value) is float and value.is_integer():
        return int(value)
    return value


def digest(value):
    data = json.dumps(json_value(value), sort_keys=True, separators=(",", ":"), allow_nan=False)
    return hashlib.sha256(data.encode()).hexdigest()


def finite(value):
    return type(value) in (float, int) and math.isfinite(value)


def version_one(value):
    return type(value) is int and value == 1


def west_discharge(study):
    west = [item for item in study["conditions"]["boundaries"] if item["edge"] == "west"]
    if len(west) == 1:
        return west[0]["condition"].get("value", {}).get("discharge")
    return None


def physical_inputs(study):
    """Keep the entire resolved hydraulic input except the optional display name."""
    study = deepcopy(study)
    study.pop("name")
    domain = study.pop("domain")
    conditions = study.pop("conditions")
    discharge = west_discharge({"conditions": conditions})
    metadata = domain.pop("terrain_metadata", {})
    bed = metadata.pop("bed", None)
    if metadata:
        domain["terrain_metadata"] = metadata
    inputs = {"terrain": domain, "bed": bed, "conditions": conditions, "settings": study}
    if discharge is not None:
        inputs["incoming_flow"] = discharge.pop("inflow_m2_s")
    return json_value(inputs)


def cli(root, *arguments):
    directory = Path(os.environ.get("HYDROFLOW_USAGE_BIN_DIR", REPO / "target/ci"))
    return subprocess.run(
        [str(directory.resolve() / "hydroflow"), "--root", str(root), *map(str, arguments)],
        capture_output=True, text=True, timeout=120, check=False,
    )


def run_study(run_root, study_path):
    result = cli(run_root, "run", study_path)
    require(result.stdout, f"study launch did not publish an archive: {result.stderr.strip()}")
    report = decode_json(result.stdout)
    run_id = report["run_id"]
    require(isinstance(run_id, str) and RUN_ID.fullmatch(run_id), "invalid CLI run ID")
    archive = Archive(run_root / run_id)
    require(archive.manifest == report, "CLI and published manifest differ")
    require(result.returncode == (0 if archive.manifest["state"] == "completed" else 1),
            f"unexpected study launch exit {result.returncode}: {result.stderr.strip()}")
    states = re.findall(r"^result_quality=([a-z_]+) run_id=([a-z0-9-]+)$", result.stderr, re.MULTILINE)
    require(len(states) == 1 and states[0][1] == archive.id, "missing CLI quality for published run")
    archive.raw_quality = states[0][0]
    return archive


def published(root):
    require(root.is_dir() and not root.is_symlink(), f"invalid run root: {root}")
    return sorted(path for path in root.iterdir()
                  if not path.name.startswith(".") and path.name != "terrain-imports")


class Archive:
    """Verified immutable run records, structural field coverage, and raw diagnostics."""

    def __init__(self, path):
        self.path = Path(path)
        self.id = self.path.name
        require(RUN_ID.fullmatch(self.id) and self.path.is_dir() and not self.path.is_symlink(),
                f"invalid published run directory: {self.path}")
        self.manifest = read_json(self.path / "manifest.json")
        manifest = self.manifest
        require(version_one(manifest["schema_version"]) and manifest["run_id"] == self.id,
                "unsupported manifest or wrong run ID")
        require(manifest["state"] in ("completed", "failed", "cancelled", "interrupted"),
                "run archive is not terminal")
        self.inventory = self.verify_inventory()
        self.study = read_json(self.path / "study.resolved.json")
        require(version_one(self.study["schema_version"])
                and self.study["model"] == manifest["model"] == "swe_2d",
                "unsupported hydraulic study")
        self.study_sha = self.inventory["study.resolved.json"]["sha256"]
        require(self.study_sha == manifest["resolved_study_sha256"], "wrong resolved study digest")
        require(manifest.get("terrain_metadata") == self.study["domain"].get("terrain_metadata"),
                "terrain metadata differs from resolved inputs")
        self.verify_engine()
        self.diagnostics = manifest["diagnostics"]
        require(finite(self.diagnostics["elapsed_s"]) and self.diagnostics["elapsed_s"] >= 0
                and type(self.diagnostics["step_count"]) is int and self.diagnostics["step_count"] >= 0,
                "missing or invalid hydraulic diagnostics")
        self.events = self.verify_events()
        self.verify_fields()
        self.verify_series()

    def verify_engine(self):
        manifest = self.manifest
        require("resumed_from" not in manifest, "expected a run launched from a study")
        timestamps = manifest["timestamps"]
        require(all(isinstance(timestamps[key], str) and timestamps[key]
                    for key in ("queued_at", "started_at", "finished_at")), "missing run timestamps")
        engine = manifest["engine"]
        require(all(isinstance(engine[key], str) and engine[key]
                    for key in ("version", "commit", "toolchain", "machine")), "missing engine provenance")
        require(engine["precision"] in ("f32", "f64")
                and engine["threads"] == self.study["numerics"]["threads"]
                and engine["threads"] == manifest["resources"]["cpu_threads"],
                "inconsistent run resources")

    def verify_inventory(self):
        entries = self.manifest["artefacts"]
        names = [entry["path"] for entry in entries]
        require(names == sorted(set(names)), "unordered or duplicate inventory")
        actual = set()
        for root, dirs, files in os.walk(self.path):
            for name in dirs:
                require(not (Path(root) / name).is_symlink(), "linked archive directory")
            for name in files:
                path = Path(root) / name
                require(path.is_file() and not path.is_symlink(), "nonregular archive file")
                actual.add(path.relative_to(self.path).as_posix())
        required = {"manifest.json", "study.resolved.json", "events.jsonl", "series.csv",
                    "diagnostics/maxima.json", "fields/zarr.json"}
        require(actual == set(names) | {"manifest.json"}
                and required <= actual and "manifest.json" not in names,
                "missing or unlisted archive records")
        for entry in entries:
            name = entry["path"]
            relative = PurePosixPath(name)
            require(name == relative.as_posix() and not relative.is_absolute() and ".." not in relative.parts,
                    "invalid inventory path")
            path = self.path / relative
            kind = "field" if name.startswith("fields/") else "other"
            require(entry["kind"] == kind and type(entry["size_bytes"]) is int
                    and entry["size_bytes"] == path.stat().st_size
                    and SHA256.fullmatch(entry["sha256"]) and entry["sha256"] == sha256(path),
                    f"archive integrity check failed: {name}")
        inputs = [{"path": entry["path"], "sha256": entry["sha256"]}
                  for entry in entries if entry["path"].startswith("inputs/")]
        require(self.manifest["inputs"] == inputs, "wrong input inventory")
        require(self.manifest["resources"]["field_bytes"] == sum(
            entry["size_bytes"] for entry in entries if entry["kind"] == "field"), "wrong field bytes")
        return {entry["path"]: entry for entry in entries}

    def verify_events(self):
        data = (self.path / "events.jsonl").read_bytes()
        require(data.endswith(b"\n"), "incomplete run events")
        events = [decode_json(line) for line in data.splitlines()]
        require(all(isinstance(event, dict) for event in events), "invalid run event")
        return events

    def verify_series(self):
        with (self.path / "series.csv").open(newline="", encoding="utf-8") as source:
            rows = csv.reader(source, strict=True)
            require(next(rows, None) == ["elapsed_s", "name", "value"], "invalid diagnostic series header")
            times = set()
            for elapsed, name, value in rows:
                require(elapsed.isascii() and elapsed.isdecimal() and re.fullmatch(r"[a-z][a-z0-9_]*", name)
                        and math.isfinite(float(value)), "invalid diagnostic series row")
                times.add(int(elapsed))
        require(times == set(self.sampling), "diagnostic series coverage differs from archived fields")

    def verify_fields(self):
        study = self.study
        group = read_json(self.path / "fields/zarr.json")
        domain = study["domain"]
        attributes = group["attributes"]
        require(group["node_type"] == "group" and group["zarr_format"] == 3
                and attributes["grid"] == domain["grid"]
                and attributes["projected_crs"] == domain["projected_crs"]
                and attributes["vertical_datum"] == domain["vertical_datum"],
                "invalid field group or grid")
        time = attributes["time"]
        self.period = study["outputs"]["every_steps"]
        self.duration = study["conditions"]["duration_s"]
        self.frames = time["frame_count"]
        require(all(type(value) is int and value > 0 for value in (self.period, self.duration, self.frames))
                and time["period_s"] == self.period
                and time["start_time_utc"] == study["conditions"]["start_time_utc"],
                "invalid field time registration")
        elapsed = self.diagnostics["elapsed_s"]
        complete = self.manifest["state"] == "completed"
        require(elapsed <= self.duration and (not complete or elapsed == self.duration)
                and self.frames == int(elapsed // self.period) + 1, "incomplete field coverage")
        self.sampling = list(range(0, self.frames * self.period, self.period))
        grid = domain["grid"]
        size = [grid["rows"], grid["columns"]]
        self.field_arrays = {}
        expected_paths = {"fields/zarr.json"}
        for output in study["outputs"]["fields"]:
            name = output["name"]
            prefix = f"fields/{name}/"
            path = prefix + "zarr.json"
            meta = read_json(self.path / path)
            expected_attributes = {"units": output["unit"], "field_dimensions": output["dimensions"]}
            expected_chunk_grid = {"name": "regular", "configuration": {"chunk_shape": [1, *size]}}
            require(meta["node_type"] == "array" and meta["zarr_format"] == 3
                    and meta["attributes"] == expected_attributes
                    and meta["dimension_names"] == ["time", "y", "x"]
                    and meta["shape"] == [self.frames, *size]
                    and meta["chunk_grid"] == expected_chunk_grid
                    and meta["chunk_key_encoding"] == {"name": "default", "configuration": {"separator": "/"}}
                    and meta["codecs"] == [{"name": "bytes", "configuration": {"endian": "little"}},
                                           {"name": "gzip", "configuration": {"level": 6}}]
                    and meta["data_type"] in ("float32", "float64"), f"unexpected field metadata: {name}")
            expected_paths.add(path)
            expected_paths.update(f"{prefix}c/{frame}/0/0" for frame in range(self.frames))
            self.field_arrays[name] = meta
        require(expected_paths == {name for name in self.inventory if name.startswith("fields/")},
                "field chunk inventory differs from the schedule")
        maxima = read_json(self.path / "diagnostics/maxima.json")
        require([maxima["ny"], maxima["nx"]] == size and all(
            len(maxima[key]) == math.prod(size) and all(finite(n) and n >= 0 for n in maxima[key])
            for key in ("max_bed_step_ratio", "max_froude")), "invalid diagnostic maxima")

    def normalized(self, inputs, *, study_id=None, unconverged=False):
        status, code = ("failed", 1) if unconverged else ("completed", 0)
        require(self.manifest["state"] == status and self.manifest["exit_code"] == code,
                f"expected a healthy archived {status} state")
        record = {
            "schema_version": 1, "study_schema": 1, "id": self.id, "study_id": study_id or self.study_sha,
            "resolved_study_sha256": self.study_sha, "state": status,
            "quality": "unconverged" if unconverged else "passed", "inventory_verified": True,
            "inputs": inputs,
        }
        return record

"""Read exported fields with two independent libraries and replay an isolated copy."""

import gzip
import hashlib
import json
import math
import struct
import os
from pathlib import Path
import shutil
import subprocess
import sys
import zipfile

import pandas
import zarr

ROOT = Path(__file__).resolve().parents[3]
IMAGE = "ubuntu@sha256:541f4bc68ba6724c7bbf055e3f8e9fd1be134f690a5521a22e7904249ed82f09"
FIELDS = ["depth", "velocity_east", "velocity_north"]


def require(condition, message):
    if not condition:
        raise AssertionError(message)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def unpack(path, destination, manifest, kind):
    with zipfile.ZipFile(path) as archive:
        payload = {}
        for item in manifest["artefacts"]:
            if kind == "fields" and item["kind"] != "field":
                continue
            key = item["path"]
            require(not Path(key).is_absolute() and ".." not in Path(key).parts, "invalid manifest path")
            payload[key if kind == "fields" else "run/" + key] = item["sha256"]
        expected = set(payload) | {"export.json"}
        if kind == "study":
            expected.add("run/manifest.json")
        require(sorted(archive.namelist()) == sorted(expected), "unexpected export members")
        header = json.loads(archive.read("export.json"))
        require(header["kind"] == kind and header["run_id"] == manifest["run_id"]
                and header["quality"] == "complete", "wrong export identity")
        archive.extractall(destination)
        for key, digest in payload.items():
            require(sha(destination / key) == digest, f"changed export member {key}")


def field_bytes(root):
    data = b"".join(
        gzip.decompress((root / key / "c" / str(frame) / "0/0").read_bytes())
        for key in FIELDS for frame in range(3)
    )
    require(len(data) == 3 * 3 * 48 * 48 * 8, "wrong decoded field length")
    return data


def readers(root, reference):
    python_data = bytearray()
    for key in FIELDS:
        array = zarr.open_array(str(root / key), mode="r")
        require(array.shape == (3, 48, 48), "unexpected field shape")
        require(array.dtype.str == "<f8", "expected binary64 values")
        python_data.extend(array[:].tobytes(order="C"))
    require(python_data == reference, "Zarr Python decoded a different field")
    rust = ROOT / ".work/zarr-reader/target/debug/field-check"
    rust_data = subprocess.check_output([rust, root], timeout=30)
    require(rust_data == reference, "zarrs decoded a different field")
    return hashlib.sha256(reference).hexdigest()


def read_table(path, manifest, data):
    table = pandas.read_csv(path, dtype={"value": str})
    for key, expected in {
        "run_id": manifest["run_id"], "run_state": "completed", "result_quality": "complete",
        "projected_crs": "EPSG:2154", "vertical_datum": "EPSG:5720", "stored_frames": 3,
        "scheduled_frames": 3, "row_order": "north_to_south", "pixel_registration": "cell_corner",
    }.items():
        require(table[key].eq(expected).all(), f"incorrect CSV {key}")
    require(set(table.source) == {"run", "diagnostic", "probe", "section"}, "missing CSV rows")
    values = struct.unpack("<20736d", data)
    probe = table[table.source == "probe"]
    section = table[table.source == "section"]
    require(len(probe) == 12 and len(section) == 3, "incomplete spatial readings")
    require(probe.id.eq("bridge").all() and section.id.eq("crossing").all(), "wrong geometry")
    require(section.unit.eq("m3/s").all(), "wrong discharge unit")
    for frame, elapsed in enumerate((0, 2, 4)):
        rows = probe[probe.elapsed_s == elapsed].set_index("quantity")
        fields = {}
        for index, key in enumerate(FIELDS):
            offset = (index * 3 + frame) * 2304
            fields[key] = values[offset:offset + 2304]
            require(float(rows.at[key, "value"]) == fields[key][12 * 48 + 23], "wrong cell or time")
        # North to south at the centre of column 23, positive discharge to the east.
        expected = math.fsum(fields["depth"][i] * fields["velocity_east"][i] * 3
                             for i in range(23, 2304, 48))
        actual = float(section[section.elapsed_s == elapsed].value.item())
        require(math.isclose(actual, expected, rel_tol=1e-12, abs_tol=1e-12), "wrong discharge")
    require(section.value.astype(float).max() > 0, "section did not see the wave")
    return len(table)


def replay(folder, binaries, manifest):
    # Only the exported study directory and the two executables cross the boundary.
    incoming, results = folder / "incoming", folder / "replayed"
    incoming.mkdir()
    results.mkdir()
    for name in ("hydroflow", "hydroflow-runner"):
        shutil.copy2(binaries / name, incoming / name)
    archive = incoming / manifest["run_id"]
    shutil.copytree(folder / "bundle/run", archive)
    require(json.loads((archive / "manifest.json").read_bytes()) == manifest, "changed manifest")
    args = [
        "docker", "run", "--rm", "--pull=never", "--network=none", "--read-only", "--cap-drop=ALL",
        "--security-opt=no-new-privileges", "--user", f"{os.getuid()}:{os.getgid()}",
        "--label=project=hydroflow", "--label=lot=study-tools",
        "--mount", f"type=bind,src={incoming},dst=/input,readonly",
        "--mount", f"type=bind,src={results},dst=/output", IMAGE, "/input/hydroflow",
    ]
    # The run root needs space for the local index and lock. Mount just the run read-only.
    (results / manifest["run_id"]).mkdir()
    mount = f"type=bind,src={archive},dst=/output/{manifest['run_id']},readonly"
    inspect = [*args[:-2], "--mount", mount, *args[-2:]]
    original = json.loads(subprocess.check_output(
        [*inspect, "--root", "/output", "inspect", manifest["run_id"]], timeout=60,
    ))
    require(original == manifest, "the isolated reader rejected the copied inventory")
    (results / manifest["run_id"]).rmdir()
    replayed = json.loads(subprocess.check_output([
        *args, "--root", "/output", "run", f"/input/{manifest['run_id']}/study.resolved.json",
    ], timeout=60))
    require(replayed["state"] == "completed" and replayed["run_id"] != manifest["run_id"],
            "expected a new completed run")
    for key in ("resolved_study_sha256", "engine"):
        require(replayed[key] == manifest[key], f"replay {key} mismatch")
    for item in manifest["artefacts"]:
        if item["kind"] == "field":
            require(sha(results / replayed["run_id"] / item["path"]) == item["sha256"],
                    f"replayed field mismatch for {item['path']}")
    return replayed["run_id"]


def verify(folder, binaries, manifest):
    unpack(folder / "fields.zip", folder / "grid", manifest, "fields")
    unpack(folder / "study.zip", folder / "bundle", manifest, "study")
    reference = field_bytes(folder / "bundle/run/fields")
    decoded = readers(folder / "grid/fields", reference)
    rows = read_table(folder / "series.csv", manifest, reference)
    replayed = replay(folder, binaries, manifest)
    return {
        "csv_rows": rows,
        "field_values": len(reference) // 8, "decoded_sha256": decoded, "zarr": zarr.__version__,
        "zarrs": "0.23.15", "pandas": pandas.__version__, "image": IMAGE, "replayed_id": replayed,
    }


if __name__ == "__main__":
    folder, binaries = map(Path, sys.argv[1:])
    manifest = json.loads((folder / "manifest.json").read_bytes())
    print(json.dumps(verify(folder, binaries, manifest), sort_keys=True))

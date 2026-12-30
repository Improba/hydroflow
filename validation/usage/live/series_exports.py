"""Cross-check production CSV exports against values reduced from raw field chunks."""

import csv
import shutil
import tempfile
from pathlib import Path

from archive import cli, decode_json, require, sha256, write_json

CONTEXT_FIELDS = ("run_id", "run_state", "result_quality", "model", "start_time_utc",
                  "projected_crs", "pixel_registration", "row_order", "stored_frames", "scheduled_frames")


def verify_series_file(path, archive, record):
    domain = archive.study["domain"]
    grid = domain["grid"]
    raw_quality = record.get("raw_quality", "complete")
    scheduled = archive.duration // archive.period + 1
    context = (
        archive.id, archive.manifest["state"], raw_quality, "swe_2d",
        archive.study["conditions"]["start_time_utc"], f"EPSG:{domain['projected_crs']['epsg']}",
        grid["pixel_registration"], grid["row_order"], str(archive.frames), str(scheduled),
    )
    samples = []
    with path.open(newline="", encoding="utf-8") as file:
        rows = csv.DictReader(file, strict=True)
        first = next(rows, None)
        require(first and first["source"] == "run" and first["applicability"] == "metadata"
                and tuple(first[key] for key in CONTEXT_FIELDS) == context, "invalid series export metadata")
        for row in rows:
            require(tuple(row[key] for key in CONTEXT_FIELDS) == context, "wrong series export run context")
            quantity = row["source"], row["id"], row["quantity"]
            if "series" not in record or quantity != ("probe", "Bridge", "depth"):
                continue
            require(row["unit"] == "m" and row["applicability"] == "containing_cell"
                    and [float(row["easting_m"]), float(row["northing_m"])] == record["probe"]["xy"],
                    "incorrect Bridge series export registration")
            samples.append([int(row["elapsed_s"]), float(row["value"])])
    if "series" in record:
        require(samples == record["series"], "Bridge export differs from the independently read depth chunks")


def save_series_export(directory, label, archive, record):
    path = directory / f"{label}.csv"
    # The run store may be open in Studio. Export the verified published run through a private copy.
    with tempfile.TemporaryDirectory(dir=directory) as work:
        root = Path(work)
        shutil.copytree(archive.path, root / archive.id)
        result = cli(root, "export", "series", archive.id, path)
    require(result.returncode == 0, f"production series export failed: {result.stderr.strip()}")
    receipt = decode_json(result.stdout)
    require(receipt["run_id"] == archive.id and receipt["kind"] == "series"
            and receipt["state"] == archive.manifest["state"]
            and receipt["quality"] == record.get("raw_quality", "complete")
            and receipt["sha256"] == sha256(path) and receipt["size_bytes"] == path.stat().st_size,
            "series export receipt does not match the stored archive or digest")
    verify_series_file(path, archive, record)
    write_json(directory / f"{label}.receipt.json", receipt)

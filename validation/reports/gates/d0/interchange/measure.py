"""Measure two synthetic stores after independent readback and rewrite."""

import gzip
import hashlib
import json
from pathlib import Path
import sys


def measure(root):
    """Fingerprint raw little-endian arrays in field and time order."""
    digest = hashlib.sha256()
    compressed = 0
    count = 0
    for name in ("dummy_signal", "dummy_east_component", "dummy_north_component"):
        array = root / name
        metadata = json.loads((array / "zarr.json").read_text(encoding="utf-8"))
        expected = {
            "zarr_format": 3,
            "shape": [2, 600, 400],
            "dimension_names": ["time", "y", "x"],
            "data_type": "float32",
            "fill_value": "NaN",
            "chunk_grid": {"name": "regular", "configuration": {"chunk_shape": [1, 600, 400]}},
            "codecs": [
                {"name": "bytes", "configuration": {"endian": "little"}},
                {"name": "gzip", "configuration": {"level": 6}},
            ],
        }
        for key, value in expected.items():
            if metadata.get(key) != value:
                raise ValueError(f"{name} has unexpected {key}")
        for frame in ("0", "1"):
            chunk = array / "c" / frame / "0" / "0"
            compressed += chunk.stat().st_size
            raw = gzip.decompress(chunk.read_bytes())
            if len(raw) != 4 * 240_000:
                raise ValueError(f"Incorrect size for {chunk}")
            digest.update(raw)
            count += len(raw)
    return {"raw_bytes": count, "sha256": digest.hexdigest(), "gzip_bytes": compressed}


def main():
    first, second = map(Path, sys.argv[1:])
    report = {"restricted": measure(first), "zarrs": measure(second)}
    if report["restricted"]["sha256"] != report["zarrs"]["sha256"]:
        raise ValueError("The decoded fields differ")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()

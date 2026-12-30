"""Pinned bundled study inputs and Studio's persisted variant document."""

from copy import deepcopy

from archive import REPO, digest, read_json, require, sha256, west_discharge

SOURCE = REPO / "data/examples/bridge"
SOURCE_PINS = {
    "study.json": "d3d4120ae8f4cddbdf98b69f275de6455e67b74b2d1cea9c6fb134de3a53de91",
    "original-inflow.json": "fe71f0575e7f44075e5bd802d6753778d56425097f235737b19f121d26766f9d",
    "reduced-inflow.json": "35029ae4049f43d96ea37af30039c0577ea2da6fa173cd4d41e3b147be5f2773",
}


def bridge_sources(directory, *, pair=False, copy_name="Reduced"):
    source_dir = directory / "sources"
    source_dir.mkdir()
    for name, expected in SOURCE_PINS.items():
        path = source_dir / name
        path.write_bytes((SOURCE / name).read_bytes())
        require(sha256(path) == expected, f"unexpected bundled bridge fixture bytes: {name}")
    original = read_json(source_dir / "study.json")
    original_flow = read_json(source_dir / "original-inflow.json")
    reduced_flow = read_json(source_dir / "reduced-inflow.json")
    require(west_discharge(original)["inflow_m2_s"] == original_flow != reduced_flow,
            "supplied inflow files do not describe the example and its variant")
    if not pair:
        return {"original": original}
    copy = deepcopy(original)
    copy["name"] = copy_name
    west_discharge(copy)["inflow_m2_s"] = reduced_flow
    return {"original": original, "copy": copy}


LAKE_SOURCE = REPO / "crates/hydroflow-model/examples/hydraulic.json"
LAKE_SOURCE_PIN = "e49ebb004ab3166923f27326b1cb1060284d68b28f7cfe5a4e2bd1078a7610b4"


def quality_source(directory):
    sources = directory / "sources"
    sources.mkdir()
    path = sources / "lake-at-rest.json"
    path.write_bytes(LAKE_SOURCE.read_bytes())
    require(sha256(path) == LAKE_SOURCE_PIN, "unexpected lake-at-rest example")
    original = read_json(path)
    original["name"] = "Lake at rest, long run"
    original["conditions"]["duration_s"] = 1_000_000
    original["outputs"]["every_steps"] = 1_000_000
    return {"original": original}


def identity(study):
    """The variant name is editable. Its physical lineage is the study identity here."""
    return digest({key: value for key, value in study.items() if key != "name"})


def original_document(archives, root):
    original = archives["original"]
    copy = archives["copy"]
    # The original is the immutable bundled example. The variant is persisted by Studio.
    # If the original was also persisted, verify its exact current document.
    saved = root / ".studio-studies"
    original_path = saved / f"{original.study_sha}.json"
    copy_path = saved / f"{copy.study_sha}.json"
    require(saved.is_dir() and not saved.is_symlink() and copy_path.is_file(), "missing saved Studio variant")
    require(digest(read_json(copy_path)) == digest(copy.study), "saved variant differs from launched study")
    if original_path.exists() or original_path.is_symlink():
        current = read_json(original_path)
        require(digest(current) == digest(original.study), "saved original differs from launched study")
        return current
    return original.study

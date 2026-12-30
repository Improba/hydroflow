"""Bridge fixture inputs and independent reduction of the archived depth field."""

import gzip
import struct

from archive import digest, finite, require

PROBE = "Bridge"


def probe(domain):
    matches = [item["point"] for item in domain["probes"] if item["id"] == PROBE]
    require(len(matches) == 1, "wrong archived Bridge probe")
    point = matches[0]
    epsg = domain["projected_crs"]["epsg"]
    require(type(epsg) is int and epsg > 0, "missing projected CRS")
    return {"id": "bridge", "xy": [point["easting_m"], point["northing_m"]], "crs": f"EPSG:{epsg}"}


def description(original):
    period = original["outputs"]["every_steps"]
    stop = original["conditions"]["duration_s"]
    require(stop > 0 and stop % period == 0, "bridge fixture must save through the end of the flood")
    domain = original["domain"]
    return {
        "probe": probe(domain), "sampling_s": list(range(0, stop + 1, period)), "period_s": [0, stop],
        "bridge_records": {
            "probe_id": PROBE, "unit": "m", "mask_version": 1,
            "grid_digest": digest(domain["grid"]),
            "mask_digest": digest(domain["exclusion_mask"]),
            "mask_provenance": domain["exclusion_mask"]["provenance"],
            "source_file": "sources/study.json",
        },
    }


def grid_edges(grid):
    require(grid["axis_order"] == "easting_northing" and grid["row_order"] == "north_to_south"
            and grid["origin_corner"] == "north_west" and grid["pixel_registration"] == "cell_corner",
            "unsupported bridge grid registration")
    x, y = grid["origin_easting_m"], grid["origin_northing_m"]
    dx, dy = grid["cell_width_m"], grid["cell_height_m"]
    cols, rows = grid["columns"], grid["rows"]
    require(all(finite(value) for value in (x, y, dx, dy)) and dx > 0 and dy > 0
            and type(cols) is int and type(rows) is int and cols > 0 and rows > 0,
            "unverified bridge grid dimensions")
    xs = [x + i * dx for i in range(cols + 1)]
    ys = [y - i * dy for i in range(rows + 1)]
    require(all(a < b and finite(b) for a, b in zip(xs, xs[1:]))
            and all(a > b and finite(b) for a, b in zip(ys, ys[1:])), "collapsed bridge grid edges")
    return xs, ys


def exclusion_record(archive, expected, actual_probe, xs, ys):
    domain = archive.study["domain"]
    mask = domain.get("exclusion_mask")
    require(mask is not None, "unverified bridge mask: missing")
    provenance = mask["provenance"]
    registered = {"kind": "registered", "grid": domain["grid"], "projected_crs": domain["projected_crs"]}
    require(mask["registration"] == registered, "unverified bridge mask: registration")
    require(provenance == expected["mask_provenance"] and provenance["source"] and provenance["description"],
            "unverified bridge mask: provenance")
    flags = mask["excluded"]
    cols = len(xs) - 1
    require(len(flags) == cols * (len(ys) - 1) and all(type(value) is bool for value in flags),
            "unverified bridge mask: incomplete grid")
    coverage = [xs[0], ys[-1], xs[-1], ys[0]]
    x, y = actual_probe["xy"]
    require(finite(x) and finite(y) and xs[0] <= x <= xs[-1] and ys[-1] <= y <= ys[0],
            "unverified bridge mask: probe outside coverage")
    boxes = []
    for index, flag in enumerate(flags):
        if not flag:
            continue
        row, col = divmod(index, cols)
        box = [xs[col], ys[row + 1], xs[col + 1], ys[row]]
        west, south, east, north = box
        require(not (west <= x <= east and south <= y <= north), "excluded bridge probe")
        boxes.append(box)
    require(digest(mask) == expected["mask_digest"], "bridge mask differs from pinned inputs")
    return {
        "run_id": archive.id, "crs": actual_probe["crs"], "version": expected["mask_version"],
        "source": provenance["source"], "provenance": provenance, "registered": True,
        "period_s": [archive.sampling[0], archive.sampling[-1]], "coverage": coverage, "excluded": boxes,
    }


def depth_series(archive, expected, actual_probe, xs, ys):
    meta = archive.field_arrays["depth"]
    require(meta["attributes"]["units"] == expected["unit"] == "m", "wrong depth unit")
    x, y = actual_probe["xy"]
    cols = len(xs) - 1
    rows = len(ys) - 1
    # Inclusive outer boundaries and higher storage index at interior edges.
    col = next(i for i in reversed(range(cols)) if xs[i] <= x <= xs[i + 1])
    row = next(i for i in reversed(range(rows)) if ys[i] >= y >= ys[i + 1])
    sample = struct.Struct("<d" if meta["data_type"] == "float64" else "<f")
    size = cols * rows * sample.size
    offset = (row * cols + col) * sample.size
    series = []
    for frame, elapsed in enumerate(archive.sampling):
        path = archive.path / f"fields/depth/c/{frame}/0/0"
        with gzip.open(path, "rb") as source:
            data = source.read(size + 1)
        require(len(data) == size, "wrong archived depth chunk size")
        value = sample.unpack_from(data, offset)[0]
        require(finite(value) and value >= 0, "invalid archived bridge depth")
        series.append([elapsed, value])
    return series


def reading(archive, fixture):
    expected = fixture["bridge_records"]
    domain = archive.study["domain"]
    actual_probe = probe(domain)
    require(archive.sampling == fixture["sampling_s"]
            and [archive.sampling[0], archive.sampling[-1]] == fixture["period_s"],
            "archived sampling does not match the pinned period")
    require(digest(domain["grid"]) == expected["grid_digest"], "wrong archived bridge grid")
    xs, ys = grid_edges(domain["grid"])
    mask = exclusion_record(archive, expected, actual_probe, xs, ys)
    require(actual_probe == fixture["probe"], "wrong archived bridge probe")
    return {"probe": actual_probe, "mask": mask, "unit": expected["unit"],
            "series": depth_series(archive, expected, actual_probe, xs, ys)}

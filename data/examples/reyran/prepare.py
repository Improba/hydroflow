"""Prepare the fictional Reyran exercise from a verified offline IGN cache."""

import argparse
import hashlib
import heapq
import json
import math
import subprocess
import tomllib
from pathlib import Path

WEST, SOUTH, EAST, NORTH = 1002999.75, 6273000.25, 1004999.75, 6276000.25
DX, NX, NY = 5, 400, 600
LEVEL, DAM, SEED = 85, 6275350, (1003830, 6275500)
# R0 crossing and seed coordinates in validation/reports/gates/r0/reyran-a8.json.
SEEDS = [
    ((1003745, 6274609), (1003956, 6274351)),
    ((1003759, 6274586), (1003951, 6274344)),
]
CROSSINGS = [(1003890, 6274495), (1003903, 6274488)]
BED = (
    "Fictional 85 m NGF release. Assume unlowered IGN LiDAR terrain as bed. "
    "North and upper west walls, remaining edges free. Coast outside."
)


def cell(x, y):
    if not (WEST <= x < EAST and SOUTH < y <= NORTH):
        raise ValueError("Point outside the gorge")
    return int((NORTH - y) / DX) * NX + int((x - WEST) / DX)


def centre(i):
    row, col = divmod(i, NX)
    return WEST + (col + 0.5) * DX, NORTH - (row + 0.5) * DX


def neighbours(i):
    row, col = divmod(i, NX)
    if row:
        yield i - NX
    if row < NY - 1:
        yield i + NX
    if col:
        yield i - 1
    if col < NX - 1:
        yield i + 1


def reservoir(z):
    depth = [0] * len(z)
    stack = [cell(*SEED)]
    while stack:
        i = stack.pop()
        if depth[i] == 0 and z[i] < LEVEL and centre(i)[1] > DAM:
            depth[i] = LEVEL - z[i]
            stack.extend(neighbours(i))
    if not depth[cell(*SEED)]:
        raise ValueError("Dry reservoir seed")
    return depth


def point(x, y):
    return {"easting_m": x, "northing_m": y}


def excluded(x, y):
    return (
        min(x - WEST, EAST - x, y - SOUTH, NORTH - y) <= 100
        or abs(y - DAM) <= 100
        or any(math.hypot(x - u, y - v) <= 100 for u, v in CROSSINGS)
    )


def geometry(domain):
    probes = {
        "Upper gorge": (1003883, 6274946),
        "A8 crossing": CROSSINGS[0],
        "Lower gorge": (1003956, 6274082),
        "Outlet approach": (1003784, 6273700),
        "Reservoir": SEED,
    }
    domain["probes"] = [{"id": name, "point": point(*xy)} for name, xy in probes.items()]
    domain["sections"] = [
        {"id": "Lower gorge transect", "start": point(1003700, 6274082), "end": point(1004150, 6274082)}
    ]
    domain["exclusion_mask"] = {
        "registration": {
            "kind": "registered", "projected_crs": domain["projected_crs"], "grid": domain["grid"]
        },
        "provenance": {
            "source": "Exercise design and validation/reports/gates/r0/reyran-a8.json",
            "description": (
                "Cell centres within 100 m of grid edges, release line or either A8 crossing. "
                "Illustrative buffers only. Outside does not imply validity."
            ),
        },
        "excluded": [excluded(*centre(i)) for i in range(NX * NY)],
    }


def boundary(edge, first, stop, wall=False):
    condition = {"kind": "wall"} if wall else {"kind": "hydraulic", "value": "outflow"}
    return {"edge": edge, "start_index": first, "end_index_exclusive": stop, "condition": condition}


def study(domain, depth):
    boundaries = [
        boundary("north", 0, NX, True), boundary("east", 0, NY), boundary("south", 0, NX),
        boundary("west", 0, 130, True), boundary("west", 130, NY)
    ]
    zero = [0] * (NX * NY)
    dimensions = {"kind": "horizontal_grid", "vertical": {"kind": "depth_average"}}
    return {
        "schema_version": 1,
        "name": "Reyran gorge, fictional release",
        "model": "swe_2d",
        "domain": domain,
        "conditions": {
            "start_time_utc": "2026-01-01T00:00:00.000Z",
            "duration_s": 1800,
            "boundaries": boundaries,
            "initial": {"depth_m": depth, "qx_m2_s": zero, "qy_m2_s": zero},
        },
        "numerics": {
            "gravity": 9.81, "cfl": 0.5, "dry_depth": 1e-6, "threads": 22,
            "manning": {
                "default": {"n": 0.035, "source": "Assumed uniform roughness for the fictional exercise"},
                "zones": [], "zone_ids": [],
            },
        },
        "outputs": {
            "every_steps": 60,
            "fields": [
                {"name": name, "unit": unit, "dimensions": dimensions}
                for name, unit in [("depth", "m"), ("velocity_east", "m/s"), ("velocity_north", "m/s")]
            ],
        },
    }


def fetch(cli, cache):
    args = [cli, "fetch-terrain", cache, *map(str, (WEST, SOUTH, EAST, NORTH, DX)), "--bed-assumption", BED]
    terrain = json.loads(subprocess.check_output(args))
    d = terrain["domain"]
    grid = {
        "columns": NX, "rows": NY, "origin_easting_m": WEST, "origin_northing_m": NORTH,
        "origin_corner": "north_west", "pixel_registration": "cell_corner", "axis_order": "easting_northing",
        "row_order": "north_to_south", "cell_width_m": DX, "cell_height_m": DX, "missing_data": "reject",
    }
    if (
        d["grid"] != grid or d["projected_crs"] != {"epsg": 2154}
        or d["vertical_datum"] != {"kind": "epsg", "epsg": 5720}
        or len(terrain["provenance"]) != 6 or terrain["quality"]["valid_cells"] != NX * NY
    ):
        raise ValueError("Unexpected terrain registration or coverage")
    return terrain


def connection(z, crossing, seeds):
    """Minimum possible maximum elevation along any four-neighbour path in the local window."""
    a, b = [cell(*xy) for xy in seeds]
    x, y = crossing
    queue = [(z[a], a)]
    seen = set()
    while queue:
        level, i = heapq.heappop(queue)
        if i == b:
            return level
        if i in seen:
            continue
        seen.add(i)
        for j in neighbours(i):
            u, v = centre(j)
            if j not in seen and abs(u - x) <= 150 and abs(v - y) <= 150:
                heapq.heappush(queue, (max(z[j], level), j))
    raise ValueError("Check seed positions")


def opening(z):
    (x, y), (u, v) = CROSSINGS
    dx, dy = u - x, v - y
    length = math.hypot(dx, dy)
    patch = set()
    opening_cells = 0
    changed = z.copy()
    for i in range(len(z)):
        a, b = centre(i)
        a -= (x + u) / 2
        b -= (y + v) / 2
        along = abs(dx * a + dy * b) / length
        across = abs(dx * b - dy * a) / length
        if along <= 20 and across <= 30:
            patch.add(i)
            if across < 5:
                opening_cells += 1
            else:
                changed[i] = max(z[i], 37)

    def report(bed):
        return {
            "cells_below_34_m": sum(bed[i] < 34 for i in patch),
            "connection_m_ngf": [connection(bed, p, s) for p, s in zip(CROSSINGS, SEEDS)],
        }

    return changed, {
        "crossings_m": CROSSINGS, "seed_pairs_m": SEEDS,
        "method": "Minimum four-neighbour connection elevation in a 300 m square at each crossing.",
        "patch": "Centred on the crossing pair, 40 m along their axis and 60 m across. Cell centres.",
        "patch_cells": len(patch),
        "opening_cells": opening_cells,
        "assumption": "Leave 10 m open. Raise adjacent shoulders to at least 37 m NGF. No deck flow law.",
        "baseline": report(z), "a8-opening": report(changed),
    }


def channel(root):
    """Sample each BD TOPAGE segment at less than 2 m spacing, including both endpoints."""
    manifest = tomllib.loads((root / "data/manifest.toml").read_text(encoding="utf-8"))
    entry, = [e for e in manifest["local_dataset"] if e["id"] == "river-axes"]
    raw = (root / entry["path"]).read_bytes()
    if hashlib.sha256(raw).hexdigest() != entry["sha256"]:
        raise ValueError("River axis digest mismatch")
    axes = json.loads(raw)
    if axes["crs"]["properties"]["name"] != "urn:ogc:def:crs:EPSG::2154":
        raise ValueError("Expected Lambert-93 axes")
    river, = [f for f in axes["features"] if f["properties"]["site"] == "reyran"]
    cells = set()
    for line in river["geometry"]["coordinates"]:
        for (x, y), (u, v) in zip(line, line[1:]):
            n = math.floor(math.hypot(u - x, v - y) / 2) + 1
            for k in range(n + 1):
                a, b = x + (u - x) * k / n, y + (v - y) * k / n
                if WEST <= a < EAST and SOUTH < b <= NORTH and centre(cell(a, b))[1] < DAM:
                    cells.add(cell(a, b))
    return cells, entry


def modified(base, label, bed, z=None, wall=None):
    domain = base["domain"]
    conditions = base["conditions"]
    metadata = domain["terrain_metadata"]
    assumption = {"kind": "assumption", "description": "Fictional 85 m NGF release. " + bed}
    d = {**domain, "terrain_metadata": {**metadata, "bed": assumption}}
    if wall is not None:
        edges = [e for e in conditions["boundaries"] if e["edge"] != "west"]
        conditions = {**conditions, "boundaries": [*edges, boundary("west", 0, NY, wall)]}
    if z is not None:
        d["terrain"] = {"kind": "grid", "elevation_m": z}
    return {**base, "name": f'{base["name"]}, {label}', "domain": d, "conditions": conditions}


def variants(base, root, inventory):
    n = base["numerics"]
    default = {**n["manning"]["default"], "n": 0.045}
    yield "baseline", base
    yield "rougher", {
        **base, "name": base["name"] + ", higher roughness",
        "numerics": {**n, "manning": {**n["manning"], "default": default}},
    }
    for wall, tag, edges in [
        (True, "west-wall", "North and west walls, east and south free."),
        (False, "west-open", "North wall, remaining edges free including reservoir."),
    ]:
        bed = f"Assume unlowered IGN LiDAR terrain as bed. {edges} Coast outside."
        yield tag, modified(base, tag, bed, wall=wall)

    z = base["domain"]["terrain"]["elevation_m"]
    opening_z, inventory["a8"] = opening(z)
    edges = "North and upper west walls, remaining edges free. Coast outside."
    cells, inventory["river_axis"] = channel(root)
    lowered = z.copy()
    for i in cells:
        lowered[i] -= 1
    depth = base["conditions"]["initial"]["depth_m"]
    for tag, terrain, bed in [
        ("a8-opening", opening_z, "IGN LiDAR with 10 m assumed A8 opening."),
        ("lowered-bed", lowered, "IGN LiDAR cut 1 m along downstream BD TOPAGE axis."),
    ]:
        changed = [i for i in range(len(z)) if terrain[i] != z[i]]
        if not changed or any(centre(i)[1] >= DAM or depth[i] > 0 for i in changed):
            raise ValueError("Check downstream terrain change")
        inventory["changed_cells"][tag] = len(changed)
        yield tag, modified(base, tag, f"{bed} {edges}", z=terrain)


def save(cli, dest, tag, project):
    path = dest / f"{tag}.json"
    raw = json.dumps(project, ensure_ascii=False, allow_nan=False, separators=(",", ":")).encode() + b"\n"
    path.write_bytes(raw)
    subprocess.check_output([cli, "validate", path])
    estimate = json.loads(subprocess.check_output([cli, "estimate", path]))
    digest = hashlib.sha256(raw).hexdigest()
    print(path, len(raw), digest)
    return {
        "input_sha256": digest,
        "resolved_study_sha256": estimate["resolved_study_sha256"],
        "input_bytes": len(raw), "bed": project["domain"]["terrain_metadata"]["bed"]["description"],
        "manning_n": project["numerics"]["manning"]["default"]["n"],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli")
    parser.add_argument("cache")
    parser.add_argument("dest", type=Path)
    args = parser.parse_args()
    reference = Path(__file__).with_name("manifest.json").read_bytes()
    args.dest.mkdir(parents=True)
    t = fetch(args.cli, args.cache)
    d = t["domain"]
    geometry(d)
    h = reservoir(d["terrain"]["elevation_m"])
    base = study(d, h)
    wet = sum(x > 0 for x in h)
    inventory = {
        "purpose": "Fictional instantaneous release on modern terrain. No prediction or reconstruction.",
        "sources": [
            {k: tile[k] for k in ["cache_path", "attribution", "licence", "input_sha256", "size_bytes"]}
            for tile in t["provenance"]
        ],
        "grid_extent_2154_m": t["grid_extent"], "grid": d["grid"], "vertical_epsg": t["vertical_epsg"],
        "terrain": "Direct means of complete 10 by 10 half-metre source blocks. No gap filling.",
        "quality": t["quality"],
        "reservoir": {
            "initial_level_m_ngf": LEVEL, "seed_m": SEED, "release_northing_m": DAM,
            "method": "Four neighbours, centre north of release, terrain below level. Zero initial flow.",
            "wet_cells": wet, "area_m2": wet * DX**2, "volume_m3": math.fsum(h) * DX**2,
            "max_depth_m": max(h), "wet_west_faces": sum(x > 0 for x in h[::NX]),
        },
        "mask": d["exclusion_mask"]["provenance"], "probes": d["probes"],
        "changed_cells": {}, "inputs": {},
    }
    for tag, project in variants(base, Path.cwd(), inventory):
        inventory["inputs"][tag] = save(args.cli, args.dest, tag, project)
    payload = json.dumps(inventory, ensure_ascii=False, allow_nan=False, indent=2)
    observed = (payload + "\n").encode()
    (args.dest / "manifest.json").write_bytes(observed)
    if observed != reference:
        raise SystemExit("Generated manifest differs from the reference. Check the inputs before running.")
    print("All six studies match the reference manifest.")


if __name__ == "__main__":
    main()

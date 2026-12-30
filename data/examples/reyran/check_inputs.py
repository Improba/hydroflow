"""Cross-check prepared studies independently of the generator, without running a simulation."""

import argparse
import hashlib
import json
import math
from pathlib import Path


def check(ok, message):
    if not ok:
        raise ValueError(message)


def verify_reservoir(baseline, info):
    z = baseline["domain"]["terrain"]["elevation_m"]
    initial = baseline["conditions"]["initial"]
    check(len(z) == 240000, "Grid size")
    check(initial["qx_m2_s"] == initial["qy_m2_s"] == [0] * len(z), "Nonzero initial discharge")

    # Label components by a single north-first scan and union with the upper and left labels.
    parents = {i: i for i in range(130 * 400) if z[i] < 85}

    def label(i):
        while parents[i] != i:
            i = parents[i]
        return i

    for i in parents:
        if i % 400 and i - 1 in parents:
            parents[i] = label(i - 1)
        if i - 400 in parents:
            parents[label(i)] = label(i - 400)
    # The seed lies in zero-based row 100, column 166.
    pool = label(100 * 400 + 166)
    wet = {i for i in parents if label(i) == pool}
    depth = [85 - z[i] if i in wet else 0 for i in range(len(z))]
    check(len(wet) == info["reservoir"]["wet_cells"], "Wet footprint")
    check(depth == initial["depth_m"], "Initial reservoir depth")
    check(math.fsum(depth) * 25 == info["reservoir"]["volume_m3"], "Reservoir inventory")
    return wet


def verify_variant(study, tag, base, wet, info):
    check(study["conditions"]["initial"] == base["conditions"]["initial"], f"{tag} initial data")
    study["name"] = base["name"]
    study["domain"]["terrain_metadata"]["bed"] = base["domain"]["terrain_metadata"]["bed"]
    if tag == "rougher":
        roughness = study["numerics"]["manning"]["default"]
        check(roughness["n"] == 0.045, "Higher Manning value")
        roughness["n"] = 0.035
    if tag.startswith("west-"):
        edges = study["conditions"]["boundaries"]
        west = edges[-1]
        check(west["edge"] == "west", "West segment missing")
        check(west["start_index"] == 0 and west["end_index_exclusive"] == 600, "West length")
        expected = {"kind": "wall"} if tag == "west-wall" else {"kind": "hydraulic", "value": "outflow"}
        check(west["condition"] == expected, "West condition")
        edges[-1:] = base["conditions"]["boundaries"][-2:]
    if tag in ["a8-opening", "lowered-bed"]:
        z = base["domain"]["terrain"]["elevation_m"]
        edited = study["domain"]["terrain"]["elevation_m"]
        check(len(edited) == len(z), "Terrain length")
        changed = {i for i in range(len(z)) if z[i] != edited[i]}
        check(len(changed) == info["changed_cells"][tag], "Number of modified cells")
        check(not wet & changed and min(changed) >= 130 * 400, "Downstream only")
        for i in changed:
            if tag == "lowered-bed":
                check(z[i] - edited[i] == 1, "Bed cut")
            else:
                check(edited[i] == 37 > z[i], "Shoulder elevation")
        study["domain"]["terrain"]["elevation_m"] = z
    check(study == base, f"Unexpected changes in {tag}")


def verify_passages(study, tag, a8):
    z = study["domain"]["terrain"]["elevation_m"]
    for (x, y), seeds, level in zip(a8["crossings_m"], a8["seed_pairs_m"], a8[tag]["connection_m_ngf"]):
        up, down = [((u - 1002999.75) // 5, (6276000.25 - v) // 5) for u, v in seeds]
        # At a true minimax threshold, one binary64 step down must break connectivity.
        for limit, connected in [(level, True), (math.nextafter(level, -math.inf), False)]:
            seen = set()
            todo = [up]
            while todo:
                a, b = todo.pop()
                if abs(1003002.25 + 5 * a - x) > 150 or abs(6275997.75 - 5 * b - y) > 150:
                    continue
                if (a, b) in seen or z[int(a + 400 * b)] > limit:
                    continue
                seen.add((a, b))
                todo.extend([(a + 1, b), (a - 1, b), (a, b + 1), (a, b - 1)])
            check((down in seen) == connected, f"{tag} crossing at {x}, {y}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    folder = parser.parse_args().directory
    info = json.loads(Path(__file__).with_name("manifest.json").read_bytes())
    base = json.loads((folder / "baseline.json").read_bytes())
    wet = verify_reservoir(base, info)
    for tag, record in info["inputs"].items():
        raw = (folder / f"{tag}.json").read_bytes()
        check(hashlib.sha256(raw).hexdigest() == record["input_sha256"], f"{tag} digest")
        study = json.loads(raw)
        if tag in {"baseline", "a8-opening"}:
            verify_passages(study, tag, info["a8"])
        verify_variant(study, tag, base, wet, info)
        print(f"Checked {tag}")


if __name__ == "__main__":
    main()

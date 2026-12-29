"""Generate R0 input and comparator controls with the Python standard library."""

import hashlib
import json
import math
import struct
import tomllib
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[5]
MODULUS = 1 << 32
MULTIPLIER = 1664525
INCREMENT = 1013904223
TICKS = struct.Struct("<BHhhB")
CELL = struct.Struct("<ddd")


def digest(value):
    return hashlib.sha256(value).hexdigest()


def require(condition, label):
    if not condition:
        raise ValueError(label)


def rejected(action, label):
    try:
        action()
    except ValueError as error:
        require(str(error) == label, f"unexpected rejection: {error}")
        return str(error)
    raise RuntimeError(f"control accepted an invalid input: {label}")


def case(name):
    return tomllib.loads((ROOT / "validation/cases" / name / "case.toml").read_text())


def words(seed):
    while True:
        seed = (MULTIPLIER * seed + INCREMENT) % MODULUS
        yield seed


def draw(stream, size):
    cells = []
    for index in range(size):
        bed, wet, depth, u, v, manning = [next(stream) for _ in range(6)]
        bed = bed >> 29
        depth = 1 + (depth >> 23) if wet >> 30 else 0
        u, v = (u >> 22) - 512, (v >> 22) - 512
        manning = 15 + (66 * manning // MODULUS)
        if index == 0:
            bed, depth = 0, 0
        if index == 1:
            bed, depth, u, v = 7, 1, 256, -256
        if index == 2:
            depth, u, v = 512, -256, 256
        cells.append((bed, depth, u if depth else 0, v if depth else 0, manning))
    return cells


def check_draw(cells, width):
    require(all(
        0 <= bed <= 7 and 0 <= depth <= 512 and -512 <= u <= 511 and -512 <= v <= 511
        for bed, depth, u, v, _ in cells
    ), "out-of-range input ticks")
    require(all(15 <= n <= 80 for *_, n in cells), "out-of-range Manning")
    volume_ticks = sum(cell[1] for cell in cells)
    require(volume_ticks > 0, "zero initial volume")
    require(any(cell[1] == 0 for cell in cells), "missing dry cells")
    require(all(depth or (u == 0 and v == 0) for _, depth, u, v, _ in cells), "dry cell carries momentum")
    for component in (2, 3):
        require(min(cell[component] for cell in cells) < 0 < max(cell[component] for cell in cells),
                "missing velocity sign")
    require(any(
        (i % width and cell[0] != cells[i - 1][0]) or (i >= width and cell[0] != cells[i - width][0])
        for i, cell in enumerate(cells)
    ), "missing bed step")
    return volume_ticks


def tick_buffer(cells):
    return b"".join(TICKS.pack(*cell) for cell in cells)


def physical_cell(cell):
    bed, depth, u, v, manning = cell
    h = depth / 1024
    return bed / 4, h, h * (u / 256), h * (v / 256), manning / 1000


def jump_word(seed, count):
    # Independent random access via exponentiation of the affine map.
    slope, offset = 1, 0
    base_slope, base_offset = MULTIPLIER, INCREMENT
    while count:
        if count % 2:
            slope = base_slope * slope % MODULUS
            offset = (base_slope * offset + base_offset) % MODULUS
        base_offset = (base_slope + 1) * base_offset % MODULUS
        base_slope = pow(base_slope, 2, MODULUS)
        count //= 2
    return (slope * seed + offset) % MODULUS


def check_sample(seed, draw_index, width, size, cells):
    for index in (0, 1, 2, 3, width - 1, width, size // 2, size - 1):
        first = 6 * (draw_index * size + index) + 1
        z, wet, h, u, v, n = [Fraction(jump_word(seed, first + j), MODULUS) for j in range(6)]
        depth = (1 + math.floor(512 * h)) if wet >= Fraction(1, 4) else 0
        bed = math.floor(8 * z)
        ux, uy = math.floor(1024 * u) - 512, math.floor(1024 * v) - 512
        if index == 0:
            bed, depth = 0, 0
        if index == 1:
            bed, depth, ux, uy = 7, 1, 256, -256
        if index == 2:
            depth, ux, uy = 512, -256, 256
        expected = (
            float(Fraction(bed, 4)), depth / 1024,
            float(Fraction(depth * ux, 262144)),
            float(Fraction(depth * uy, 262144)),
            float(Fraction(15 + math.floor(66 * n), 1000)),
        )
        require(physical_cell(cells[index]) == expected, "independent sample mismatch")


def check_seed_replay(seed, requested_seed, corpus_digest, replay_digest):
    require(seed == requested_seed and corpus_digest == replay_digest, "corpus replay mismatch")


def check_l07():
    setup = case("l07-robustesse")["setup"]
    seed, width = setup["random_seed"], setup["cells_x"]
    size = width * setup["cells_y"]
    require(setup["draw_generator"] == "lcg32-grid-v1", "unknown generator")
    require(0 <= seed < MODULUS and setup["draws"] > 0 and size > width >= 4, "invalid L07 layout")
    require(
        setup["bed_levels_m"] == [level / 4 for level in range(8)]
        and setup["wet_depth_ticks"] == [1, 512]
        and setup["depth_tick_m"] == 1 / 1024
        and setup["velocity_ticks"] == [-512, 511]
        and setup["velocity_tick_m_s"] == 1 / 256
        and setup["manning_ticks"] == [15, 80]
        and setup["manning_denominator"] == 1000
        and setup["manning_n_min"] == 15 / 1000
        and setup["manning_n_max"] == 80 / 1000,
        "L07 distributions differ from the generator",
    )
    stream, replay = words(seed), words(seed)
    corpus, replay_corpus = hashlib.sha256(), hashlib.sha256()
    volumes, dry_counts, draw_digests = [], [], []
    for draw_index in range(setup["draws"]):
        cells = draw(stream, size)
        volume_ticks = check_draw(cells, width)
        check_sample(seed, draw_index, width, size, cells)
        volumes.append(volume_ticks)
        dry_counts.append(sum(cell[1] == 0 for cell in cells))
        data = tick_buffer(cells)
        draw_digests.append(digest(data))
        corpus.update(data)
        replay_corpus.update(tick_buffer(draw(replay, size)))
    corpus_sha = corpus.hexdigest()
    check_seed_replay(seed, seed, corpus_sha, replay_corpus.hexdigest())

    cells = draw(words(seed), size)
    wrong_seed = draw(words(seed + 1), size)
    controls = {
        "changed_seed": rejected(
            lambda: check_seed_replay(seed, seed, draw_digests[0], digest(tick_buffer(wrong_seed))),
            "corpus replay mismatch",
        ),
        "independent_control_wrong_seed": rejected(
            lambda: check_sample(seed, 0, width, size, wrong_seed), "independent sample mismatch",
        ),
        "all_dry": rejected(lambda: check_draw([(z, 0, 0, 0, n) for z, _, _, _, n in cells], width),
                            "zero initial volume"),
        "all_wet": rejected(
            lambda: check_draw([(z, max(1, h), u, v, n) for z, h, u, v, n in cells], width),
            "missing dry cells",
        ),
        "dry_momentum": rejected(lambda: check_draw([(0, 0, 1, 0, 15), *cells[1:]], width),
                                 "dry cell carries momentum"),
        "one_sided_velocity": rejected(
            lambda: check_draw([(z, h, min(511, abs(u)), v, n) for z, h, u, v, n in cells], width),
            "missing velocity sign",
        ),
        "invalid_manning": rejected(lambda: check_draw([(0, 0, 0, 0, 81), *cells[1:]], width),
                                    "out-of-range Manning"),
        "flat_bed": rejected(lambda: check_draw([(0, h, u, v, n) for _, h, u, v, n in cells], width),
                             "missing bed step"),
    }
    independent = Fraction(sum(c[1] for c in cells), 1024) * Fraction(setup["cell_size_m"]) ** 2
    volume = math.fsum(physical_cell(cell)[1] for cell in cells) * setup["cell_size_m"] ** 2
    require(volume == float(independent), "initial volume mismatch")
    return {
        "seed": seed,
        "draws": setup["draws"],
        "independent_cells_checked": 8 * setup["draws"],
        "corpus_sha256": corpus_sha,
        "draw_sha256_in_index_order": draw_digests,
        "min_dry_cells": min(dry_counts),
        "max_dry_cells": max(dry_counts),
        "min_volume_m3": min(volumes) / 1024 * setup["cell_size_m"] ** 2,
        "max_volume_m3": max(volumes) / 1024 * setup["cell_size_m"] ** 2,
        "negative_controls": controls,
    }


def canonical_state(cells):
    return b"".join(CELL.pack(*cell) for cell in cells)


def compare_buffers(records, counts, size, case_sha, engine_sha, end_time):
    require(tuple(counts) == (1, 2, 8), "invalid thread contract")
    require(tuple(sorted(records)) == tuple(counts), "missing or extra requested count")
    for count, (workers, bound_case, build, time, data) in records.items():
        require(count == workers, "requested and effective thread counts differ")
        require(bound_case == case_sha and build == engine_sha and time == end_time, "run binding mismatch")
        require(len(data) == size * CELL.size, "invalid state length")
        require(all(math.isfinite(value) for cell in CELL.iter_unpack(data) for value in cell),
                "nonfinite final state")
    states = {count: record[-1] for count, record in records.items()}
    return {
        "sha256": {count: digest(data) for count, data in states.items()},
        "mismatch_count": sum(states[count] != states[1] for count in counts[1:]),
    }


def check_l08():
    setup = case("l08-identite-fils")["setup"]
    payload = (ROOT / setup["replayed_case_path"]).read_bytes()
    case_sha = setup["replayed_case_sha256"]

    def bind(data):
        require(digest(data) == case_sha, "A11 file digest mismatch")

    bind(payload)
    a11 = tomllib.loads(payload.decode("utf-8"))
    require(a11["id"] == setup["replayed_case"], "incorrect replayed case")
    require(setup["serialization"] == "binary64-le-h-qx-qy-row-major-v1", "unknown state serialization")
    require(a11["setup"]["precision"] == "double", "A11 precision is outside the serialization contract")
    require(setup["thread_counts"] == [1, 2, 8], "invalid thread contract")
    initializer_sha = digest((ROOT / setup["initializer_path"]).read_bytes())
    require(initializer_sha == setup["initializer_sha256"], "A11 initializer digest mismatch")
    for reference in a11["reference"]["files"]:
        require(digest((ROOT / reference["path"]).read_bytes()) == reference["sha256"],
                "A11 reference digest mismatch")

    size = a11["setup"]["cells_x"] * a11["setup"]["cells_y"]
    end_time = a11["setup"]["final_time_s"]
    counts = setup["thread_counts"]
    engine_sha = digest(b"synthetic comparator control")
    fixture = [(0.0, 1.0, -2.0), (3.0, -4.0, 5.0)]
    expected = bytes.fromhex(
        "0000000000000000 000000000000f03f 00000000000000c0 "
        "0000000000000840 00000000000010c0 0000000000001440"
    )
    require(canonical_state(fixture) == expected, "serialization golden bytes mismatch")
    data = canonical_state(fixture + [(0.0, 0.0, 0.0)] * (size - len(fixture)))
    records = {count: (count, case_sha, engine_sha, end_time, data) for count in counts}

    def compare(runs):
        return compare_buffers(runs, counts, size, case_sha, engine_sha, end_time)

    same = compare(records)
    sign_flip = (*records[8][:-1], bytes.fromhex("0000000000000080") + data[8:])
    changed = compare(records | {8: sign_flip})
    require(same["mismatch_count"] == 0 and changed["mismatch_count"] == 1, "bitwise control mismatch")
    finite_flip = (*records[2][:-1], data[:-8] + struct.pack("<d", 0.125))
    both_changed = compare(records | {2: finite_flip, 8: sign_flip})
    require(both_changed["mismatch_count"] == 2, "both candidate runs must be compared")
    controls = {
        "changed_case_file": rejected(lambda: bind(payload + b"\n"), "A11 file digest mismatch"),
        "missing_worker_count": rejected(lambda: compare({k: records[k] for k in (1, 8)}),
                                         "missing or extra requested count"),
        "extra_worker_count": rejected(lambda: compare(records | {4: records[8]}),
                                       "missing or extra requested count"),
        "wrong_effective_count": rejected(lambda: compare(records | {8: (4, *records[8][1:])}),
                                          "requested and effective thread counts differ"),
        "incorrect_final_time": rejected(
            lambda: compare(records | {8: (*records[8][:3], end_time / 2, data)}), "run binding mismatch",
        ),
        "different_build": rejected(
            lambda: compare(records | {8: (8, case_sha, digest(b"other build"), end_time, data)}),
            "run binding mismatch",
        ),
        "truncated_buffer": rejected(lambda: compare(records | {8: (*records[8][:-1], data[:-1])}),
                                     "invalid state length"),
    }
    invalid_values = [
        ("nan", math.nan), ("positive_infinity", math.inf), ("negative_infinity", -math.inf),
    ]
    for label, nonfinite in invalid_values:
        invalid = struct.pack("<d", nonfinite) + data[8:]
        controls[f"shared_{label}"] = rejected(
            lambda: compare({k: (*records[k][:-1], invalid) for k in counts}), "nonfinite final state",
        )
    return {
        "bound_a11_case_sha256": case_sha,
        "bound_a11_initializer_sha256": initializer_sha,
        "a11_reference_sha256": [reference["sha256"] for reference in a11["reference"]["files"]],
        "state_bytes": len(data),
        "synthetic_thread_counts": counts,
        "equal": same,
        "signed_zero_flip": changed,
        "both_candidates_changed": both_changed,
        "negative_controls": controls,
    }


if __name__ == "__main__":
    print(json.dumps({"l07": check_l07(), "l08": check_l08()}, indent=2, allow_nan=False))

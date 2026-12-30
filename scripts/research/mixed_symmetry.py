"""Check the Q12-N operator symmetry after the trial, without advancing a trajectory."""

import argparse
import hashlib
import json
from pathlib import Path
import sys

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mixed_oracle import DT, WeakSystem, layout


def check(path):
    raw = path.read_bytes()
    mask = np.frombuffer(raw, dtype=np.uint8)
    if not np.array_equal(mask, layout("mixed")[0]):
        raise ValueError("unexpected face mask")
    system = WeakSystem(mask)
    n = len(mask)
    reflected = (6976 - np.arange(n)) % n
    cells = (reflected - 1) % n
    if not np.array_equal(mask[reflected], mask) or np.array_equal(mask[::-1], mask):
        raise ValueError("unexpected reflection")
    # Top discharges occupy the first n coordinates, then the retained shapes.
    shapes = np.searchsorted(system.faces, reflected[system.faces])
    indices = np.r_[reflected, n + shapes]
    order = np.arange(len(indices))
    if not np.array_equal(indices[indices], order) or not np.array_equal(cells[cells], np.arange(n)):
        raise ValueError("invalid permutation")
    midpoint = system.mass + (DT / 2) ** 2 * (system.b.T @ system.b)

    def residual(matrix):
        return float(abs(matrix[indices, :][:, indices] - matrix).max())

    return dict(mask_sha256=hashlib.sha256(raw).hexdigest(),
                old_reflection_wrong=int((mask[::-1] != mask).sum()),
                fixed_faces=np.flatnonzero(reflected == np.arange(n)).tolist(),
                even=int((indices >= order).sum()), odd=int((indices > order).sum()),
                M=residual(system.mass), B=float(abs(system.b[cells, :][:, indices] + system.b).max()),
                midpoint=residual(midpoint))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mask", type=Path, help="mixed/audit/mask.bin from the numerical verification")
    print(json.dumps(check(parser.parse_args().mask), indent=2, allow_nan=False))

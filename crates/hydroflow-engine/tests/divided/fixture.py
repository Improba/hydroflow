"""Write the fixtures of prototype.rs from the Python prototype.

fixture.py DIRECTORY_OF_THE_PROTOTYPE, where grille.py is. Needs numpy and scipy. Each file holds
the levels, then one list per line: bed, depths and speeds at the start, depths and speeds at the
end, times of the steps. Faces are in the order of the engine.
"""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, sys.argv[1])
from grille import Etat, Grille, divise  # noqa: E402

NX, NY, STEPS = 6, 5, 40
LEVELS = [
    [0, 0, 0, 0, 0, 0],
    [0, 1, 1, 1, 0, 0],
    [0, 1, 2, 1, 0, 1],
    [0, 1, 1, 1, 0, 0],
    [1, 0, 0, 0, 0, 0],
]


def write(name, periodic, friction):
    random = np.random.default_rng(7)
    ids, size = divise(np.array(LEVELS))
    grid = Grille(ids, size, per=(periodic, periodic))
    # The theory weighs the faces across by their length in the friction. The prototype does not.
    for along, across in (grid.d, grid.d[::-1]):
        along.V = along.V.multiply(across.l).tocsr()
    bed = random.uniform(0, 1, grid.N) * (random.random(grid.N) < 0.5)
    depth = np.where(random.random(grid.N) < 0.8, random.uniform(0, 1.5, grid.N), 0)
    speeds = [random.uniform(-1, 1, len(d.L)) * d.ok for d in grid.d]
    run = Etat(grid, bed, depth, *speeds, n=friction)
    east, north = grid.d
    orders = [np.lexsort((east.long, east.trav)), np.lexsort((north.trav, north.long))]

    def faces(state):
        return np.concatenate([u[order] for u, order in zip(state.U, orders)])

    start = [bed, run.h.copy(), faces(run)]
    steps = [run.pas() for _ in range(STEPS)]
    lines = [" ".join(str(level) for row in LEVELS for level in row)]
    lines += [" ".join(repr(float(x)) for x in part) for part in [*start, run.h, faces(run), steps]]
    Path(__file__).with_name(name).write_text("\n".join(lines) + "\n")


write("closed.txt", periodic=False, friction=0.0)
write("periodic_friction.txt", periodic=True, friction=0.03)

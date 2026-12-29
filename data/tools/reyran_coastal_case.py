#!/usr/bin/env python3
"""Prépare le test de sensibilité du Reyran à 10 m pour le prototype jetable."""

import argparse
import json
import tomllib
from pathlib import Path

import numpy as np
from reyran_terrain import MANIFEST, X_KM, Y_KM, DAM_LOCAL, SHIFT, aggregate, cell, lambert93, mosaic
from scipy import ndimage
from site_estimates import river_mask

STEP = 10
POOL_LEVEL = 100.12
SEA_LEVEL = 0.0
SEA_BED = -1.0
KNOWN_ABSENCE = ["1004-6265"]


def reservoir(grid):
    start, end = (lambert93(*point) for point in DAM_LOCAL)
    length = np.linalg.norm(end - start)
    direction = (end - start) / length
    wall = np.zeros(grid.shape, bool)
    for distance in np.arange(-150, length + 150, STEP / 4):
        row, column = cell(start + direction * distance, STEP)
        wall[row - 1:row + 2, column - 1:column + 2] = True
    normal = np.array([-direction[1], direction[0]])
    if normal[1] < 0:
        normal = -normal
    labels, _ = ndimage.label((grid < POOL_LEVEL) & ~wall)
    row, column = cell((start + end) / 2 + normal * 150, STEP)
    sample = labels[row - 2:row + 3, column - 2:column + 3]
    if not np.any(sample):
        raise SystemExit("aucune maille de retenue dans la fenêtre amont")
    return labels == np.bincount(sample[sample > 0]).argmax()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--manning", type=float, default=0.035)
    parser.add_argument("--lower-bed-m", type=float, default=0.0)
    options = parser.parse_args()
    if not np.isfinite(options.manning) or options.manning < 0:
        parser.error("Manning doit être positif ou nul et fini")
    if not np.isfinite(options.lower_bed_m) or options.lower_bed_m < 0:
        parser.error("l’abaissement du lit doit être positif ou nul et fini")
    with MANIFEST.open("rb") as stream:
        datasets = tomllib.load(stream)["dataset"]
    listed = {entry["path"] for group in datasets if group["id"] in {"reyran-gorge", "reyran-vallee"}
              for entry in group["file"]}
    fine_grid, coverage = mosaic(listed)
    if coverage["dalles_non_inscrites_au_manifeste"] != KNOWN_ABSENCE:
        raise SystemExit("couverture des dalles différente de l'hypothèse marine")
    if coverage["valeurs_absentes_dans_les_dalles"]:
        raise SystemExit("la mosaïque contient des valeurs absentes dans une dalle disponible")

    grid = aggregate(fine_grid, STEP)
    pool = reservoir(grid)
    missing = np.isnan(grid)
    grid = np.round(np.where(missing, SEA_BED, grid) * 1024) / 1024
    sea = ndimage.binary_propagation(missing, mask=(grid < SEA_LEVEL) & ~pool)
    if options.lower_bed_m:
        site = {"id": "reyran", "x_km": X_KM, "y_km": Y_KM}
        channel = river_mask(site, grid.shape, step=STEP) & ~pool & ~sea
        dam_center = np.mean([lambert93(*point) for point in DAM_LOCAL], axis=0)
        dam_row, _ = cell(dam_center, STEP)
        channel[:dam_row + 1] = False
        grid[channel] -= options.lower_bed_m
    depth = np.where(pool, POOL_LEVEL - grid, np.where(sea, SEA_LEVEL - grid, 0.0))
    rows, columns = grid.shape
    case = {
        "nom": "reyran_vallee_mer", "nx": columns, "ny": rows, "dx": STEP, "CFL": 0.5,
        "x0": X_KM[0] * 1000 - SHIFT, "y0": Y_KM[0] * 1000 + SHIFT,
        "crs": "EPSG:2154", "ordre": "ligne sud vers nord",
        "bords": {"ouest": {"type": "mur"}, "nord": {"type": "mur"},
                  "est": {"type": "sortie_libre"}, "sud": {"type": "sortie_libre"}},
        "n": options.manning, "g": 9.81, "h_sec": 1e-6, "t_fin": 3600.0,
        "mer_initiale": {"niveau_m_NGF": SEA_LEVEL, "mailles": int(sea.sum()),
                         "dalle_supposee": KNOWN_ABSENCE[0], "fond_suppose_m_NGF": SEA_BED},
        "retenue_initiale_m_NGF": POOL_LEVEL, "abaissement_lit_m": options.lower_bed_m,
    }
    options.directory.mkdir(parents=True, exist_ok=False)
    zeros = np.zeros_like(depth)
    for name, array in (("z", grid), ("h0", depth), ("hu0", zeros), ("hv0", zeros)):
        array[::-1].astype("<f4").tofile(options.directory / f"{name}.f32")
    (options.directory / "cas.json").write_text(json.dumps(case, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()

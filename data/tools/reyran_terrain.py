#!/usr/bin/env python3
"""Contrôle les dalles de la vallée du Reyran, puis calcule la retenue et la plausibilité du repère.

Commande, depuis la racine du dépôt :
  scripts/fetch_data.sh reyran-gorge reyran-vallee
  python data/tools/reyran_terrain.py validation/reports/gates/r0/terrain-reyran.json
Dépendances : data/tools/requirements.txt, dans un environnement isolé.
"""

import csv
import hashlib
import json
import os
import sys
import tomllib
from pathlib import Path

import numpy as np
import rasterio
from pyproj import Transformer
from scipy import ndimage

ROOT = Path(__file__).resolve().parents[2]
CACHE = Path(os.environ.get("DATA_CACHE") or ROOT / "data" / "cache")
MANIFEST = ROOT / "data" / "manifest.toml"
POINTS = ROOT / "data" / "observations" / "malpasset" / "measurements.csv"
X_KM, Y_KM = (1000, 1006), (6264, 6280)
TILE, STEP, NODATA, SHIFT = 2000, 0.5, -9999.0, 0.25
LAMBERT93 = {
    "proj": "lcc", "lat_0": 46.5, "lon_0": 3, "lat_1": 49, "lat_2": 44,
    "x_0": 700000, "y_0": 6600000, "units": "m",
}
PLAUSIBLE = (-20.0, 1000.0)
# Extrémités du barrage dans le repère local, lues dans la documentation de TELEMAC-2D.
DAM_LOCAL = ((4701.18, 4143.10), (4655.50, 4392.10))
LEVELS = (98.5, 100.0, 100.12)
EXTENSIONS = (50, 100, 150, 200)
TO_L93 = Transformer.from_crs(27572, 2154, always_xy=True)


def lambert93(x, y):
    """Conversion déduite, décrite dans docs/data/malpasset.md."""
    return np.array(TO_L93.transform(953595 + y, 1849222 - x))


def tile_name(x, y):
    return f"ign/lidar-hd-mnt/LHD_FXX_{x:04d}_{y}_MNT_O_0M50_LAMB93_IGN69.tif"


def read_tile(x, y):
    """Lit une dalle et refuse un raster mal placé, mal typé ou aux valeurs impossibles."""
    with rasterio.open(CACHE / tile_name(x, y)) as source:
        expected = (x * 1000 - SHIFT, (y - 1) * 1000 + SHIFT, (x + 1) * 1000 - SHIFT, y * 1000 + SHIFT)
        found = (source.width, source.height, source.count, source.dtypes[0], source.nodata, source.res)
        if found != (TILE, TILE, 1, "float32", NODATA, (STEP, STEP)) or tuple(source.bounds) != expected:
            raise SystemExit(f"{x}-{y} : raster inattendu {found} {tuple(source.bounds)}")
        conic = source.crs.to_dict()
        # Le fichier ne nomme pas son système géodésique : seule la projection est contrôlable ici.
        found = {key: conic.get(key) for key in LAMBERT93}
        if found != LAMBERT93:
            raise SystemExit(f"{x}-{y} : projection inattendue {conic}")
        values = source.read(1, masked=True).astype(np.float64).filled(np.nan)
    known = values[~np.isnan(values)]
    if known.size == 0 or known.min() < PLAUSIBLE[0] or known.max() > PLAUSIBLE[1]:
        raise SystemExit(f"{x}-{y} : dalle vide ou altitude impossible")
    return values


def mosaic(listed):
    rows, columns = ((Y_KM[1] - Y_KM[0]) * TILE, (X_KM[1] - X_KM[0]) * TILE)
    terrain = np.full((rows, columns), np.nan)
    missing, holes, read = [], 0, 0
    for x in range(*X_KM):
        for y in range(Y_KM[0] + 1, Y_KM[1] + 1):
            if tile_name(x, y) not in listed:
                missing.append(f"{x}-{y}")
                continue
            values = read_tile(x, y)
            read += 1
            holes += int(np.isnan(values).sum())
            row, column = (Y_KM[1] - y) * TILE, (x - X_KM[0]) * TILE
            terrain[row:row + TILE, column:column + TILE] = values
    if read != len(listed):
        raise SystemExit("le manifeste contient une dalle hors du rectangle étudié")
    return terrain, {"dalles_lues_et_controlees": read, "dalles_non_inscrites_au_manifeste": missing,
                     "valeurs_absentes_dans_les_dalles": holes}


def aggregate(terrain, step):
    """Moyenne de blocs : un bloc incomplet donne une valeur absente."""
    size = round(step / STEP)
    rows, columns = terrain.shape
    return terrain.reshape(rows // size, size, columns // size, size).mean((1, 3))


def cell(point, step):
    """Indices de la maille qui contient le point ; peut sortir de la grille."""
    left, top = X_KM[0] * 1000 - SHIFT, Y_KM[1] * 1000 + SHIFT
    rows = np.floor((top - point[..., 1]) / step).astype(int)
    columns = np.floor((point[..., 0] - left) / step).astype(int)
    return rows, columns


def reservoir(terrain, step, level, extension):
    """Volume sous une cote en amont d'un mur posé sur la ligne du barrage, prolongée de chaque côté.

    Le mur a trois mailles d'épaisseur : l'effet du pas comprend donc celui de cette épaisseur.
    """
    start, end = (lambert93(*point) for point in DAM_LOCAL)
    length = np.hypot(*(end - start))
    along = (end - start) / length
    wall = np.zeros(terrain.shape, bool)
    for distance in np.arange(-extension, length + extension, step / 4):
        row, column = cell(start + along * distance, step)
        wall[row - 1:row + 2, column - 1:column + 2] = True
    below = np.nan_to_num(terrain, nan=np.inf) < level
    labels, _ = ndimage.label(below & ~wall)
    upstream = np.array([-along[1], along[0]])
    upstream = upstream if upstream[1] > 0 else -upstream
    row, column = cell((start + end) / 2 + upstream * 150, step)
    reach = round(20 / step)
    near = labels[row - reach:row + reach + 1, column - reach:column + reach + 1]
    near = near[near > 0]
    if near.size == 0:
        raise SystemExit("aucune retenue trouvée en amont du barrage")
    pool = labels == np.bincount(near).argmax()
    rows, columns = np.nonzero(pool)
    first = min(rows.min(), columns.min())
    edges = first == 0 or rows.max() == pool.shape[0] - 1 or columns.max() == pool.shape[1] - 1
    touches_hole = bool((ndimage.binary_dilation(pool) & np.isnan(terrain)).any())
    below_dam = lambert93(DAM_LOCAL[0][0] + 1000, DAM_LOCAL[0][1])
    leaks = bool(pool[cell(below_dam, step)] or edges or touches_hole)
    depth = level - terrain[pool]
    return {"pas_m": step, "cote_m": level, "prolongement_m": extension,
            "volume_Mm3": round(float(depth.sum() * step**2 / 1e6), 2),
            "surface_ha": round(float(pool.sum() * step**2 / 1e4), 1),
            "profondeur_max_m": round(float(depth.max()), 1), "fuite_ou_bord_ou_lacune": leaks}


def placement(terrain, step=5):
    """Cherche la translation qui pose le mieux les laisses de crue sur le relief actuel."""
    with POINTS.open(encoding="utf-8") as stream:
        marks = [row for row in csv.DictReader(stream) if row["kind"] == "police_high_water_mark"]
    position = np.array([lambert93(float(row["x_local_m"]), float(row["y_local_m"])) for row in marks])
    level = np.array([float(row["max_level_m"]) for row in marks])
    shifts = np.arange(-400, 401, 10)
    east, north = np.meshgrid(shifts, shifts)
    rows, columns = cell(position[None, None] + np.stack([east, north], -1)[:, :, None, :], step)
    height, width = terrain.shape
    if min(rows.min(), columns.min()) < 0 or rows.max() >= height or columns.max() >= width:
        raise SystemExit("un point déplacé sort du relief")
    gap = terrain[rows, columns] - level
    if np.isnan(gap).any():
        raise SystemExit("un point déplacé tombe dans une lacune")
    result = {"laisses": len(marks), "recherche": "translations de -400 à +400 m, pas de 10 m"}
    centre = len(shifts) // 2
    rank = np.array([int(row["id"][1:]) for row in marks])
    for name, part in (("toutes", rank > 0), ("P1_a_P8", rank <= 8), ("P9_a_P17", rank > 8)):
        size = np.abs(gap[..., part])
        for label, cost in (("ecart_median", np.median(size, -1)),
                            ("ecart_moyen_plafonne_10m", np.minimum(size, 10).mean(-1))):
            row, column = np.unravel_index(np.argmin(cost), cost.shape)
            result[f"{name}, {label}"] = {
                "meilleure_translation_m": [int(east[row, column]), int(north[row, column])],
                "cout_au_meilleur_m": round(float(cost[row, column]), 2),
                "cout_sans_translation_m": round(float(cost[centre, centre]), 2)}
    result["sol_actuel_moins_laisse_sans_translation_m"] = {
        row["id"]: round(float(value), 1) for row, value in zip(marks, gap[centre, centre])}
    return result


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    datasets = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))["dataset"]
    chosen = [item for item in datasets if item["id"] in ("reyran-gorge", "reyran-vallee")]
    listed = {entry["path"]: entry["sha256"] for item in chosen for entry in item["file"]}
    for path, expected in listed.items():
        if sha256(CACHE / path) != expected:
            raise SystemExit(f"{path} : empreinte différente du manifeste")
    native, control = mosaic(listed)
    grids = {step: aggregate(native, step) for step in (2, 5, 10)}
    report = {
        "objet": "Vallée du Reyran, relief actuel : contrôle des dalles, retenue fictive, "
        "plausibilité du repère",
        "commande": "python data/tools/reyran_terrain.py validation/reports/gates/r0/terrain-reyran.json",
        "entrees_sha256": {
            str(path.relative_to(ROOT)): sha256(path)
            for path in (MANIFEST, POINTS, Path(__file__).resolve())
        },
        "versions": {"numpy": np.__version__, "rasterio": rasterio.__version__},
        "dalles": control,
        "retenue_selon_pas_et_cote": [
            reservoir(grid, step, level, 150) for step, grid in grids.items() for level in LEVELS
        ],
        "retenue_selon_prolongement_du_mur": [
            reservoir(grids[5], 5, 100.12, length) for length in EXTENSIONS
        ],
        "repere": placement(grids[5]),
    }
    Path(sys.argv[1]).write_text(json.dumps(report, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()

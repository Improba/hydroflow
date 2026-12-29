#!/usr/bin/env python3
"""Chiffre les sites candidats : mailles, pas de temps, durée de calcul et volume de résultats.

Commande, depuis la racine du dépôt :
  python data/tools/site_estimates.py validation/reports/gates/r0/sites.json [--throughput N]
Les dalles viennent de scripts/fetch_data.sh. Dépendances : data/tools/requirements.txt.
"""

import argparse
import hashlib
import json
import tomllib
from pathlib import Path

import numpy as np
from reyran_terrain import CACHE, MANIFEST, ROOT, SHIFT, read_tile, tile_name
from scipy import ndimage

SITES = ROOT / "data" / "sites.toml"
AXES = ROOT / "data" / "observations" / "river-axes" / "axes.geojson"
GRID = 5
BLOCK = GRID * 2
BED_WINDOW_M = 100


def terrain(site):
    """Relief moyenné à 5 m, première ligne au nord. Une dalle absente reste absente."""
    (west, east), (south, north) = site["x_km"], site["y_km"]
    size = 1000 // GRID
    grid = np.full(((north - south) * size, (east - west) * size), np.nan)
    missing = []
    for x in range(west, east):
        for y in range(south + 1, north + 1):
            if not (CACHE / tile_name(x, y)).exists():
                missing.append(f"{x}-{y}")
                continue
            mean = read_tile(x, y).reshape(size, BLOCK, size, BLOCK).mean((1, 3))
            row, column = (north - y) * size, (x - west) * size
            grid[row:row + size, column:column + size] = mean
    return grid, missing


def cell(site, x, y):
    column = (np.asarray(x) - (site["x_km"][0] * 1000 - SHIFT)) / GRID
    row = (site["y_km"][1] * 1000 + SHIFT - np.asarray(y)) / GRID
    return np.floor(row).astype(int), np.floor(column).astype(int)


def river_mask(site, shape):
    mask = np.zeros(shape, bool)
    for feature in json.loads(AXES.read_text(encoding="utf-8"))["features"]:
        if feature["properties"]["site"] != site["id"]:
            continue
        for line in np.array(feature["geometry"]["coordinates"], dtype=object):
            points = np.array(line, float)
            for start, end in zip(points, points[1:]):
                count = int(np.hypot(*(end - start)) // 2) + 2
                row, column = cell(site, *np.linspace(start, end, count).T)
                inside = (row >= 0) & (column >= 0) & (row < shape[0]) & (column < shape[1])
                mask[row[inside], column[inside]] = True
    return mask


def height_above_river(grid, river):
    """Hauteur au-dessus du point le plus bas de l'axe voisin, pris sur 100 m de part et d'autre."""
    size = 2 * round(BED_WINDOW_M / GRID) + 1
    bed = np.where(river, np.nan_to_num(grid, nan=np.inf), np.inf)
    bed = np.where(river, ndimage.minimum_filter(bed, size), np.inf)
    nearest = ndimage.distance_transform_edt(~(river & np.isfinite(bed)), return_indices=True)[1]
    return grid - bed[tuple(nearest)]


def on_river(site, river, height, point):
    """Maille de l'axe la plus proche du point donné."""
    rows, columns = np.nonzero(river & np.isfinite(height))
    row, column = cell(site, *point)
    index = np.hypot(rows - row, columns - column).argmin()
    return int(rows[index]), int(columns[index])


def connected(height, level, start):
    labels, _ = ndimage.label(np.nan_to_num(height, nan=np.inf) <= level)
    return labels == labels[start] if labels[start] else np.zeros(height.shape, bool)


def passage(site, height, river):
    """Hauteur à atteindre au-dessus du lit pour relier l'amont à l'aval, et endroit du dernier blocage."""
    start, end = (on_river(site, river, height, site[key]) for key in ("upstream", "downstream"))

    def reached(level):
        return connected(height, level, start)[end]

    low, high = 0.0, 60.0
    if not reached(high):
        return {"hauteur_de_passage_m": None}
    while high - low > 0.1:
        middle = (low + high) / 2
        low, high = (low, middle) if reached(middle) else (middle, high)
    pool, target = connected(height, low, start), connected(height, low, end)
    result = {"hauteur_de_passage_m": round(high, 1)}
    if pool.any() and target.any():
        distance, index = ndimage.distance_transform_edt(~target, return_indices=True)
        row, column = np.unravel_index(np.where(pool, distance, np.inf).argmin(), pool.shape)
        row, column = (row + index[0][row, column]) / 2, (column + index[1][row, column]) / 2
        result["blocage_xy"] = [round(site["x_km"][0] * 1000 + column * GRID),
                                round(site["y_km"][1] * 1000 - row * GRID)]
    return result


def wave(site, engine):
    """Vitesse d'onde moyenne et part de grille traitée : lues dans un calcul s'il existe, sinon supposées."""
    if "run" not in site:
        return site["wave_speed_m_per_s"], None, "supposée"
    run = json.loads((ROOT / site["run"]).read_text(encoding="utf-8"))
    speed = run["cas"]["cfl"] * run["cas"]["pas_m"] / run["diagnostic"]["dt_moyen_s"]
    return speed, run["diagnostic"]["fraction_traitee_moyenne"], site["run"]


def estimates(site, engine, throughput, area_m2, speed, shares):
    rows = []
    seconds = site["simulated_hours"] * 3600
    outputs = round(site["simulated_hours"] * 60 / site["output_minutes"]) + 1
    for step in site["steps_m"]:
        cells = area_m2 / step**2
        dt = engine["cfl"] * step / speed
        rows.append({
            "pas_m": step, "mailles_millions": round(cells / 1e6, 2), "dt_s": round(dt, 3),
            "pas_de_temps": int(np.ceil(seconds / dt - 1e-6)),
            "minutes_de_calcul": {
                name: round(cells * share * seconds / dt / throughput / 60, 1)
                for name, share in shares.items()
            },
            "resultats_bruts_Go": round(cells * outputs * engine["bytes_per_cell_per_output"] / 1e9, 1),
        })
    return rows


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("report", type=Path)
    parser.add_argument("--throughput", type=float, help="mailles traitées par seconde")
    options = parser.parse_args()
    settings = tomllib.loads(SITES.read_text(encoding="utf-8"))
    engine = settings["engine"]
    throughput = engine["cells_per_second"] if options.throughput is None else options.throughput
    if not (np.isfinite(throughput) and throughput > 0):
        raise SystemExit("la vitesse doit être un nombre positif")
    runs = [ROOT / site["run"] for site in settings["site"] if "run" in site]
    inputs = (SITES, AXES, MANIFEST, *runs, Path(__file__).resolve(), Path(__file__).with_name("reyran_terrain.py").resolve())
    report = {
        "objet": "Sites candidats du démonstrateur : estimations, pas des mesures",
        "moteur": {**engine, "cells_per_second": throughput,
                   "status": "option de la commande" if options.throughput else engine["status"]},
        "entrees_sha256": {
            str(path.relative_to(ROOT)): hashlib.sha256(path.read_bytes()).hexdigest() for path in inputs
        },
        "sites": [],
    }
    for site in settings["site"]:
        grid, missing = terrain(site)
        river = river_mask(site, grid.shape)
        height = height_above_river(grid, river)
        bottom = connected(height, site["bottom_height_m"], on_river(site, river, height, site["upstream"]))
        area = grid.size * GRID**2
        speed, treated, origin = wave(site, engine)
        shares = {"fond_de_vallee": float(bottom.mean()), "grille_entiere": 1.0}
        if treated is not None:
            shares = {"part_mesuree": treated, "grille_entiere": 1.0}
        report["sites"].append({
            "id": site["id"], "titre": site["title"], "emprise_km2": round(area / 1e6, 1),
            "dalles_absentes": missing, "duree_simulee_h": site["simulated_hours"],
            "vitesse_onde_m_s": round(speed, 1), "vitesse_onde_origine": origin,
            "parts_de_grille": {name: round(share, 3) for name, share in shares.items()},
            "fond_de_vallee": {"hauteur_m": site["bottom_height_m"], "part": round(float(bottom.mean()), 3)},
            "passage_de_l_eau": passage(site, height, river),
            "calculs": estimates(site, engine, throughput, area, speed, shares),
        })
    options.report.write_text(json.dumps(report, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(json.dumps(report["sites"], ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()

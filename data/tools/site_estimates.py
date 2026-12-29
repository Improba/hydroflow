#!/usr/bin/env python3
"""Chiffre les sites candidats : mailles, pas de temps, durée de calcul et volume de résultats.

Commande, depuis la racine du dépôt :
  python data/tools/site_estimates.py validation/reports/gates/r0/sites-comparaison.json
Débit facultatif : --throughput N --basis SOURCE.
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


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def terrain(site, listed):
    """Relief moyenné à 5 m, première ligne au nord. Une dalle absente reste absente."""
    (west, east), (south, north) = site["x_km"], site["y_km"]
    size = 1000 // GRID
    grid = np.full(((north - south) * size, (east - west) * size), np.nan)
    missing, fingerprints = [], {}
    for x in range(west, east):
        for y in range(south + 1, north + 1):
            name = tile_name(x, y)
            if name not in listed:
                missing.append(f"{x}-{y}")
                continue
            path = CACHE / name
            if not path.is_file() or digest(path) != listed[name]:
                raise SystemExit(f"{name} : dalle du manifeste absente ou différente")
            fingerprints[name] = listed[name]
            mean = read_tile(x, y).reshape(size, BLOCK, size, BLOCK).mean((1, 3))
            row, column = (north - y) * size, (x - west) * size
            grid[row:row + size, column:column + size] = mean
    if missing != site.get("missing_tiles", []):
        raise SystemExit(f"{site['id']} : couverture non déclarée {missing}")
    return grid, missing, fingerprints


def cell(site, x, y, step=GRID):
    column = (np.asarray(x) - (site["x_km"][0] * 1000 - SHIFT)) / step
    row = (site["y_km"][1] * 1000 + SHIFT - np.asarray(y)) / step
    return np.floor(row).astype(int), np.floor(column).astype(int)


def river_mask(site, shape, step=GRID):
    mask = np.zeros(shape, bool)
    for feature in json.loads(AXES.read_text(encoding="utf-8"))["features"]:
        if feature["properties"]["site"] != site["id"]:
            continue
        for line in np.array(feature["geometry"]["coordinates"], dtype=object):
            points = np.array(line, float)
            for start, end in zip(points, points[1:]):
                count = int(np.hypot(*(end - start)) // 2) + 2
                row, column = cell(site, *np.linspace(start, end, count).T, step=step)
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
    if not rows.size:
        raise SystemExit(f"{site['id']} : aucune graine sur l'axe avec un terrain connu")
    row, column = cell(site, *point)
    index = np.hypot(rows - row, columns - column).argmin()
    return int(rows[index]), int(columns[index])


def connected(height, level, start):
    labels, _ = ndimage.label(np.nan_to_num(height, nan=np.inf) <= level)
    return labels == labels[start] if labels[start] else np.zeros(height.shape, bool)


def passage(site, height, river):
    """Hauteur au-dessus du lit qui relie deux graines fixes, à 0,1 m près."""
    start, end = (on_river(site, river, height, site[key]) for key in ("upstream", "downstream"))

    def reached(level):
        return connected(height, level, start)[end]

    low, high = 0, 600
    if reached(0.0):
        return {"hauteur_de_passage_m": 0.0}
    if not reached(high / 10):
        return {"hauteur_de_passage_m": None}
    while high - low > 1:
        middle = (low + high) // 2
        low, high = (low, middle) if reached(middle / 10) else (middle, high)
    return {"hauteur_de_passage_m": high / 10}


def wave(site):
    """Vitesse d'onde moyenne et part traitée, lues dans un calcul ou supposées."""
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
        steps = int(np.ceil(seconds / dt))
        rows.append({
            "pas_m": step, "mailles": int(cells), "dt_s": dt,
            "pas_de_temps": steps,
            "minutes_de_calcul": {
                name: round(cells * share * steps / throughput / 60, 1)
                for name, share in shares.items()
            },
            "resultats_bruts_Go": round(cells * outputs * engine["bytes_per_cell_per_output"] / 1e9, 1),
        })
    return rows


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("report", type=Path)
    parser.add_argument("--throughput", type=float, help="mailles traitées par seconde")
    parser.add_argument("--basis", help="référence et configuration de la mesure de débit")
    parser.add_argument("--vertical-report", type=Path, help="rapport du fil V pour comparer les débits")
    options = parser.parse_args()
    if (options.throughput is None) != (options.basis is None):
        parser.error("--throughput et --basis doivent être renseignés ensemble")
    settings = tomllib.loads(SITES.read_text(encoding="utf-8"))
    engine = settings["engine"]
    throughput = options.throughput
    runs = [ROOT / site["run"] for site in settings["site"] if "run" in site]
    if throughput is None:
        path = ROOT / engine["run"]
        runs.append(path)
        run = json.loads(path.read_text(encoding="utf-8"))["diagnostic"]
        throughput = run["mailles"] * run["pas"] * run["fraction_traitee_moyenne"] / run["duree_calcul_s"]
    if throughput is None or not np.isfinite(throughput) or throughput <= 0:
        parser.error("la vitesse doit être un nombre strictement positif et fini")
    tools = Path(__file__).resolve().parent
    inputs = (SITES, AXES, MANIFEST, *runs, tools / "site_estimates.py", tools / "reyran_terrain.py")
    manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
    axes = next(entry for entry in manifest["local_dataset"] if entry["id"] == "river-axes")
    if ROOT / axes["path"] != AXES or digest(AXES) != axes["sha256"]:
        raise SystemExit("les axes diffèrent du manifeste")
    datasets = {entry["id"]: entry for entry in manifest["dataset"]}
    report = {
        "objet": "Sites candidats du démonstrateur : estimations, pas des mesures",
        "moteur": {key: value for key, value in engine.items() if key != "run"},
        "entrees_sha256": {
            str(path.relative_to(ROOT)): digest(path) for path in inputs
        },
        "sites": [],
    }
    vertical_rate = None
    if options.vertical_report:
        source = json.loads(options.vertical_report.read_text(encoding="utf-8"))
        rates = source["sites"]
        vertical_rate = rates["million_active_updates_s"] * 1e6
        if not np.isfinite(vertical_rate) or vertical_rate <= 0:
            parser.error("le débit actif du fil V doit être strictement positif et fini")
        report["reference_fil_vertical"] = {
            "rapport": options.vertical_report.name, "rapport_sha256": digest(options.vertical_report),
            "cpu": source.get("cpu"), "mesure": rates,
        }
    report["moteur"].update(cells_per_second=throughput, basis=options.basis or engine["basis"])
    for site in settings["site"]:
        groups = [datasets[name] for name in site["datasets"]]
        listed = {entry["path"]: entry["sha256"] for group in groups for entry in group["file"]}
        grid, missing, fingerprints = terrain(site, listed)
        river = river_mask(site, grid.shape)
        height = height_above_river(grid, river)
        bottom = connected(height, site["bottom_height_m"], on_river(site, river, height, site["upstream"]))
        area = grid.size * GRID**2
        speed, treated, origin = wave(site)
        shares = {"fond_de_vallee": float(bottom.mean()), "grille_entiere": 1.0}
        if treated is not None:
            shares = {"part_mesuree": treated, "grille_entiere": 1.0}
        rows = estimates(site, engine, throughput, area, speed, shares)
        if vertical_rate is not None:
            alternate = estimates(site, engine, vertical_rate, area, speed, shares)
            for row, comparison in zip(rows, alternate):
                row["minutes_de_calcul_debit_fil_vertical"] = comparison["minutes_de_calcul"]
        report["sites"].append({
            "id": site["id"], "titre": site["title"], "emprise_km2": round(area / 1e6, 1),
            "dalles_absentes": missing, "dalles_sha256": fingerprints,
            "sources_relief": {group["id"]: group["license_url"] for group in groups},
            "duree_simulee_h": site["simulated_hours"], "fenetre_utc": site.get("window_utc"),
            "vitesse_onde_m_s": speed, "vitesse_onde_origine": origin,
            "parts_de_grille": shares,
            "fond_de_vallee": {"hauteur_m": site["bottom_height_m"], "part": float(bottom.mean())},
            "passage_de_l_eau": passage(site, height, river),
            "calculs": rows,
        })
    options.report.write_text(json.dumps(report, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    for site in report["sites"]:
        for row in site["calculs"]:
            minutes_v = row.get("minutes_de_calcul_debit_fil_vertical", {})
            minutes = row["minutes_de_calcul"]
            print(site["id"], row["pas_m"], row["mailles"], row["pas_de_temps"],
                  *minutes.values(), row["resultats_bruts_Go"], *minutes_v.values(), sep="\t")


if __name__ == "__main__":
    main()

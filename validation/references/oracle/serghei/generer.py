#!/usr/bin/env python3
"""Genere les fichiers d'entree SERGHEI d'une rupture de barrage 1D (Ritter ou Stoker).
usage: generer.py <dossier_sortie> <n_mailles> <hL> <hR> <dryDepth> <cfl>
       [L=10] [x0=5] [T=6] [bc=REFLECTIVE]"""

import sys, os

d, n, hL, hR, dry, cfl = (
    sys.argv[1],
    int(sys.argv[2]),
    float(sys.argv[3]),
    float(sys.argv[4]),
    sys.argv[5],
    sys.argv[6],
)
L = float(sys.argv[7]) if len(sys.argv) > 7 else 10.0
x0 = float(sys.argv[8]) if len(sys.argv) > 8 else 5.0
T = sys.argv[9] if len(sys.argv) > 9 else "6.0"
bc = sys.argv[10] if len(sys.argv) > 10 else "REFLECTIVE"
NY = 4  # lignes transversales (largeur = 4 dx), reflectives
dx = L / n
os.makedirs(d, exist_ok=True)


def raster(name, row):
    with open(os.path.join(d, name), "w") as f:
        f.write(f"NCOLS {n}\nNROWS {NY}\nXLLCORNER 0\nYLLCORNER 0\nCELLSIZE {dx!r}\nNODATA_value -9999\n")
        line = " ".join(row) + "\n"
        for _ in range(NY):
            f.write(line)


raster("dem.input", ["0.0"] * n)
raster("hini.input", [repr(hL) if (i + 0.5) * dx < x0 else repr(hR) for i in range(n)])
open(os.path.join(d, "parameters.input"), "w").write(
    f"""simLength  : {T}
cfl        : {cfl}
outFreq    : {T}
obsFreq    : {T}
parNx      : 1
parNy      : 1
outFormat  : NETCDF
BCtype     : {bc}
nScreen    : 100000
"""
)
open(os.path.join(d, "sw.input"), "w").write(
    f"""initialMode  : file
initialValue : 0.0
friction     : none
roughness    : 0.0
dryDepth : {dry}
"""
)
open(os.path.join(d, "lines.input"), "w").write(
    f"nLines 1\nsampleRes {dx!r}\nmode 0\nnPoint 2\n0.0 {dx * 1.5!r}\n{L - 0.001 * dx!r} {dx * 1.5!r}\n"
)

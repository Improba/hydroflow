# Validation references

The validation team derives these references independently of the engine before its implementation. The [validation protocol](../../docs/science/protocol.md) explains how the cases use this evidence.

| Directory | Contents | Author |
|---|---|---|
| `analytic/` | One Python module per analytical solution, derived from the publications, and the reference files it generates in `analytic/data/` | Validation team |
| `residuals/` | One independent implementation per solution that compares it with the analytical module and checks its residual in the equations. Every check uses an altered formula as a negative control. | Independent model provider |
| `oracle/` | Definitions of pinned images for external codes, launch scripts and hashed results | Validation and execution teams |
| `requirements.txt` | Pinned dependencies for the isolated Python environment under `.work/` | Validation team |

The project derives its own formulas from publications and keeps third-party code and copyleft files outside this directory.

## Analytical module interface

Each `analytic/<name>.py` is standalone apart from the standard library, NumPy and SciPy. Importing the module has no side effects.

| Name | Role |
|---|---|
| `SOURCE` | Key in the [bibliography](../../docs/science/bibliography.md), section and equation numbers |
| `PARAMS` | Physical and geometric parameters in SI units, including `g` |
| `bed(x)` or `bed(x, y)` | Bed elevation at the supplied points |
| `exact(x, t)` or `exact(x, y, t)` | Exact point values as NumPy arrays matching the input point shape. Returns `(h, u)` in 1D and `(h, u, v)` in 2D. |
| `cell_average(edges, t)` or `cell_average(x_edges, y_edges, t)` | Cell averages of depth and discharge components. The module integrates exactly or uses quadrature with checked relative error below `1e-12`. |
| `DISCONTINUITIES(t)` | Locations of discontinuities of the solution or its derivatives at time `t`. A smooth solution returns an empty list. |

`python -m analytic.<name> --cells N --time T --out reference.csv` writes one row per cell at 17 significant digits after a commented header recording source, parameters and module version. The 1D columns are `x_center,h,q`. The 2D columns are `x_center,y_center,h,qx,qy` with x varying fastest. Compare the finite-volume engine to cell averages.

## Regenerating large references

The [ten-period Thacker case](../cases/l02-thacker-dix-periodes/case.toml) locks both generating modules and the dependency file. Generate the CSVs in a work directory ignored by Git. Run these commands from the repository root with the pinned Python environment active.

```sh
mkdir -p .work/thacker
PYTHONPATH=validation/references python -m analytic.thacker_planar \
  --cells 200 --time 44.857014654663736 --out .work/thacker/thacker_planar_200_10p.csv
PYTHONPATH=validation/references python -m analytic.thacker_radial \
  --cells 200 --time 22.428507327331868 --out .work/thacker/thacker_radial_200_10p.csv
sha256sum .work/thacker/thacker_*_200_10p.csv
```

Compare both hashes with the values in the case's `setup` before running the case. Keep the successful check with the gate evidence. The command parameters come from the case definition.

# Steady profile measurement audit

M01 remains a draft. The eight runs support a station-by-station upstream
water-surface comparison and a collocated outlet prescription. The workbook
does not identify the toe and end of the roller. No solver or acceptance
threshold enters this audit.

## Replay

Codex (GPT-6.3 Astra) independently verified the pinned workbook XML on 29 December 2026,
checking bed profiles, frame means and critical-depth crossings.

From the repository root, set DATA to the directory containing the registered
steady workbook. Python 3.11+ reads cached numeric cells directly from ZIP/XML
and checks the [pinned digest](../measurements/cordoba.toml) before parsing.

```sh
report=validation/reports/gates/r0/steady-profiles
python3 "$report/inspect_profiles.py" "$DATA/SCIDATA2024_SteadyExps_1_to_8_data.xlsx" |
  diff -u "$report/results.md" -
```

[Computed station and consistency table](results.md). All coordinates, stages,
and interval endpoints are in metres. Use the full workbook precision for a run.
The steady ROLLER v.2 data are by Francisco Nicolás Cantero-Chinchilla and Óscar
Castro-Orgaz, CC BY 4.0. [Source and acquisition](../measurements/README.md).

## Boundary and comparison stations

Use x = 0 for the inlet, each experiment's Table 2 discharge, and terminate the
computational reach at that sheet's maximum corrected M coordinate. Prescribe
N from that same row as outlet stage. Retain the physical 15 m length in the
cantilever formula. The holdout covers the whole forcing row, including its
six constituent frames. Do not prescribe its stage 0.054 to 0.058 m farther
downstream at the tailgate. The reported opening there is a gate geometry.

A conservative candidate for each experiment is the 21 corrected M/N stations
of window 3, upstream of the obstacle and the studied leeside jumps. Use the
midpoint of the window 3/4 join from Table 1 to assign stations. Sample model
stage at each recorded M along the observation sidewall. Report the signed
residuals (model minus N), their unweighted mean absolute value and maximum
absolute value separately per run. These summaries weight observed stations
equally. Do not fill the 0.656 to 0.658 m internal gap or interpret the
station mean as an integral over the reach. Exclude windows 4 through 8 from
this restricted comparison, including the boundary station. A whole-profile
comparison outside the roller requires independent roller masks. Window 3
alone cannot validate the jump or the downstream recovery.

## Bed and free-surface datum

Column O is checked against the sum of residual slope, downstream cantilever
and as-built Gaussian in the case datum. The largest absolute deviation in
each run is about 2.5 mm on the obstacle. For the separate N check, transform
each of six A:L elevations individually by adding only the slope and cantilever
at that frame's x, then average the six transformed stages. The maximum absolute
difference from N is below 0.0001 mm in complete rows. This arithmetic agreement
checks processing consistency. It supplies no instrument accuracy estimate.
Four rows have an unavailable frame coordinate (Exp6 I39, I86, G162 and Exp7
K134). Exclude those rows from the six-pair check while retaining their
published M/N/O profile. Use O when computing observed depth and the model's
own bed when computing simulated depth. [Methods, Eqs. 1 and 2, Tables 1, 2 and 5](https://pmc.ncbi.nlm.nih.gov/articles/PMC10966036/).

## Jump diagnostic and exclusions

The final column lists every adjacent pair of interior mean stations for which
depth increases across the rectangular-channel critical depth
`((Q/0.405)^2/9.81)^(1/3)`. This corresponds to a bulk Froude transition
from above unity to at or below unity, using a uniform cross-section velocity
inferred from discharge and observed depth. Each interval describes its two
sample endpoints. It gives neither a measured toe nor a roller length.
Exp4 and Exp5 have no such crossing. Moving toes, submerged states and
nonhydrostatic obstacle flow limit this depth-based diagnostic. Comparing the
remaining six intervals as toe-error bounds would introduce a new physical
assumption. Keep all eight runs out of jump-position scoring until independent
annotations of both roller edges and their variability can be checked against
the source frames, including visibility across the window gaps.

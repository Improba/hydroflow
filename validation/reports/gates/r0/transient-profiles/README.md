# Córdoba dam-break experiment 1

The published corrected profiles support an F-2D-008 candidate for comparing free-surface
snapshots, the time by which positive depth is recorded, and maximum depth across recorded
snapshots. The observed extent is censored at the last available surface point. The profiles
supply neither a resolved front position nor a continuous peak. This observation study leaves
the measurement case unqualified for a D1 verdict.

## Source and datum

Francisco Nicolás Cantero-Chinchilla and Óscar Castro-Orgaz (University of Córdoba),
ROLLER v.2, DOI 10.5281/zenodo.10581318, CC BY 4.0. This report extracts corrected profiles,
selects probe locations, interpolates spatially within individual snapshots and summarizes
the observed records. [Deposit](https://doi.org/10.5281/zenodo.10581318).
[Licence](https://creativecommons.org/licenses/by/4.0/).

Both original workbooks agree with the byte counts and SHA-256 digests in the
[main manifest](../../../../../data/manifest.toml) and the [pinned acquisition record](../measurements/cordoba.toml).
Only the unsteady workbook, sheet Exp1, contributes observations here. M01 uses the steady
workbook, whose corrected surface averages repeat samples from a stationary experiment. Its
uncorrected time-labelled columns cannot stand in for the transient profiles.
[Prior qualification](../measurements/README.md).
[M01 case](../../../../cases/m01-ressauts-obstacle/case.toml).

Read time from the workbook headers with metre units on each corrected `x`, `zs` and `zb`
column. Each measured depth is `zs - zb` using the same row of the same timestamp.
For a probe, interpolate `zs` and `zb` linearly between consecutive eligible samples at that
timestamp, then difference. Compare model and observed surface only after confirming the common
longitudinal origin and vertical datum. Use the paired observed bed for observation depths and the
model bed in the same datum for model depths. Carry any bed representation discrepancy in the comparison.
The source `x` coordinates change slightly across snapshots, so row indices are only for traceability.
Precision printed in the tables describes the extraction, with measurement uncertainty still to establish.

## Support in the data

[Snapshot coverage](snapshots.csv) gives the measured `x` extents and the terminal point's surface,
bed and depth. At 0, 1 and 2 s, 82, 139 and 176 corrected triples reach 9.2858251, 12.737764 and
14.946171 m respectively. Each later snapshot contains 176 triples. There are also 36 bed-only
values at 1 s with no numeric `x` or `zs`. Every terminal point has positive depth. At 1 s the
terminal depth is about 0.0322 m, so the endpoint can witness observed wet reach but cannot locate
the wave front. At 0 s the terminal point sits about 11 mm beyond the reported gate coordinate.
Treat the initial gate transition separately from the downstream probes.

The extractor skips the recurrent long spacings at source row pairs 22/23, 55/56 and 117/118,
and any bracket spanning a missing row. These three row pairs are a support mask for this workbook.
The smallest of their spacings is over 0.11 m, while the largest spacing between consecutive
points outside these pairs is under 0.063 m. The 11.25 m diagnostic has no support at 0 s and lies
inside the 117/118 gap at 1 to 16 s. The gate position (9.275 m) and the outlet (15 m) are diagnostics
excluded from the probe comparison. No extrapolation or temporal interpolation is used.
[Spatial spacing and probe summary](summary.json).
[Per-sample support and source rows](probes.csv).

The four interior probe locations were selected for this evidence study. The intervals in the
third column rely on the published initially dry downstream setup and alignment of that initial
condition with workbook `t = 0 s`. The table alone provides the upper endpoints in the second
column. In particular, the observations at 13 m and 14 m are absent at 1 s. The first recorded
positive depth at 2 s leaves arrival before 1 s possible at those locations.
[Companion article, Methods and Table 3](https://pmc.ncbi.nlm.nih.gov/articles/PMC10966036/).

| Probe x (m) | Positive depth recorded by (s) | Conditional arrival interval (s) | Sampled peak depth (m) | Peak snapshot (s) |
| ---: | ---: | ---: | ---: | ---: |
| 10 | 1 | (0, 1] | 0.252865 | 8 |
| 12 | 1 | (0, 1] | 0.233713 | 8 |
| 13 | 2 | (0, 2] | 0.222625 | 9 |
| 14 | 2 | (0, 2] | 0.211234 | 9 |

The maximum uses matched integer-second snapshots within 0 to 16 s. The supported times are
1 to 16 s at 10 and 12 m and 2 to 16 s at 13 and 14 m. A simulation comparison must use the
same times and spatial support. An unrecorded surface yields a blank value, with no dry flag
or zero depth. [Program output](summary.json).

## Before scoring a measured control

Table 3 reports 0.65 m initial depth at x = 8.962 m, an initially dry downstream reach,
zero imposed inflow after preparation, a fully open tailgate and a gate at x = 9.275 m.
The reported 0.50 m gate travel in 0.162 s is a forcing characteristic. Document how the
release timing and gate motion map to the model's initial state and clock. Review the
representation of the flume bed, the gate, the open outlet and the camera's longitudinal
profile before using any probe in a verdict. Compare the simulated depths on the retained
measurement support. A model front farther downstream than the last observed surface can
be compatible with the observed reach. A two-sided front error or an arrival test using
a wetting threshold requires a separately justified detection and uncertainty model.
The gate and outlet diagnostics do not prescribe the size of any transition or boundary mask.
Surface uncertainty in the rapid front, timing alignment and defensible measured-case tolerances
remain open. No tolerance or model result is reported here.
[Companion article, Methods and Table 3](https://pmc.ncbi.nlm.nih.gov/articles/PMC10966036/).
[Validation protocol](../../../../../docs/science/protocol.md).

## Offline replay

Verification by Codex (GPT-6) on 29 December 2026 used the published workbook XML and checksums.
The scripts use Python 3.11 or later and the standard library. The default cache is `data/cache`.
An existing verified cache can also be supplied with `--cache`. See the acquisition procedure
when the workbooks are absent. [Data sources](../../../../../docs/data/sources.md).

```sh
python3 -B validation/reports/gates/r0/transient-profiles/extract.py
python3 -B validation/reports/gates/r0/transient-profiles/test_extract.py -v
```

The first command verifies the byte-for-byte replay of the three evidence tables. The eight
tests cover wrong bytes, a substituted steady workbook, wrong datum fields or time labels,
incomplete rows, gaps, off-profile locations, explicit gate and outlet exclusions, the sampled
peaks and the absence of an observed dry timestamp. No formula was evaluated and no engine was run.

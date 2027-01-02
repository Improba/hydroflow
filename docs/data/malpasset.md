# Malpasset and the Reyran Valley

> Search on 29 December 2026. Malpasset dam failure on 2 December 1959, in the municipality of Fréjus.
> Verification used scripts to extract measurements from published tables and `data/tools/reyran_terrain.py` to calculate volume and fit the coordinate transformation. A review by another model was recorded in the PR.

## 1. Assessment

| Use | Assessment |
|---|---|
| Demonstrator of a fictional breach on present-day terrain | **Feasible under stated assumptions.** The open terrain data cover the valley. Define the riverbed, the coastal boundary condition and the flow paths under the motorway |
| Validation against the 1959 observations, with data included in the repository | **Currently excluded.** The official copy of the pre-failure terrain comes in a GPLv3 package that [decision X1](../plans/decisions.md) keeps outside the repository. The search found no copy with verified broader rights |
| Compare a calculation on present-day terrain with the 1959 measurements | **Unsuitable as validation evidence.** The valley has changed, so the discrepancy would combine errors from the calculation and from the terrain |

Two rights questions remain open. The project owner handles all external contact under X4.

1. For EDF, may the digitized 1931 points be redistributed outside the GPL?
2. For EDF and the archive holding the police survey, what rights apply to the original measurements? The file reproduces values from articles published under CC BY 4.0 and cites the sources. The rights to the underlying records are still not established. **The repository is public, by decision of the owner, and the file is in it.** Remove the file if permission is refused.

## 2. Measurements

[`measurements.csv`](../../data/observations/malpasset/measurements.csv) holds 29 points in the local coordinate system used in the publications.

| Measurement | Count | Origin |
|---|---|---|
| Flood marks recorded by police, P1 to P17 | 17 peak levels | Post-disaster survey |
| Electrical transformers, A to C | 3 outage times in seconds from the presumed breach | Indirect evidence of flood arrival |
| EDF 1:400 physical model, S6 to S14 | 9 peak levels and arrival times converted to full scale | 1964 scale model |

The levels and flood marks come from Biscarini et al. Qiao et al. give the same probe levels. Probe coordinates come from Qiao et al. and are reported to the centimetre. Coordinates from Biscarini et al. are also retained and differ by up to 0.1 m. Probes S6 to S14 are called G6 to G14 in the first article and 6 to 14 in the second.

Both articles are published under CC BY 4.0. The rights to the underlying surveys and their measurement uncertainties are **unknown**. [Biscarini et al. (2016), Water 8(11), 545, tables 2 to 4](https://www.mdpi.com/2073-4441/8/11/545), [Qiao et al. (2022), Water 14(17), 2671, table 1](https://www.mdpi.com/2073-4441/14/17/2671).

Before comparing results:

1. Two sets of probe arrival times differ by at most 9 s. Both are retained. The primary source still needs to be examined.
2. Transformer A is at X = 5500 in Biscarini et al. and X = 5550 in the TELEMAC and BASEMENT documentation. The file retains its source value. [BASEMENT documentation](https://arxiv.org/pdf/2102.12862).
3. The exact breach time is uncertain. The intervals from A to B (1,140 s) and A to C (1,320 s) do not depend on it. The lag between flood arrival and outage remains uncertain.
4. A separate study reports that P13, P14, P16 and P17 may lie below the ground elevations on the 1931 map. This claim remains unverified here.
5. Several published codes overpredict the levels at S7 and S9 by several metres. One centimetre in the scale model represents four metres in the field.

## 3. Pre-failure terrain

EDF digitized 13,541 points from a 1931 IGN map at 1:20,000. Nearly all published codes use them.

| Location | Listed licence |
|---|---|
| Official openTELEMAC repository, `malpasset` example | GPLv3 for the package, with no data-specific terms |
| Derivative repositories (Zenodo, GitHub) | GPLv3 or a broader licence with no evidence that the author could grant it. Exclude these copies |
| 1931 sheet at 1:20,000 | Unknown. The sheet was absent from the IGN catalogue searched |

Photogrammetry is an untested option for reconstructing the terrain. IGN provides five images from 1 August 1950, before the dam, as well as images from 4 and 16 December 1959, shortly after the breach, under Open Licence 2.0. The achievable accuracy is unknown. [IGN terms](https://remonterletemps.ign.fr/cgu).

## 4. Present-day terrain

The `reyran-gorge` dataset covers the dam site. The `reyran-vallee` dataset completes the coverage from the reservoir to the sea. Both use the June 2022 survey flight.

- **The present-day basin remains usable.** Closing it with a fictitious wall on the dam alignment and filling it to the evening water level of 100.12 m gives a volume of the same order as the published release of 48 to 50 million m³. The result is insensitive to wall length and changes by at most about half a percent with grid spacing. This check leaves the historical basin floor uncertain. [Terrain report](../../validation/reports/gates/r0/terrain-reyran.json).
- **The downstream valley has changed.** The Reyran was embanked along a new alignment after 1960, and the A8 motorway crosses the valley on embankments. Check the flow paths under the motorway before any calculation.
- **The Sainte-Brigitte station measures discharge**, first under code `Y532501001` and now `Y532501002`. It recorded the flood of 1 December 2019, whose peak the producer flags as doubtful. To study this event, obtain observed levels or a flood extent and tie the gauge datum to the terrain. The hydrograph is available from the [national archive](sources.md#5-discharge-and-stage).

## 5. Converting local coordinates to Lambert-93

The search found no published conversion. This fit uses 29 matching points from a public file whose coordinate system is unspecified. The fit interprets that system as extended Lambert II.

```text
E = 953595 + Y      N = 1849222 − X      in EPSG:27572, then convert to EPSG:2154
```

As a plausibility check, the 17 flood marks were shifted by −400 to +400 m over the current terrain to find where their elevations best matched the ground. The best fit for all points is close to the formula. When restricted to P1 to P8, the points closest to the dam, it shifts away. The formula can place points on a map. Its accuracy and the vertical datum of the measurements remain unknown, so comparisons of water levels require a verified transformation. [Terrain report](../../validation/reports/gates/r0/terrain-reyran.json).

## 6. Published parameters

| Parameter | Value | Source |
|---|---|---|
| Reservoir water level on the evening of 2 December | 100.12 m. Calculations use 100 m | [CFBR](https://www.barrages-cfbr.eu/IMG/pdf/2022_06_04_cfbr_malpasset_accident_cigb21.pdf) |
| Released volume | 48 to 50 million m³ | [Dewals et al. 2006](https://orbi.uliege.be/bitstream/2268/2609/1/Full%20paper%20final.pdf), Biscarini et al. 2016 |
| Friction | Strickler coefficient of 30 to 40 from the scale model, equivalent to Manning’s n of 0.033 to 0.025. Calculations often use 0.033 | Dewals et al. 2006, [George 2010](https://www.bu.edu/pasi-tsunami/files/2012/11/George2010.pdf) |
| Breach | Complete and instantaneous, with an initially dry downstream valley | Assumption shared by the published codes |

A peak discharge of 30,000 m³/s is cited without a documented method. Treat it as unverified.

See also [public data sources](sources.md) and [field cases with measurements](cas-reels.md).

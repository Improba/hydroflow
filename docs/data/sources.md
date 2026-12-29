# Public data sources

> Access tested with live requests on 29 December 2026. This note records what each source provides, its reuse terms and its gaps.
> An unknown right is one the search could not establish. Obtain evidence before relying on it.
> Verification used scripted requests and checksums. A review by another model was recorded in the PR.

## 1. Summary

| Need | Selected source | Licence | Automated access |
|---|---|---|---|
| Terrain | IGN LiDAR HD digital terrain model, 0.5 m | Open Licence 2.0 | Yes, with checksum verification |
| Fallback terrain | IGN RGE ALTI, 1 m | Open Licence 2.0 | Yes |
| Watercourse centre lines | BD TOPAGE (Sandre) | Open Licence 2.0 | Yes. Responses can return features in a different order |
| Discharge and stage over the last month | Hub’Eau, real-time observations | Open Licence | Yes |
| Mean and peak daily discharge over the station’s lifetime | Hub’Eau, derived observations | Open Licence | Yes |
| Detailed hydrograph for a historical flood | National hydrometric station archive | Open Licence 2.0 | Yes, in packages of 0.2 to 1.1 GB. Three packages tested |
| Riverbed | **No open national source found.** Local datasets exist, including Brittany | Check each dataset | Depends on the dataset |
| Land cover for estimating roughness | IGN OCS GE or CoSIA | Open Licence 2.0 | Licence reviewed. Access untested |
| Coastal terrain and shallow bathymetry | Litto3D PACA 2015 (Shom) | Open Licence 2.0 | Licence reviewed. Access untested |

## 2. Conventions

- Use one projected coordinate system per study. In France, use EPSG:2154 (Lambert-93) and NGF-IGN69 elevations.
- Use UTC and SI units in the engine. State units at interfaces.
- Preserve missing values and disclose any infilling.
- Coarsen the native terrain grid locally by block averaging. If a block contains a missing value, its output cell is missing.

## 3. Terrain: LiDAR HD digital terrain model

| Topic | Finding |
|---|---|
| Licence | Open Licence 2.0. [Data catalogue](https://www.data.gouv.fr/datasets/mnt-lidar-hd) |
| Access | The Géoplateforme raster service requires no API key. The WFS layer `IGNF_LIDAR-HD_METADONNEE:metadata` gives the flight date, release date and download URL for each tile. The manifest records this raster `GetMap` request, which aligns to the native grid |
| Format | A 1 km tile with 2,000 × 2,000 values, uncompressed 32-bit GeoTIFF, about 16 MB. Missing data are coded as −9999. The file identifies Lambert-93. The data provider’s documentation establishes the geodetic system |
| Stability | Two requests for each of two tiles returned identical bytes on the same day. This test provides no guarantee from the producer. An IGN reissue changes the checksum and causes retrieval to fail with a diagnostic |
| Service rate | Response headers advertise about one request per second. Maximum 5,010 pixels per side |

Pitfalls observed during testing:

1. **The native grid has a quarter-metre offset.** The northwest corner of a tile is at (X km − 0.25 m, Y km + 0.25 m). Requests aligned to whole kilometres trigger resampling. Almost all values on the test tile changed, with a maximum difference of 5.5 m on a steep slope.
2. **The service also interpolates missing values** when the requested spacing differs from 0.5 m. This can produce elevations such as −8830 m that escape a check for −9999.
3. **In the channel, the measured elevation represents the water surface on the flight date.** A separate survey or assumption is needed for the riverbed.
4. **Structures** such as embankments, bridges and culverts may block the flow path in the terrain grid. Check them site by site.
5. **Offshore tiles may be absent.** Tile 1004-6265 off Fréjus is one example.

RGE ALTI is the fallback under Open Licence 2.0 through layer `ELEVATION.ELEVATIONGRIDCOVERAGE.HIGHRES` of the same service. Data sources and accuracy vary by area. [RGE ALTI catalogue entry](https://www.data.gouv.fr/datasets/rge-alti-r).

## 4. Watercourses: BD TOPAGE

- The Sandre WFS endpoint `https://services.sandre.eaufrance.fr/geo/topage` was tested in Lambert-93 with GeoJSON. [Catalogue entry and Open Licence 2.0](https://www.data.gouv.fr/datasets/bd-topage-r).
- The dataset provides centre lines and broad width classes. Cross-sections and bed elevations are unavailable.
- Two identical requests for 2,049 reaches returned the same features in different orders, changing the file checksum. Preserve the extract with the study and compute the checksum on that archived file.

## 5. Discharge and stage

**Hub’Eau** hydrometry API v2 requires no API key. The Open Licence includes commercial use with attribution. [Terms](https://hubeau.eaufrance.fr/page/conditions-generales).

| Service | Coverage | Limitations |
|---|---|---|
| `observations_tr` | One month | Requests for older dates return an explicit error |
| `obs_elab` provides `QmnJ` daily mean discharge, `QIXnJ` daily maximum discharge, `HIXnJ` daily maximum stage and `QmM` monthly mean discharge | Since the station opened, with some days missing | Aggregate indicators only |

- Discharge is in L/s, stage in mm, and time in UTC.
- Values of `altitude_ref_alti_station` at nearby stations are difficult to reconcile, for example 13.0 and 0.01193. Verify the units before use.
- Observations may be missing even during floods. The Argens at Roquebrune has no daily maximum for 15 or 16 June 2010.
- Each value includes a status and quality flag. The largest floods often carry the “doubtful” flag. Keep it visible to users.

**HydroPortail** offers free access without an account. A station’s “Série de mesures” page offers a CSV export of the displayed observations. The test period from 30 November to 3 December 2019 returned 68 instantaneous discharges for the Reyran (`Y532501001`) and 70 for the Argens (`Y531201001`), at variable intervals. The page uses an undocumented internal endpoint without a service guarantee. Reuse rights remain unknown. Use HydroPortail to locate floods and obtain the values to retain from the archive below. [Legal notice](https://hydro.eaufrance.fr/edito/mentions-legales).

**National archive.** Yearly files contain instantaneous stage and discharge values for each public station as recorded on 12 May 2026. Packages group stations by the first letter of their codes. Three of the seven packages were opened. Each station has one folder with one compressed CSV per year, stage in mm, discharge in L/s and quality flags. The archive includes the Quimperlé (2013), Liane (2023), Reyran and Argens (2019) floods. The first links are broken. Use the links whose descriptions give the station code letters. Some stations listed in HydroPortail are absent, including the Marguet dam. [Hydrometric station data, Open Licence 2.0](https://www.data.gouv.fr/datasets/donnees-aux-stations-hydrometriques).

## 6. Gaps

| Gap | Consequence |
|---|---|
| Riverbed elevation | Declare and show the assumed bed (F-PRJ-006), or select a site with an exposed or surveyed riverbed |
| Roughness coefficients | Document the assumption used to derive roughness from land cover |
| Gauge datums in terrain coordinates | Establish the vertical tie for each station |
| Consistent observed flood extents and levels across the territory | Use local flood-mark datasets and review reuse terms individually |

## 7. Retrieving the data

`data/manifest.toml` records each file’s URL, licence, size and checksum. Git ignores the cache, either `data/cache/` or the location set with `DATA_CACHE`.

| Command | Effect |
|---|---|
| `scripts/fetch_data.sh` | Retrieves and verifies the default datasets |
| `scripts/fetch_data.sh reyran-gorge reyran-vallee` | Retrieves the two complementary datasets covering the whole valley |
| `scripts/fetch_data.sh --check` | Checks the cache offline |
| `scripts/fetch_data.sh --lint` | Checks the manifest only |
| `scripts/fetch_data.sh --list` | Lists datasets and sizes |

A matching checksum establishes file identity. Check the projection, type, extent and values of each terrain tile before adding it. For the Reyran, `data/tools/reyran_terrain.py` performs these checks. [Terrain report](../../validation/reports/gates/r0/terrain-reyran.json).

Evaluate new hosts here before adding them to the allowlist in `scripts/fetch_data.py`.

See also [Malpasset and the Reyran Valley](malpasset.md), [field cases with measurements](cas-reels.md) and [candidate sites](sites.md).

# Public data sources

> This note records what each source provides, its reuse terms and its gaps. The original access checks ran on 29 December 2026.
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
| Laboratory free-surface and bed profiles | ROLLER v.2, University of Córdoba | CC BY 4.0 | Pinned ZIP members with offline workbook checks |
| Laboratory urban district depths and outlet shares | Liège urban district, Zenodo 5254164 | CC BY 4.0 | Offline checks of the two deposited RAR files |
| Laboratory weir surface profiles | VAMONOS v3, Zenodo 5062775 | CC BY 4.0 | Offline checks of the archive, description, and selected ZIP members |
| Laboratory wave elevations and bottom loads | FloWave, Edinburgh DataShare 3120 | CC BY 4.0 | Offline checks of the deposited ZIP and measurement tables |

The optional [Plan IGN](https://www.data.gouv.fr/datasets/plan-ign) background
uses the IGN Géoplateforme [WMS service](https://data.geopf.fr/wms-r?SERVICE=WMS&VERSION=1.3.0&REQUEST=GetCapabilities).
The 30 December 2026 metadata check covered the layer
`GEOGRAPHICALGRIDSYSTEMS.PLANIGNV2`, EPSG:2154 and PNG images.
Attribution is Plan IGN © IGN, Open Licence 2.0. The Studio requests a
single image of the study extent only after explicit consent. The
[offline test](../testing.md#software-verification) substitutes a local
fixture for this image. It makes no claim about live response or availability.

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

The [reader contract](../contracts/terrain.md) describes the supported Lambert-93 inputs,
including how to supply evidence for IGN69 heights when it is absent from the file.
The [registered replay](../../validation/reports/gates/d2/terrain/README.md)
checks two tiles and a synthetic gap. A missing value stays missing.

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

Use [`hydroflow fetch-terrain`](../contracts/terrain.md#registered-ign-terrain-by-area)
to prepare a Lambert-93 grid from the registered Reyran gorge extent.
`terrain_source_date` identifies the eligible manifest dataset and its
documented IGN edition. The command verifies the pinned native WMS tiles,
clips and coarsens locally, and keeps missing values visible. Add
`--allow-network` to consent to missing tile requests at `data.geopf.fr`.
The supplementary valley dataset records two editions in its attribution
and remains available as a dataset through the cache script below.

`data/manifest.toml` records each file’s URL, licence, size and checksum. Git ignores the cache, either `data/cache/` or the location set with `DATA_CACHE`.

| Command | Effect |
|---|---|
| `scripts/fetch_data.sh` | Retrieves and verifies the default datasets |
| `scripts/fetch_data.sh reyran-gorge reyran-vallee` | Retrieves the two complementary datasets covering the whole valley |
| `scripts/fetch_data.sh --check [dataset ...]` | Checks selected datasets offline, or the default datasets when no name is supplied |
| `scripts/fetch_data.sh --lint` | Checks the manifest only |
| `scripts/fetch_data.sh --list` | Lists datasets and sizes |

A matching checksum establishes file identity. Check the projection, type, extent and values of each terrain tile before adding it. For the Reyran, `data/tools/reyran_terrain.py` performs these checks. [Terrain report](../../validation/reports/gates/r0/terrain-reyran.json).

Evaluate new hosts here before adding them to the allowlist in `scripts/fetch_data.py`.

## 8. Córdoba flume measurements

Both workbooks come from ROLLER v.2, DOI `10.5281/zenodo.10581318`. Credit Francisco Nicolás
Cantero-Chinchilla and Óscar Castro-Orgaz (University of Córdoba), retain the CC BY 4.0 notice,
and identify any changes when reusing the data. [Deposit](https://doi.org/10.5281/zenodo.10581318)
· [Licence](https://creativecommons.org/licenses/by/4.0/)

| Dataset | Pinned workbook in `Package1/` | Observations |
|---|---|---|
| `cordoba-jumps-zenodo-10581318` | `SCIDATA2024_SteadyExps_1_to_8_data.xlsx` | Eight steady hydraulic-jump profiles for M01 |
| `cordoba-transient-zenodo-10581318` | `SCIDATA2024_UnsteadyExps_1_to_8_data.xlsx` | Eight transient experiments. Dam break 1 has spatial profiles at integer seconds |

The main manifest records each workbook's byte count and SHA-256, with `archive_member`
identifying its path inside the common archive. The standard fetcher checks the cached
workbook offline. For acquisition, use the archived range verifier below. It checks the HTTP
206 response, ZIP header, decoded length, CRC and SHA-256 for each workbook. Zenodo declares
the full archive's MD5. The range verifier checks only the downloaded members.
[R0 measurement qualification](../../validation/reports/gates/r0/measurements/README.md)

From the repository root, select the directory containing the existing workbooks. To acquire
them if absent, run the archived verifier without `--check` against that directory. It requests
only the pinned members. With Python 3.11 or later, verify both originals before staging them
and then check the staged files via the main manifest.

```sh
cordoba_originals=.work/measurements
cordoba_cache=${DATA_CACHE:-data/cache}
python3 -B validation/reports/gates/r0/measurements/verify_cordoba.py --check "$cordoba_originals"
steady_cache="$cordoba_cache/data/cordoba-jumps-zenodo-10581318"
transient_cache="$cordoba_cache/data/cordoba-transient-zenodo-10581318"
mkdir -p "$steady_cache" "$transient_cache"
cp "$cordoba_originals/SCIDATA2024_SteadyExps_1_to_8_data.xlsx" "$steady_cache/"
cp "$cordoba_originals/SCIDATA2024_UnsteadyExps_1_to_8_data.xlsx" "$transient_cache/"
scripts/fetch_data.sh --check --cache "$cordoba_cache" \
  cordoba-jumps-zenodo-10581318 cordoba-transient-zenodo-10581318
```

The steady and transient records support separate comparisons. The transient workbook supports
snapshot peaks and, where observations permit, arrival intervals. Its tabular sampling gives
no subsecond arrival or continuous peak. Registration establishes source identity and reuse
terms. Case qualification follows the [validation protocol](../science/protocol.md).

### Replaying historical evidence

The historical corpus check uses the exact pre-integration inputs from commit
`79d2d4cf0688c93a1e3a948d4bf61265fa77de18`. Its manifest SHA-256 is
`f75a9b2e6c052332d120d5fa0aafc488b6e55b6a13cd62b18c2e3481b2d3fe4b`, also recorded
in the [site comparison](../../validation/reports/gates/r0/sites-comparaison.json).
Replay that snapshot in an ignored directory to use the original checksums.

```sh
mkdir -p .work
cordoba_baseline=$(mktemp -d .work/cordoba-baseline.XXXXXX)
git archive 79d2d4cf0688c93a1e3a948d4bf61265fa77de18 | tar -x -C "$cordoba_baseline"
python3 -B "$cordoba_baseline/validation/reports/gates/r0/corpus-review/verify.py"
```

## 9. Liège district and VAMONOS weir measurements

The [data manifest](../../data/manifest.toml) pins two additional laboratory datasets by
file size and SHA-256. Both use CC BY 4.0. Preserve the manifest attribution and licence,
and identify any changes when reusing the files. [Liège deposit](https://doi.org/10.5281/zenodo.5254164) ·
[VAMONOS deposit](https://doi.org/10.5281/zenodo.5062775) · [Licence](https://creativecommons.org/licenses/by/4.0/)

| Dataset | Pinned inputs | Draft case |
|---|---|---|
| `liege-urban-zenodo-5254164` | `Dataset 1.rar` contains both district HDF5 scenarios. `ModelsParameters.rar` contains geometry and rating curves. | M02 compares inlet depths in metres and outlet shares after dividing the reported percentages by 100. |
| `vamonos-zenodo-5062775` | `Processed_data.zip`, its 18 result files and nine geometry PDFs, and the deposited `Data_package_description.pdf`. | M03 compares free-surface measurements. The low-Y survey section is downstream and is the candidate location for the stage prescription. |

These registrations use local staging. From the repository root, set `district_originals` and
`weir_originals` to directories containing the verified originals. The cache paths below
preserve the exact member names and directory structure. Use a fresh cache when replacing
unverified files.

```sh
district_originals=/path/to/liege-originals
weir_originals=/path/to/vamonos-originals
measurement_cache=${DATA_CACHE:-data/cache}
district_cache="$measurement_cache/data/liege-urban-zenodo-5254164"
weir_cache="$measurement_cache/data/vamonos-zenodo-5062775"
mkdir -p "$district_cache" "$weir_cache"
cp "$district_originals/Dataset 1.rar" "$district_originals/ModelsParameters.rar" "$district_cache/"
cp "$weir_originals/Processed_data.zip" "$weir_originals/Data_package_description.pdf" "$weir_cache/"
unzip -n "$weir_cache/Processed_data.zip" 'Processed_data/*/*_Result.txt' \
  'Processed_data/*/*_Geometry.pdf' -d "$weir_cache"
scripts/fetch_data.sh --check --cache "$measurement_cache" \
  liege-urban-zenodo-5254164 vamonos-zenodo-5062775
```

In the district data, a shared sample index cannot synchronize the time series, and
seven groups lack some time series and dispersions. Review the group selection, aggregation
and target uncertainty before freezing M02. For M03, check the bed and datum at the
downstream survey section and hold that section out if it supplies the stage. Using the
physical outlet requires a justified level transfer. The survey transform, crest masks and
observation uncertainties also require review. The 5% value in the package description is
a sampling design bound studied on Weir 4. [Measurement coverage and offline inspection](../../validation/reports/gates/r0/measurement-coverage/README.md)

## 10. FloWave wave elevations and bottom loads

`flowave-datashare-3120` registers `DataShareET.zip` for explicit local staging. The
[University of Edinburgh full record](https://datashare.ed.ac.uk/items/b23f0540-5a96-40cc-b5d6-394d1dfeb17a/full)
reports MD5 `0bd98348b73345bf8421131672421c54`, which matched the original retrieved on
30 December 2026. The [manifest](../../data/manifest.toml) pins the original's byte count and SHA-256.
Credit Roman Gabl, Samuel Draycott, Ajit C. Pillai and Thomas Davey (2021), University of
Edinburgh, preserve the CC BY 4.0 notice, and identify any changes when reusing the files.
[Deposit](https://doi.org/10.7488/ds/3120) · [Licence](https://creativecommons.org/licenses/by/4.0/)

From the repository root, set `flowave_original` to the deposited ZIP. The verifier and
inventory use Python 3.11 or later and run offline. The inventory reads selected text tables
directly from the verified ZIP and writes JSON to standard output.

```sh
flowave_original=/path/to/DataShareET.zip
flowave_cache=${DATA_CACHE:-data/cache}
flowave_target="$flowave_cache/data/flowave-datashare-3120"
mkdir -p "$flowave_target"
cp "$flowave_original" "$flowave_target/"
scripts/fetch_data.sh --check --cache "$flowave_cache" flowave-datashare-3120
python3 -B scripts/inspect_flowave.py --cache "$flowave_cache" > "$flowave_cache/flowave-inventory.json"
```

The inventory reports each run's measurement files, column labels and units, sample counts,
and differences from the nominal capture durations and rates. Conditions follow Tables 2
through 4 of the [methods article](https://doi.org/10.3390/data6100103), including the nominally
quiet runs ETD0001 and ETD0012. WG4 measures surface elevation in mm at the gauge over the
centre of the force plate. Fz records vertical force in N. Sample timestamps are absent from
the text tables. The reported common trigger and nominal rates leave the exact sample offsets
and gap locations unresolved. Count discrepancies, including the larger force sample count
for ETG0001, remain visible without repair.

See also [Malpasset and the Reyran Valley](malpasset.md), [field cases with measurements](cas-reels.md) and [candidate sites](sites.md).

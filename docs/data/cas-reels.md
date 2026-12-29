# Field cases with measurements

> Search on 29 December 2026 for real sites with observations, in France and elsewhere. The science workstream covers the United Kingdom, United States and laboratory cases separately.
> CAP-2 calls for at least two field cases with measurements. This note identifies candidates. The validation corpus governs selection, thresholds and protocol.
> Verification used scripts to retrieve and review the licences for terrain, surveyed profiles, discharge records and flood marks at Quimperlé. The other cases need corroboration before use.

## 1. Assessment

| Rank | Case | Status |
|---|---|---|
| 1 | **Quimperlé** (Ellé, Isole, Laïta), flood of 24 December 2013 | All components obtained. The applicable terms permit reuse. Technical questions remain |
| 2 | **Châteaulin** (Aulne), December 2000 and December 2013 | Same data producers, with discharge records for both floods in the archive. The river is canalized and the dams need to be represented |
| 3 | **Aude 2018 and Argens 2010** | Purpose-built dataset. **Licence unknown** because the repository was undergoing maintenance on the day of the search |
| 4 | **Gorges de l’Ardèche**, October 2021 | Bed surveyed two days before a flood. **Licence unknown** for the same reason. Flood marks are unavailable |

Quimperlé and Châteaulin are similar Breton rivers with tidal influence downstream. Pair Quimperlé with a Mediterranean case to cover different river conditions.

## 2. Quimperlé, 24 December 2013

From the Ty Nadan station to the confluence is about 7 km in a straight line.

| Component | Source | Licence or reuse terms |
|---|---|---|
| Terrain at 0.5 m | LiDAR HD digital terrain model, with tiles available for the site | Open Licence 2.0 |
| Riverbed | Surveyed cross-sections on all three rivers from the [Brittany river topography and bathymetry database](https://www.data.gouv.fr/datasets/banque-de-donnees-topo-bathymetriques-des-cours-deau-en-bretagne) | Open Licence 2.0 |
| Inflow discharges | Ellé at Ty Nadan (`J474201001`) and Isole at Quimperlé (`J481301001`), from the [national hydrometric station archive](https://www.data.gouv.fr/datasets/donnees-aux-stations-hydrometriques) | Open Licence 2.0 |
| Stage at the confluence | Station `J490201002`, same archive | Open Licence 2.0 |
| Observed levels | [Flood marks](https://www.reperesdecrues.developpement-durable.gouv.fr/mentions-legales), with 41 elevations judged valid for this flood, including 16 peak levels | Reuse and redistribution permitted with © VIGICRUES and the update date. Keep the records separate from personal data |

Resolve these issues before using the case for validation.

1. **Vertical datum of surveyed profiles.** The data omit it. Exclude or flag interpolated and undated profiles.
2. **Ty Nadan gauge.** The level derived from the gauge differs from a nearby flood mark by 0.8 m. The cause remains unknown.
3. **Peak discharges.** The producer flags them as doubtful. From 22 to 27 December the open archive contains 33 values for the Ellé and 72 for the Isole, with peaks of 196 and 90 m³/s.
4. **Downstream boundary.** If the stage measured at the confluence defines the downstream boundary, use independent observations to check the results.
5. **Structures.** Inventory the flap gate, bridges and movable flood barriers.
6. **Flood marks.** Most come from photographs and rarely have uncertainty estimates. Compare simulated peak levels only with marks recorded as peaks.

## 3. Datasets to revisit when the repository is available

| Dataset | Contents | Limitations |
|---|---|---|
| [10.57745/IXXNAY](https://doi.org/10.57745/IXXNAY), described by [Godet et al. 2025](https://essd.copernicus.org/articles/17/2963/2025/) | Aude 2018, Argens 2010 and Alpes-Maritimes 2015. Terrain at 5 m, hydrographs, flood marks and flood extents | Simulated discharges and no bathymetry. An earlier dataset from the same team prohibits commercial use, so verify this dataset’s terms independently |
| [10.57745/vkicab](https://doi.org/10.57745/vkicab) | Gorges de l’Ardèche. Terrain and riverbed at 1 m, surveyed on 1 October 2021 | Useful for studying flood propagation between two stations |

## 4. Other candidates

| Case | Limitation |
|---|---|
| Liane and Canche, November 2023 | Open flood extents and marks, with bathymetry unavailable. Suitable fallback sites for a flood demonstrator |
| Vesdre 2021 (Belgium) | Terrain and flood extents under CC BY 4.0. No joint riverbed and discharge dataset. Interpolated stages |
| Mandra 2017 (Greece) | Small case under CC BY 4.0 with simulated discharges only |
| Ahr 2021 (Germany) | Terrain at 10 m with an unrealistic riverbed |
| Alex 2020 (Roya, Vésubie) | Sediment transport beyond the intended model’s scope |
| Malpasset 1959 | Historical terrain is outside the repository. See the [Malpasset note](malpasset.md) |

See also [public data sources](sources.md) and [candidate sites](sites.md).

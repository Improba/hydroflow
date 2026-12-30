# Candidate sites for the demonstrator

This note addresses Q2 and Q3 of the [product reference](../PRODUCT.md) and records the evidence considered in the [Reyran decision](../architecture/adr/0012-demonstrator.md). Runtime projections guide sizing, and prototype runs measure costs and identify sensitivities. D1 and D2 verify the assumptions and timings on the delivered engine.

## Candidate comparison

| Site | Proposed use | Main condition |
|---|---|---|
| Reyran Valley | First choice for a fictional dam-break wave on present-day terrain | Check how the D2 scheme represents the channel bed, the A8 crossing and the coastal boundary |
| Quimperlé, 24 December 2013 | First candidate for comparison with field measurements and possible river flood fallback | Tie the elevations to a common datum, assess the hydrographs, inventory the structures present in 2013 and account for the tide |
| Lower Liane Valley, 10 November 2023 | Conditional fallback for a river flood exercise | Obtain the downstream time series at the Marguet dam or test several downstream conditions, then assess initial conditions and flood marks for each peak |

Malpasset 1959 remains excluded from the measured cases until reuse rights to the historical terrain are established. Present the Reyran exercise as a fictional breach on present-day terrain. [Malpasset note](malpasset.md).

## Data, rights and baseline assumptions

| Component | Reyran | Quimperlé | Liane |
|---|---|---|---|
| IGN terrain at 0.5 m, Open Licence 2.0 | 95 tiles, 2022 flight | 64 tiles, 2024 and 2025 flights | 40 tiles, 2023 and 2024 flights |
| Riverbed | Use unmodified terrain initially. Compare with a lowered bed and vary Manning’s n | Reconstruct the bed using surveyed profiles from the Brittany database, Open Licence 2.0. Check their method, survey date and vertical datum | Vary the assumed bed depth while awaiting surveys |
| Forcing | Fictional reservoir and instantaneous release. Assumed sea level and roughness | Ellé and Isole discharges and Laïta stage at the confluence from the national archive, Open Licence 2.0 | Discharge at Isques from the same archive. Stage at the Marguet dam listed on HydroPortail and absent from the archive examined |
| Observations | None for this exercise | 41 retained elevations, including 16 peaks. Keep flood marks independent of the downstream boundary for validation | Three peaks, on 7, 10 and 14 November. Quality is unspecified for about half the flood marks |

Attribute reused flood marks to © VIGICRUES and include the update date. Reuse rights on HydroPortail remain unknown. See the [public sources](sources.md), [field cases](cas-reels.md) and [manifest](../../data/manifest.toml).

At Quimperlé, explain the 0.8 m difference at Ty Nadan and the doubtful peaks in both discharge series. Tides at the downstream boundary and varying inflows must be represented before using the river flood fallback. The Liane costing window runs from 9 November at 00:00 UTC to 12 November at 00:00 UTC, covering the peak on 10 November. Check the initial state after the 7 November peak and assess flood marks for 10 November. Test a longer window if initial or downstream conditions affect the results. The Quimperlé estimate uses an equally provisional window from 23 to 26 December, both at 00:00 UTC.

## Size and cost

The [comparison report](../../validation/reports/gates/r0/sites-comparaison.json) gives cell count, time steps, minutes and output volume by site at 10, 5 and 2 m. The Reyran covers 96 km² for one simulated hour, Quimperlé 64 km² over 72 hours and the Liane 40 km² over 72 hours. At 10 m, the two river channels span a few cells. Use this resolution to prepare a trial.

| Site | Partial-grid scenario | Full-grid scenario |
|---|---|---|
| Reyran | Reuse the processed share of the grid observed at 10 m in the coastal diagnostic at 5 and 2 m | Process every cell at every step |
| Quimperlé | Mask connected to the centre line and no more than 6 m above the local bed | Process every cell at every step |
| Liane | Same method with a 5 m threshold | Process every cell at every step |

The scenarios estimate computational loads without bounding wall-clock time. The valley-bottom area fraction is geometric and does not determine the processed cell count during floods. Check that masking preserves floodplain, storage and confluence areas, then measure its cost. The relative costs of the two floods reverse between the two scenarios. Output cost depends on saved frames and fields. Raw volume assumes 12 bytes per cell per frame for three `f32` fields, including the initial output. Flood cases save a frame every 15 minutes. The Reyran saves one every minute.

The estimator uses a CFL number of 0.5 and rounds the step count up to the next integer. For the Reyran, the effective wave speed is derived from the average time step and the source calculation’s CFL number. For Quimperlé and the Liane, assume 12.9 m/s and 10.2 m/s respectively, based on the sum of peak flow speed and gravity-wave speed. Test the effect of scheme, step and boundary conditions.

## Reyran preparation trials

The [D1 engine trial](../../validation/reports/gates/d1/evidence/site.md)
took 365 s for an hour on 960,000 prepared cells with 22 workers,
including minute-by-minute raw snapshots. This exceeds the provisional
three minutes per variant. Measure the smaller gorge configuration in
D2 and state the coverage loss. Neither prototype projections nor a
direct engine run measure the end-to-end Studio workflow.

At 1 m, the local check intersects the main BD TOPAGE centre line with A8 segments from BD TOPO. The two crossings are close to the same bridge, and their connection elevations are close to the upstream channel bed. The 1 m averaging and connectivity check suggest a possible route for flow. Check the deck, openings and the effect of the crossing on the D2 grid. [A8 diagnostic](../../validation/reports/gates/r0/reyran-a8.json).

The sea is initialized at 0 m NGF with a fictitious seabed at −1 m on missing tile 1004-6265. The initial seawater occupies the connected component below the sea level that touches this tile. The prototype uses walls to the north and west and free outflow to the east and south. Test a time-varying or prescribed-level coastal boundary. Relative to the reference case, one variant raises uniform Manning’s n from 0.035 to 0.045. Another lowers the cells along the BD TOPAGE centre line south of the dam by one metre, excluding the reservoir and initially inundated sea. The report compares maximum depths and arrival times at two probes, as well as newly wetted area. Repeat these sensitivity trials with a qualified channel bed and structures on the delivered grid. [Variant diagnostic](../../validation/reports/gates/r0/reyran-vallee-mer.json).

The report’s thresholds at 5 m resolution are connectivity diagnostics between two fixed seeds using four neighbours. The minimum elevation assigned to the centre line comes from a square window extending 100 m on either side. It may pick up the elevation of a meander, tributary or nearby branch. Before using these masks in simulations, evaluate the effect of grid resolution and grouping by hydraulic reach.

## Example ready to run

Start with the valley at 10 m, simulate one hour and compare the two roughness variants. Target three minutes of computation per variant and ten minutes for the full comparison workflow. Prototype timings include reading the case, computing and writing raw output. The report also gives the process’s peak memory. Measure setup, loading, display and comparison in D2 before confirming these targets. The valley at 5 m remains a candidate for the main study, with a target of twenty minutes. The full-grid scenario exceeds that target. Check again once the scheme and configuration are selected.

If the valley at 10 m exceeds its budget, consider the gorge at 5 m. This fallback uses a fictional reservoir at 85 m NGF on 240,000 cells for 30 simulated minutes. It has its own domain and reservoir. The target is one minute per variant and still needs verification on the delivered configuration. [Gorge fallback diagnostic](../../validation/reports/gates/r0/reyran-gorge-prototype.json).

## Reproducing the estimates

From the repository root, use the environment specified in `data/tools/requirements.txt`.

```bash
scripts/fetch_data.sh reyran-gorge reyran-vallee quimperle liane
scripts/fetch_data.sh --check reyran-gorge reyran-vallee quimperle liane
python data/tools/test_site_estimates.py
python data/tools/site_estimates.py validation/reports/gates/r0/sites-comparaison.json \
  --vertical-report validation/reports/gates/r0/sites-indicatif.json
```

The [indicative vertical-slice extract](../../validation/reports/gates/r0/sites-indicatif.json) gives measured throughput for three Xia `f64` runs on a performance core over the first 180 simulated seconds of the 5 m gorge case. Its average step and active fraction come from the full gorge run. Other workloads on the machine prevent treating these timings as qualified measurements. The comparison report uses the median throughput as a sensitivity case and keeps the original steps and grid fractions. Confirm extrapolated times with a complete calculation on the selected scheme and hardware.

The report retains the checksums of verified terrain, derived BD TOPAGE centre lines, the manifest, scripts and input diagnostics. When using a different measurement, give `--throughput` in processed cells per second and use `--basis` to identify its source and configuration. Keep the [dry downstream diagnostic](../../validation/reports/gates/r0/reyran-vallee-prototype.json) and the [first projection](../../validation/reports/gates/r0/sites.json) as records of the initial review.

The first projection used 74 million processed cells per second. The dry downstream diagnostic on a loaded machine implies 32.6 million, or around 2.3 times the runtime under the same assumptions. The revised report records the throughput used for its scenarios. A GPU projection requires a comparable measurement on the delivered configuration. The sensitivity to domain masking, output writes, terrain and machine load remains to be checked.

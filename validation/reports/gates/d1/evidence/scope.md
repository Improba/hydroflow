# Measurement scope and exclusions

D1 evidence review on 30 December 2026. Agents checked the locked
[protocol](../../../../../docs/science/protocol.md), the [R0 measurement
inventory](../../r0/measurements/README.md), the data workbooks and the
source publications. The [input checks](preflight.log) include the
workbook digests and offline replay. These checks do not validate a solver.

## Córdoba, steady and transient records

M01 uses the steady workbook. Its [frozen protocol](../../r0/cordoba-score/README.md)
defines an upstream water level check at 21 stations per experiment.
Each last station drives the outlet and is excluded from scoring. The
0.2 mm target is a strict comparison scale from an independent series
of steady instrument checks. It is not a total uncertainty bound for
a hydraulic jump. The eight trials do not test continuous front arrival,
roller dynamics, impact force or a field flood.

The unsteady workbook is a separate dataset from the same
[ROLLER v.2 deposit](https://doi.org/10.5281/zenodo.10581318).
Francisco Nicolás Cantero-Chinchilla and Óscar Castro-Orgaz released it
under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
The [observation replay](../../r0/transient-profiles/README.md)
selects four downstream probes and interpolates measured profiles
spatially at integer seconds. Each observation with positive depth
bounds arrival from above. A missing observation cannot prove dryness.
The last wet point does not locate the front. The maximum over these
snapshots may be below the true peak.

[Technical Validation in the source article](https://pmc.ncbi.nlm.nih.gov/articles/PMC10966036/)
describes direct gauge checks on steady flows. The cameras remained
in place during unsteady experiments. That continuity does not quantify
the timing of a fast front or establish accuracy on steep, moving
surfaces. Gate opening, alignment with the camera clock, the initial
pool, the fixed bed datum, the open outlet and the effects of censoring
need an independently justified protocol. None of the reviewed sources
provides a suitable uncertainty threshold or a matched published
inter-code spread for this transient comparison.

A further candidate is the [Zaragoza Kinect dataset](https://doi.org/10.5281/zenodo.10576147).
The [authors' study](https://doi.org/10.1016/j.advwatres.2018.08.013)
discusses sensor accuracy and solver agreement. A suitable uncertainty
for a specific held-out transient observation remains unverified. No
data from that candidate entered the verification suite.

Keep F-2D-008 open. Freeze the forcing, clock, masks, support, tolerances
and adverse controls before scoring any such measurement. The locked
analytical wet and dry releases are evidence about the numerical model
within their assumptions. They cannot replace an experimental verdict.

## Other open cases

- L05. The [sawtooth comparison](../../r0/steep-bed/README.md#l05-sawtooth-under-resolution)
  shows sensitivity to how the bed is sampled. A fine solution on the
  same continuous bed alone cannot fix the error ceiling. An independent
  comparison using the same periodic elevation offset is missing.
- L06. The [cutoff trial](../cutoff/README.md) includes perturbed settings,
  repeats and control faults. A matched independent solver and resolution
  of the difference from the earlier planar basin run remain open.
- M02 and M03. The [measurement audit](../../r0/measurements/README.md#m02-and-m03)
  records the available archives for Liège and VAMONOS. Data availability
  alone does not establish a matched geometry, boundary treatment and
  measurement threshold for either setup.
- M04. [Qualification of a comparison code](../../../../../docs/architecture/adr/0011-code-tiers-oracle.md)
  on its own example does not settle historical Malpasset terrain
  permissions. The present-day Reyran workload uses a fictional breach.
  It cannot validate the historical disaster.

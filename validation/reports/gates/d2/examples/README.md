# Two local studies through the Studio

The [worked examples](../../../../../docs/guides/examples/local-studies.md)
exercise the research model on invented conditions. The [software
profile at the measured revision](logiciel.md) ran on Linux with the release CLI, worker,
server and MCP host built at `d28d8d9bcc454e8ef62325825aba79928661b7ec`.
Its total time was 844.618 s. The [timing log](../../../measurements.jsonl)
also records these two journeys. This is scripted software evidence.
Blind usability trials are a separate requirement.

**Open performance finding.** Both prepared comparisons fit ten minutes.
The gorge exceeded its 60 s execution target for each variant. Keep the
Reyran as a reproducible public-data exercise. It does not qualify as
the fast fallback. Recheck both the [valley](../../d1/evidence/site.md)
and the gorge during scaling. The original 96 km² domain cannot currently
be launched under the 240,000-cell study limit. The reduced exercise
omits the lower valley and the coast. Its boundary assumptions materially
affect the results, as shown by the [six controls](sensitivity.md).

## Results

| Study | Updates | Studio launch to archive (s) | CLI replay (s) | Peak worker RSS (bytes) | Field files checked |
|---|---:|---:|---:|---:|---:|
| Bridge | 776 | 0.784 | 0.923 | 5,120,000 | 187 |
| Reduced incoming flow | 730 | 0.765 | 0.894 | 5,365,760 | 187 |
| Gorge | 30,383 | 61.453 | 69.750 | 100,900,864 | 97 |
| Higher friction | 29,956 | 62.704 | 73.234 | 101,015,552 | 97 |

The clock starts before the launch click and stops after the terminal
archive event. The comparison clock covers selecting runs, loading the
data and displaying the differences. Browser elapsed time includes
verification and screenshots. GNU time measures maximum worker RSS
on the CLI replay, excluding the browser and server. Local storage,
CPU availability and thermal conditions can affect timings.

- **Bridge** took 16.572 s in the browser, including 1.134 s for comparison.
  Both CLI launches ran in a local container with its network disabled.
  The changed physical input was the west discharge series alone.
  At Bridge, the recorded maxima were 1.37 and 1.23 m, both at 204 s.
- **Gorge** took 5.037 s for external input preparation and 164.324 s
  in the browser, including 4.000 s for comparison. The input generator
  used the six registered IGN tiles from the local cache. The changed
  physical input was Manning roughness alone. Upper gorge peaked at 27.96
  and 27.71 m at 120 s. Earlier browser timings of 67.641 and 69.353 s
  also missed the target. Standalone control runs under a minute do not
  override either browser measurement.
- **Estimates** for steps, runtime and field storage covered these four
  observations. The estimated memory range missed all four. The bridge
  used less than the low scenario. The gorge used about 20% more than
  the high scenario. These estimates are not upper bounds. See the
  [estimation contract](../../../../../docs/contracts/study-estimate.md).

## What was checked

The [integration test](../../../../../crates/hydroflow-server/tests/example_parity.py)
replays each exact request in a separate store and checks the resolved
study and manifest. Only the run ID and timestamps can differ. The
originals also run through the MCP plan and execution steps. The
[bridge](bridge-replay.json) and [gorge](gorge-replay.json) records include
field hashes, quality report hashes, timings, estimates and receipts.
The measured controls independently match the two gorge inventories,
diagnostics and Upper gorge samples.

The [browser journeys](../../../../../scripts/software/studio/example-evidence.mjs)
use the offline Plan fallback and block external requests. The [bridge
display](bridge-display.json) has 37 screenshots by digest. The [gorge
display](gorge-display.json) has 38. Both contain zero uncaught errors,
console messages and external requests. The production Studio suite
also passed with WebGL enabled and disabled. The two example timings
above cover the canvas journeys only.

The [reading checks](../../../../../scripts/software/studio/example-readings.mjs)
decode stored fields independently and check visible depth, speed, wet
extent and peak-depth colours including dry cells. There were 624 pixel
checks across both bridge archives and 773 across the gorge pair.
Each run includes an exact reading and a formatted reading at the
probe, a quality report and input and result disclosures. The comparison
checks signed differences, the two peak times, each run's own warning
types and times and the selected cell. An exclusion is never a zero.

## Review and limitations

Two independent screen reviews followed the engineer and newcomer
roles. The first reviews found that comparison cards hid warnings and
that successful input checks could be mistaken for scientific approval.
The revised views include warning counts, explanations, diagnostic
links and backflow volume. The follow-up images addressed the main
interpretation issues. Remaining limitations include crowded precision,
a sign-only difference palette, a clipped diagnostic explanation in one
capture and a raw validation report. See the [engineer](engineer.md)
and [newcomer](newcomer.md) notes. These are image reviews only.

Independent verification also caught an exercise-specific answer hint,
an insufficient input identity check, a free-outflow label rendered as
zero and tests that could accept switched warning lists. The fixes apply
the same depth presentation to all eligible studies, verify the prepared
file digests, inspect every boundary row and compare the two warning lists
individually. Two early integrated checks failed on outdated selectors
for file opening and precise readings. The corrected checks exercise the
general picker and explicitly open the saved precision details.

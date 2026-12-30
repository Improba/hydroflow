# Coastal Reyran workload

Agents measured the D1 engine with a fictional instantaneous release
on present-day terrain. [Raw timing, hashes and settings](reyran.json)
come from a clean release build of `c8792a15cf409c11b4b02f973a536a8716375a46`.
The machine was an Intel Core Ultra 7 155H with 22 logical workers.
Agents checked for idle CPU capacity in the three seconds before launch.
This single run sizes the next study. It establishes neither a repeatable
speed guarantee nor accuracy against a field event.

## Prepared input

The [R0 diagnostic](../../r0/reyran-vallee-mer.json) pins five files.
The 600 by 1600 grid covers 96 km² at 10 m. The [site assumptions](../../../../../docs/data/sites.md)
include a surveyed surface that can hide channel depth and uncertain
bridge openings at the A8. The sea starts at 0 m NGF on connected
low cells, with an assumed bed at -1 m for the missing coastal tile.
Use walls on the west and north and free outflow on the east and south.
Check backflow and alternatives before interpreting the coast.
The baseline uses the unchanged reference terrain, Manning coefficient
0.035, CFL 0.5 and a dry cutoff of 1 micrometre. Terrain credit goes to
IGN, LiDAR HD, Open Licence 2.0. No historical terrain is used.

## Observations

| Quantity | Full calculation |
|---|---:|
| Simulated time | 3600 s |
| Integration time including observations | 365.146 s |
| Accepted steps | 35,247 |
| Minimum, median and maximum step | 0.002902, 0.095853 and 0.144639 s |
| Cell updates | 33,837,120,000 |
| Million cell updates per second | 92.67 |
| Million cell updates per second per requested worker | 4.21 |
| Maximum process RSS | 206,684,160 bytes, 215.3 bytes per cell |
| Raw archive | 61 snapshots, 1,405,440,000 bytes |
| Time inside writes | 1.320 s, 0.36% of integration |
| Observer including writes | 1.822 s |

The observer sent all three binary64 fields to a regular file each
minute, including the initial state. The write timing ends at operating
system acceptance. It excludes a durability barrier. The CLI study
limits do not apply to this direct engine example. The example excludes
product diagnostics, Zarr storage, study preparation and the Studio.

Two additional processes cover only the first 120 s. Keeping the same
minute boundaries reproduced all 1,658 clock samples and every field
byte at 120 s with output disabled. Removing the intermediate stop left
the same number of updates but changed the time sequence and final
field digest. The minimum step fell from 0.016071 to 0.004116 s.
Both short controls ran slower than the corresponding prefix of the
full run. Their time difference cannot isolate the cost of writing.

## D2 implications

The engine alone exceeded the provisional 180 s per variant. Omitting
the measured writes would leave more than 360 s of work. Do not promise
two runs and inspection within ten minutes. Measure the complete
workflow and the [smaller gorge option](../../../../../docs/architecture/adr/0012-demonstrator.md)
before selecting the demonstration. The latter omits downstream coverage
and has its own reservoir. Include uncertainty in the bed, roughness,
crossings and sea boundary when designing the comparison.

To repeat, use the five verified local inputs in `REYRAN_REF` and a
clean checkout at the measured revision. The script removes its temporary
archives after checking the controls.

```sh
cargo build --frozen --release -p hydroflow-app --example measure_site
python3 -B scripts/measure_site.py --target-dir target --input "$REYRAN_REF" --threads 22
```

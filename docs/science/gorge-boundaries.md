# Boundary preflight for the fictional gorge exercise

This is a technical prerequisite for F-2D-002 on the
[demonstrator](../architecture/adr/0012-demonstrator.md). It does not qualify
arrival times, reconstruct the historical dam break or alter the equations.

## Problem and proposed representation

The fictional reservoir reaches the western boundary. The registered
[river axis](../../data/observations/river-axes/axes.geojson) crosses that
same boundary downstream, between (1003000, 6273219) and (1002996, 6273212)
in Lambert-93. A continuous western wall blocks the channel. A continuous
free outlet also opens the reservoir upstream of the fictional breach.

The [R0 prototype](../../validation/reports/gates/r0/reyran-gorge-prototype.json)
omitted 130 upstream cells. The planned exercise keeps the measured terrain
intact, including those cells. On the 400 by 600 grid, assign a mirror wall
to the northernmost 130 western faces above northing 6275350 m, and free
outflow to the southern 470 western faces. Keep the north wall and free
east and south outlets. The wall is one cell farther west in this exercise.
Recompute the connected initial footprint and volume at 85 m NGF. Do not
copy the prototype inventory or claim identical initial conditions.

## Checks specified before running

- Reuse the existing mirror and free-outflow flux paths. Laterally varying
  inlet data, signal interpolation along a side and general mixed boundary
  laws are outside this change.
- Check all sides, segment order, row orientation, corners and a single-face
  opening. Reject gaps, overlaps, empty segments and unsupported mixes.
- Check the signed balance on a uniform one-step state against the expected
  open length. Compare equivalent full edges, still water, dry states and
  threaded execution. Retain the existing scientific smoke tests.
- Review independently before merging. Check the synthetic exercise separately
  from the site trial. A correct boundary implementation cannot determine
  whether a chosen truncation is appropriate for the real terrain.
- For the site trial, test an all-wall and an all-open western edge separately,
  record backflow, and keep the A8 crossing and lowered-bed controls separate
  from the two roughness variants. The coast lies outside this grid.

## Verification

The [independent calculation and replay](../../validation/reports/gates/d2/outlet/README.md)
check individual boundary faces and unchanged D1 regression cases.
The site trial remains separate.

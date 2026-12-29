# Studio mockups

Open [the nine-screen layout](index.html) locally in a browser with JavaScript enabled.
No server, installation, download or calculation is required. Choose a screen from the
study menu, then inspect one of its six states. Actions link stages without modifying a study.

The layout follows the [reference journeys](../journeys.md) and [interface principles](../principles.md).
The fictional example shows a bridge series and describes the map and diagnostics.
The [third review](../../../validation/reports/gates/r0/usage/README.md) flagged the bridge reading.
The [targeted correction](../../../validation/reports/gates/r0/probe-review/README.md) marks its applicability as unverified.
The [product plan](../../plans/archive/r0-produit.md) describes the detailed mockups, review and real field trial.

The [interactive Reyran field](field/README.md) adds the local R-D3 trial. Its loopback
server opens the real terrain extract and recorded 2D results together with synchronized
uPlot charts.

## Instrument and Relief

Instrument provides a stable study menu, readings and diagnostics. Relief adds a terrain
view of the same 2D calculation. Results, comparison and the lightweight screen let the
reader switch manually between Plan and Relief. Plan opens first on a fresh page.
The view choice persists where the browser allows session storage. The calculation
and its limits remain the same. The separate local 3D scene represents a different study.

## References

The documentation checker in [check_docs.py](../../../scripts/check_docs.py) reads two
`meta` entries in every HTML header. The existing keys remain stable across languages.

- `hydroflow:lignes` lists [catalogue](../../PRODUCT.md) identifiers separated by spaces.
- `hydroflow:parcours` lists steps, for example `P1 step 5, P2 step 9`.

A mockup may explore a feature under consideration. Its status stays in the catalogue.

## Fictional bridge readings

The [bridge series](bridge.csv) contains all 181 one-minute samples from probe P1 in
the original Instrument and Relief design kit for each Arvenne scenario. The graph
and peak labels use the stored samples. The readings are unverified because no
exclusion mask accompanies either run. The Variants page withholds the bridge
difference. Its separate synthetic mask check lets you test a point inside,
outside and on the edge of a unitless square, or without a mask. Only a pair
outside the mask passes this one check. The edge is treated as excluded.
The two scenarios change both reservoir elevation and inflow. They are separate
from the future D2 usability fixture, which changes only the inflow, and from the
[Reyran field trial](field/README.md). No sample is an engineering result.

# Steady strip comparison

Before running the revised A08 or TELEMAC transfers, keep the historical oracle
limits as ceilings. Use 1.5 times the larger of the two measured errors rounded
up to two significant digits, capped by the historical candidate. Keep one cell
for jump position. Report external exceedances individually. A failing
degraded oracle run is required for every limit. Preserve the A08 failure
under the original startup and use the analytic steady branch for a maintenance
test to keep the inlet in the supported regime. The old case is at ea443cdd.

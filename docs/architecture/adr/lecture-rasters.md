# Reading IGN rasters in Rust

E2 accepted for O5. GPT-6.2 Sol approved the figures and controls in a focused review.
No second provider was available.

**Question.** Can we read the Reyran tiles and extracts without a native library?
The [measurements](../../../validation/reports/gates/r0/e2-rasters.json) compare values
with GDAL 3.13.4 in a pinned image. All three readers matched on the extract and the 50 cm tile.

| Reader | Exact matches | Incorrect reads | Rejections |
|---|---:|---:|---:|
| tiff 0.11.3 | 33 | 0 | 6 |
| geotiff-reader 0.12.0 | 37 | 1 | 1 |
| wbgeotiff 0.1.2 | 14 | 18 | 7 |

Counts exclude the deliberately altered value. Metadata was assessed separately.
On sparse tiles, the second reader changed more than 16 million values.

**Proposal.** Use tiff for the tested profiles. Check GeoKeys, pixel corner or center
registration, units and the missing-value marker separately. Reject ambiguous inputs.
The compound CRS 5698 did not round-trip exactly. A horizontal code cannot establish
the vertical reference. Keep an input fingerprint and a terrain comparison test.
The musl binary builds successfully.

**Limits.** The tested configuration rejects LERC, LZMA and Zstandard. Read throughput
remains unknown. Revisit if an essential source fails. The fallback is a native conversion
step isolated from the solver and routine CI.

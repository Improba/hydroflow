# Storing and exchanging fields

E3 accepted for O5. GPT-6.2 Sol approved the figures and controls in a focused review.
No second provider was available.

**Question.** Can engineers read a field written in Rust with their existing tools?
The [report](../../../validation/reports/gates/r0/e3-archive.json) compares fingerprints
for three components at 61 output times on the Reyran. The hypothetical simulation
serves only as an exchange dataset.

**Findings.** With plain Zarr v3 chunks, both gzip and Zstandard preserved all 183 fields
in xarray, QGIS, GDAL and Chrome. The altered control preserved 182.
A missing chunk can silently produce a fill value. QGIS rejected the tested shards
and byte shuffling before gzip. The NetCDF control passed in xarray.
QGIS matched 0 of 183 NetCDF fields. The fixture omitted NoData metadata and 130 missing cells read as zero. A corrected fixture remains untested.

**Proposal.** Keep Zarr v3 with one array per variable and plain chunks without rounding.
Record axes, row order, missing values and the coordinate reference system. Check chunk
presence and fingerprints against an external inventory before reading. Start with gzip
without sharding. Compare a restricted Rust implementation with zarrs before choosing a library.

**Cost.** In the static musl test, the restricted prototype built in 99 s with no C sources.
With filesystem, gzip, sharding and crc32c, zarrs took 333 s and used 15 C files.
The default build failed. These isolated timings depend on cache state.
The restricted static binary reproduced the reference Zstandard archive byte for byte.

**Revisit** if probe access time, recovery after interruption or file counts become limiting.
The current benchmark cannot rank codecs by throughput or size.

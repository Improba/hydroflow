# Slurm batch snapshots

The test starts with the [A03-derived campaign fixture](../campaign/README.md)
and gives the baseline two threads and a 50,000 ms runtime limit. The rougher
study uses three threads and a 60,001 ms limit. The array cap is one, and the
largest task requires three CPUs. Slurm's time limit is three minutes after
rounding the largest study limit up and reserving one minute for publication.

`array.sh` fixes the expected script bytes. In `tasks.json`, the test fills
three digest placeholders from the exact campaign and resolved study bytes
with Python's standard-library SHA-256. This checks the binding independently
and accommodates last-bit differences when sampling the A03 formulas across
platforms. The rest of the mapping is fixed. The same test independently checks
every inventory entry, runs the relocated script through `sh` and compares its
verified archives with standalone runs. Python 3 and the companion
`hydroflow-runner` are required. No Slurm commands run during the test.

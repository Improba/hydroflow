# Public bridge fixture controls

These synthetic records exercise selected rules from the
[Studio mission protocol](../../../../usage/README.md#bridge-fixture-preflight).
The small JSON layout represents preflight observations. D2 will map its versioned
study and archive records to the observations and verify their provenance and integrity.
The fixture uses invented input labels, depths and rectangular masks in a synthetic
grid. Each mask belongs to one run and represents coverage over the full period.

From the repository root, run:

```bash
python3 validation/reports/gates/r0/fixture-controls/check.py
```

[Fixtures and expected outcomes](fixtures.json) contain one admissible pair and
invalid variants that replace one field at a time. In the admissible pair, the
stored peaks are 1.235 m and 1.224 m. They round to 1.24 m and 1.22 m, and their
signed raw difference of -0.011 m rounds to -0.01 m. The rounded peaks would
instead give -0.02 m if subtracted. One run has a mask with a verified coverage
area and an empty exclusion set. Missing coverage, an inside probe and a boundary
probe each block the comparison. The other cases check run identity binding,
probe compatibility, series coverage, attribution and the unique winner.

The replay checks fixture logic only. D2 still needs independent preflight of
actual archives and masks, and a separate refusal witness in the interface.

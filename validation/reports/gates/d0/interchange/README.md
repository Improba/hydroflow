# Synthetic field exchange

The [D0 archive trial](../../../../../docs/plans/archive/d0.md#4-inputs-from-r0)
uses 400 columns, 600 rows, two times and three synthetic components.
The storage example writes exactly representable fractions with distinct
offsets for every variable and time. Its manifest uses fixture provenance.
It checks each value through the archive reader after publication.

A standalone program linked only to zarrs 0.23.15 with the filesystem and
gzip features reads every value and checks its bits against a separate
calculation. It rewrites the arrays, reads them again and verifies the
bits. The rewrite compares the array layout and values only. It omits
HydroFlow's domain attributes and run inventory.

A final [measurement](measure.py) checks dimensions, codecs and shape, and
hashes the decoded bytes in signal, east, north order and increasing time.
See [results](results.json) for the comparison. Sizes cover chunk payloads
only. These data cannot predict compression ratios for hydraulic fields.

In the negative control the independent reader returned 240,000 NaNs when
the first signal chunk was withheld. The program restores the chunk before
measurement. The [archive tests](../../../../../crates/hydroflow-store/tests/archive.rs)
require a missing chunk or changed byte to fail verification. A separate
field test removes a chunk even from the inventory and checks the expected
layout. Applications should verify the run before displaying any result.

## Reproduce from the repository root

Use a fresh trial directory. The pinned standalone dependencies are for
local verification only. The first run may need registry access.

```sh
set -eu
d=validation/reports/gates/d0/interchange
mkdir -p .work
trial=$(mktemp -d .work/field.XXXXXX)
mkdir -p "$trial/src"
cp "$d/trial.toml" "$trial/Cargo.toml"
cp "$d/trial.lock" "$trial/Cargo.lock"
cp "$d/readback.rs" "$trial/src/main.rs"
cargo test --locked --profile ci -p hydroflow-store
cargo run --locked --profile ci -p hydroflow-store --example field_trial -- "$trial/runs"
fields="$trial/runs/dummy-run-01/fields"
cargo run --locked --manifest-path "$trial/Cargo.toml" -- "$fields" "$trial/rewritten" > "$trial/readback.txt"
diff -u "$d/readback.txt" "$trial/readback.txt"
python3 "$d/measure.py" "$fields" "$trial/rewritten" > "$trial/results.json"
diff -u "$d/results.json" "$trial/results.json"
```

Keep the restricted writer for the [E3 layout](../../../../../docs/architecture/adr/format-champs.md).
It enforces a single supported layout with no native compression library.
The separate reader checks interoperability without putting a second
implementation into production or the pull request build.

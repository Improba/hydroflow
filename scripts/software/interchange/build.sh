#!/usr/bin/env bash
# Reuse the reviewed D0 reader lock in a standalone local verification crate.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
reader=.work/zarr-reader
lock=validation/reports/gates/d0/interchange
mkdir -p "$reader/src"
cp "$lock/trial.toml" "$reader/Cargo.toml"
cp "$lock/trial.lock" "$reader/Cargo.lock"
cp scripts/software/interchange/read_fields.rs "$reader/src/main.rs"
CARGO_TARGET_DIR="$PWD/$reader/target" cargo build --frozen --manifest-path "$reader/Cargo.toml"

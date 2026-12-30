#!/usr/bin/env bash
# Build the unsigned, headless Ubuntu AppDir from the locked CPU workspace.
set -euo pipefail

if [[ $# != 1 || ! $1 =~ ^[a-zA-Z0-9][a-zA-Z0-9_-]*$ ]]; then
    echo "Usage: $0 RUN_LABEL" >&2
    exit 2
fi
cd "$(git rev-parse --show-toplevel)"
. /etc/os-release
if [[ $ID != ubuntu || $VERSION_ID != 24.04 || $(uname -m) != x86_64 ]]; then
    echo "The Linux packaging trial requires Ubuntu 24.04 x86-64." >&2
    exit 1
fi
if [[ -n $(git status --porcelain --untracked-files=no) ]]; then
    echo "Commit the tracked source changes before building the trial." >&2
    exit 1
fi

export TZ=UTC LC_ALL=C CARGO_NET_OFFLINE=true CARGO_INCREMENTAL=0
export SOURCE_DATE_EPOCH
SOURCE_DATE_EPOCH=$(git show -s --format=%ct HEAD)
target=x86_64-unknown-linux-gnu
[[ $(rustc --version) == 'rustc 1.93.1 '* ]]
rustup target list --installed | grep -Fx "$target"

work="$PWD/.work/packaging/$1"
mkdir -p .work/packaging
mkdir "$work"
app="$work/HydroFlow.AppDir"
export CARGO_TARGET_DIR="$work/target"
export RUSTFLAGS="--remap-path-prefix=$PWD=/hydroflow"
mkdir -p "$app/usr/bin"

{
    git rev-parse HEAD
    printf 'profile=release\ntarget=%s\nsource_date_epoch=%s\n' "$target" "$SOURCE_DATE_EPOCH"
    uname -smr
    cat /etc/os-release
    dpkg-query -W ubuntu-desktop ubuntu-desktop-minimal libc6 gcc binutils squashfs-tools || :
    cargo --version
    rustc -Vv
    cc --version
    sha256sum rust-toolchain.toml Cargo.lock front/package-lock.json
} > "$work/build-inputs.txt"

cargo build --frozen --release --target "$target" \
    -p hydroflow-app -p hydroflow-cli -p hydroflow-server -p hydroflow-mcp --bins
for executable in hydroflow hydroflow-server hydroflow-runner hydroflow-mcp; do
    binary="$app/usr/bin/$executable"
    install -m 755 "$CARGO_TARGET_DIR/$target/release/$executable" "$binary"
    file "$binary"
    readelf -h -l -d "$binary"
done > "$work/native-dependencies.txt"
install -m 755 scripts/software/packaging/AppRun "$app/AppRun"
(
    cd "$app"
    sha256sum AppRun usr/bin/hydroflow usr/bin/hydroflow-server usr/bin/hydroflow-runner usr/bin/hydroflow-mcp
) | tee "$work/payload.sha256"
printf 'Staged headless AppDir at %s\n' "$app"

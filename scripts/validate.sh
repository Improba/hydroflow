#!/usr/bin/env bash
# Common entry point for scientific checks and local software verification.
set -euo pipefail
unset CDPATH

usage() {
    cat <<'EOF'
usage :
  scripts/validate.sh --build-inputs-sha256
  scripts/validate.sh --list
  scripts/validate.sh <scientific profile> [--list | --case <id>]
  scripts/validate.sh logiciel [--list]
  scripts/validate.sh usage --help

Scientific profiles are smoke, rapide, standard, etendu and campagne.
Local software verification requires Docker. See validation/reports/logiciel.md.
EOF
}

fail() {
    echo "validate.sh : $1" >&2
    usage >&2
    exit 2
}

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." > /dev/null && pwd -P)"
cd -- "$root"

if [[ "${1:-}" == usage ]]; then
    shift
    exec node validation/usage/runner/main.mjs "$@"
fi

source_digest() {
    python3 - <<'PYTHON'
import hashlib
from pathlib import Path

paths = [Path("Cargo.toml"), Path("Cargo.lock"), Path("xtask/Cargo.toml")]
paths += Path("xtask/src").rglob("*.rs")
paths.append(Path("scripts/cordoba.py"))
model = Path("crates/hydroflow-model")
paths.append(model / "Cargo.toml")
paths += (model / "src").rglob("*.rs")
# Also cover the setup tables compiled into the basin adapter.
paths += Path("validation/cases").glob("*/case.toml")
paths += [p for p in (Path("rust-toolchain.toml"), Path("xtask/build.rs")) if p.is_file()]
digest = hashlib.sha256()
for path in sorted(paths):
    digest.update(str(path).encode() + b"\0")
    digest.update(hashlib.sha256(path.read_bytes()).digest())
print(digest.hexdigest())
PYTHON
}

if [[ $# == 1 && $1 == --build-inputs-sha256 ]]; then
    source_digest
    exit 0
fi

profile=""
case_id=""
list=0
while [ "$#" -gt 0 ]; do
    case "$1" in
        --list)
            [ "$list" -eq 0 ] || fail "--list donné deux fois"
            list=1
            ;;
        --case)
            [ -z "$case_id" ] || fail "--case donné deux fois"
            [ "$#" -ge 2 ] || fail "--case attend un identifiant de cas"
            [ -n "$2" ] || fail "--case attend un identifiant non vide"
            case_id="$2"
            shift
            ;;
        -h | --help)
            usage
            exit 0
            ;;
        -*) fail "option inconnue : $1" ;;
        *)
            [ -n "$1" ] || fail "profil vide"
            [ -z "$profile" ] || fail "un seul profil à la fois"
            profile="$1"
            ;;
    esac
    shift
done

[ "$list" -eq 1 ] || [ -n "$profile" ] || fail "donnez un profil ou --list"
[ "$list" -eq 0 ] || [ -z "$case_id" ] || fail "--case ne se combine pas avec --list"

export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"
cargo_profile="${CARGO_PROFILE:-release}"
case "$cargo_profile" in
    dev | test) target_profile=debug ;;
    bench) target_profile=release ;;
    *) target_profile="$cargo_profile" ;;
esac
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-"$root/target"}"
case "$CARGO_TARGET_DIR" in
    /*) target_dir="$CARGO_TARGET_DIR" ;;
    *) target_dir="$root/$CARGO_TARGET_DIR" ;;
esac
xtask="$target_dir/$target_profile/xtask"
cli="$target_dir/$target_profile/hydroflow"
worker="$target_dir/$target_profile/hydroflow-runner"
cargo_bin="$(command -v cargo || true)"
if [ -z "$cargo_bin" ] && [ -n "${HOME:-}" ] && [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
    cargo_bin="$HOME/.cargo/bin/cargo"
fi
if [[ "$profile" == logiciel ]]; then
    [[ -z "$case_id" ]] || fail "the software profile does not accept --case"
    if (( list )); then
        printf '%s\n' cleanup-git cleanup-docker-lot cleanup-docker-phase cli-http-parity archive-replay \
            hydraulic-parity model-discovery studio-browser slurm-workflow campaign-parity study-interchange \
            bridge-replay gorge-replay cuda-execution-opt-in
        exit 0
    fi
    exec python3 -B scripts/software/profile.py
fi

unset HYDROFLOW_XTASK_VALIDATED_INPUTS_SHA256
if [ -n "$cargo_bin" ]; then
    command -v python3 >/dev/null || fail "python3 introuvable : calcul de l'empreinte des sources impossible"
    expected="$(source_digest)"
    packages=(-p xtask)
    if [ "$list" -eq 0 ]; then
        packages+=(-p hydroflow-cli -p hydroflow-app)
        if [[ $cargo_profile == ci ]]; then
            packages=(--workspace --bins)
        fi
    fi
    HYDROFLOW_XTASK_BUILD_INPUTS_SHA256="$expected" \
        "$cargo_bin" build --quiet --profile "$cargo_profile" --locked "${packages[@]}"
    if [[ "$("$xtask" --build-inputs-sha256)" != "$expected" || "$(source_digest)" != "$expected" ]]; then
        fail "le binaire xtask ne correspond pas au contenu des sources"
    fi
    export HYDROFLOW_XTASK_VALIDATED_INPUTS_SHA256="$expected"
    if [ "$list" -eq 0 ] && [[ ! -x "$cli" || ! -x "$worker" ]]; then
        fail "the scientific run needs the CLI and its companion worker in $target_dir/$target_profile"
    fi
elif [ -x "$xtask" ]; then
    echo "validate.sh : cargo introuvable, binaire non reconstruit, à ne pas employer pour une" \
        "preuve de porte" >&2
else
    echo "validate.sh : cargo introuvable et $xtask absent ; installez Rust" \
        "avec rustup ou ajoutez cargo au PATH, puis relancez" >&2
    exit 2
fi

if [ "$list" -eq 1 ]; then
    if [ -n "$profile" ]; then
        exec "$xtask" list --profile "$profile"
    fi
    exec "$xtask" list
fi
args=(run "$profile")
if [ -n "$case_id" ]; then args+=(--case "$case_id"); fi
if [[ -x "$cli" && -x "$worker" ]]; then args+=(--cli "$cli"); fi
# Keep the adverse build out of the scientific report and out of smoke CI.
if [[ "$profile" == rapide && ( -z "$case_id" || "$case_id" == l08-identite-fils ) ]]; then
    python3 -B scripts/check_reduction.py "$cli" "$cargo_profile"
fi
exec "$xtask" "${args[@]}"

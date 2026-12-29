#!/usr/bin/env bash
# Seul point d'entrée des profils de validation (lot R-B1).
#
# Sans moteur, chaque cas prêt est rapporté au verdict waiting-engine et chaque brouillon au
# verdict draft-not-counted. Avec cargo, les sources sont identifiées par leur contenu.
# Le build est hors réseau par défaut (CARGO_NET_OFFLINE=true, surchargeable).
# Sans cargo, le binaire existant sert, avec un avertissement.
set -euo pipefail
unset CDPATH

usage() {
    cat <<'EOF'
usage :
  scripts/validate.sh --list                  liste tous les cas
  scripts/validate.sh <profil> --list         liste les cas qui tournent dans ce profil
  scripts/validate.sh <profil> [--case <id>]  contrôle les cas, puis écrit le rapport
profils : smoke, rapide, standard, etendu, campagne
rapports : validation/reports/<profil>.json, ou validation/reports/partial/ avec --case
EOF
}

fail() {
    echo "validate.sh : $1" >&2
    usage >&2
    exit 2
}

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." > /dev/null && pwd -P)"
cd -- "$root"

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
cargo_bin="$(command -v cargo || true)"
if [ -z "$cargo_bin" ] && [ -n "${HOME:-}" ] && [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
    cargo_bin="$HOME/.cargo/bin/cargo"
fi
source_digest() {
    python3 - <<'PYTHON'
import hashlib
from pathlib import Path

paths = [Path("Cargo.toml"), Path("Cargo.lock"), Path("xtask/Cargo.toml")]
paths += Path("xtask/src").rglob("*.rs")
paths += [p for p in (Path("rust-toolchain.toml"), Path("xtask/build.rs")) if p.is_file()]
digest = hashlib.sha256()
for path in sorted(paths):
    digest.update(str(path).encode() + b"\0")
    digest.update(hashlib.sha256(path.read_bytes()).digest())
print(digest.hexdigest())
PYTHON
}

unset HYDROFLOW_XTASK_VALIDATED_INPUTS_SHA256
if [ -n "$cargo_bin" ]; then
    command -v python3 >/dev/null || fail "python3 introuvable : calcul de l'empreinte des sources impossible"
    expected="$(source_digest)"
    HYDROFLOW_XTASK_BUILD_INPUTS_SHA256="$expected" \
        "$cargo_bin" build --quiet --profile "$cargo_profile" --locked -p xtask
    if [[ "$("$xtask" --build-inputs-sha256)" != "$expected" || "$(source_digest)" != "$expected" ]]; then
        fail "le binaire xtask ne correspond pas au contenu des sources"
    fi
    export HYDROFLOW_XTASK_VALIDATED_INPUTS_SHA256="$expected"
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
if [ -n "$case_id" ]; then
    exec "$xtask" run "$profile" --case "$case_id"
fi
exec "$xtask" run "$profile"

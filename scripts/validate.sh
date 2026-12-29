#!/usr/bin/env bash
# Seul point d'entrée des profils de validation (lot R-B1).
#
# Sans moteur, chaque cas prêt est rapporté au verdict waiting-engine et chaque brouillon au
# verdict draft-not-counted. Quand cargo est disponible, l'exécutable xtask est toujours
# reconstruit par cargo, qui décide de ce qui a changé, hors réseau par défaut
# (CARGO_NET_OFFLINE=true, surchargeable). Sans cargo, le binaire existant sert, avec un
# avertissement : il ne doit pas servir de preuve de porte.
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
xtask="$root/xtask/target/release/xtask"
cargo_bin="$(command -v cargo || true)"
if [ -z "$cargo_bin" ] && [ -n "${HOME:-}" ] && [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
    cargo_bin="$HOME/.cargo/bin/cargo"
fi
if [ -n "$cargo_bin" ]; then
    CARGO_TARGET_DIR="$root/xtask/target" "$cargo_bin" build --quiet --release --locked \
        --manifest-path xtask/Cargo.toml
elif [ -x "$xtask" ]; then
    echo "validate.sh : cargo introuvable, binaire non reconstruit, à ne pas employer pour une" \
        "preuve de porte" >&2
else
    echo "validate.sh : cargo introuvable et xtask/target/release/xtask absent ; installez Rust" \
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

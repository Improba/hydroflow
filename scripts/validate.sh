#!/usr/bin/env bash
# Seul point d'entrée des profils de validation (lot R-B1).
#
#   scripts/validate.sh --list                  liste tous les cas
#   scripts/validate.sh <profil> --list         liste les cas qui tournent dans ce profil
#   scripts/validate.sh <profil> [--case <id>]  contrôle les cas puis écrit validation/reports/<profil>.json
#
# Profils : smoke, rapide, standard, etendu, campagne. Sans moteur, chaque cas est rapporté
# au verdict waiting-engine. L'exécutable xtask est construit en mode optimisé si besoin,
# sans réseau quand ses dépendances sont déjà dans le cache de cargo.
set -euo pipefail

usage() {
    sed -n '4,6p' "$0" | sed 's/^# \{0,1\}//' >&2
    exit 2
}

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

profile=""
case_id=""
list=0
while [ "$#" -gt 0 ]; do
    case "$1" in
        --list) list=1 ;;
        --case)
            [ "$#" -ge 2 ] || { echo "validate.sh : --case attend un identifiant de cas" >&2; usage; }
            case_id="$2"
            shift
            ;;
        -h | --help) usage ;;
        -*) echo "validate.sh : option inconnue : $1" >&2; usage ;;
        *)
            [ -z "$profile" ] || { echo "validate.sh : un seul profil à la fois" >&2; usage; }
            profile="$1"
            ;;
    esac
    shift
done

if [ "$list" -eq 0 ] && [ -z "$profile" ]; then
    echo "validate.sh : donnez un profil ou --list" >&2
    usage
fi
if [ "$list" -eq 1 ] && [ -n "$case_id" ]; then
    echo "validate.sh : --case ne se combine pas avec --list" >&2
    usage
fi

if ! command -v cargo > /dev/null 2>&1 && [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
fi
export CARGO_TARGET_DIR="$root/xtask/target"
cargo build --quiet --release --locked --manifest-path xtask/Cargo.toml
xtask="$CARGO_TARGET_DIR/release/xtask"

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

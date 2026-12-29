#!/usr/bin/env bash
# Récupère les données publiques inscrites au manifeste et vérifie leur empreinte.
# Usage : scripts/fetch_data.sh [jeu ...] [--check | --lint | --list] [--manifest F] [--cache D]
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
exec python3 -B "$here/fetch_data.py" "$@"

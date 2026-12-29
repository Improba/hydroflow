#!/usr/bin/env bash
# Lancer depuis la racine du dépôt. Ne jamais écraser une preuve conservée.
set -euo pipefail
case "${1:-}" in N1|N2|N3) ;; *) echo "Niveau attendu : N1, N2 ou N3" >&2; exit 2 ;; esac
image=sha256:8ff78d2aebee4ca38c915ca340219b9cd374bff341b1b5638acd812d481efcd7
root=$(cd "$(dirname "$0")" && pwd)
mkdir -p .work
out=$(mktemp -d "$PWD/.work/telemac-$1-XXXXXX")
echo "Sorties dans .work/${out##*/}"
docker run --rm --pull=never --network none --label project=hydroflow --label lot=R-B3 \
    --user "$(id -u):$(id -g)" --tmpfs /tmp:exec,size=4g -e OPENBLAS_NUM_THREADS=1 \
    -e OMP_NUM_THREADS=1 -v "$root:/checks:ro" -v "$out:/results" "$image" \
    nice -n 15 python3 -B /checks/qualify.py "$1" "$image"

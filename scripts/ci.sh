#!/usr/bin/env bash
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
export PYTHONDONTWRITEBYTECODE=1

# Les budgets cumulés laissent une marge pour le démarrage du job.
# Sur un poste chargé par d'autres sessions, CI_BUDGET_FACTOR (2 à 9) les multiplie.
# GitHub garde toujours les budgets de référence.
factor=${CI_BUDGET_FACTOR-1}
if [[ ! $factor =~ ^[1-9]$ || ( ${GITHUB_ACTIONS:-} == true && $factor != 1 ) ]]; then
    echo "CI_BUDGET_FACTOR : entier de 1 à 9, et 1 sur GitHub" >&2
    exit 2
fi
results=()
status=0
run_step() {
    # Le séparateur décimal suit la langue du poste : seuls les chiffres sont gardés.
    local name=$1 budget=$(( $2 * factor )) start=${EPOCHREALTIME//[!0123456789]/} code=0
    shift 2
    printf '\n> %s\n' "$name"
    timeout --kill-after=1s "${budget}s" "$@" || code=$?
    # Le verdict est acquis avant tout calcul : une durée illisible ne masque pas un échec.
    local verdict=OK
    if (( code != 0 )); then
        verdict="échec ($code)"
        if (( code == 124 || code == 137 )); then verdict="délai dépassé"; fi
        status=1
    fi
    local now=${EPOCHREALTIME//[!0123456789]/}
    local elapsed=$(( (10#$now - 10#$start) / 1000 ))
    results+=("$(printf '%-16s %7d ms %6d s   %s' "$name" "$elapsed" "$budget" "$verdict")")
}

run_step Format 5 python3 scripts/check_files.py format
run_step Longueur 5 scripts/check_lines.sh
run_step Documentation 10 python3 scripts/check_docs.py
run_step Secrets 5 python3 scripts/check_files.py secrets
run_step Témoins 25 python3 -m unittest discover -s scripts/tests -v
# Corpus de validation : en local seulement, tant que le job `rust` n'existe pas sur GitHub (D0).
if [[ ${GITHUB_ACTIONS:-} != true ]]; then
    run_step Corpus 60 scripts/check_cases.sh
fi

printf '\n%-16s %10s %8s   %s\n' Étape Durée Budget Résultat
printf '%s\n' "${results[@]}"
exit "$status"

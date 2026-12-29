#!/usr/bin/env bash
# Témoin local seulement. Aucune image téléchargée, aucun conteneur préexistant utilisé.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
lot="test-$$-$RANDOM"
containers=()
stop_test() {
    for id in "${containers[@]}"; do
        if docker container inspect "$id" >/dev/null 2>&1; then
            docker container rm --force "$id" >/dev/null
        fi
    done
}
trap stop_test EXIT
create_test() {
    local id
    id=$(docker run --pull=never --network none -d "$@" alpine:3 sleep 90)
    containers+=("$id")
}
create_test --label project=hydroflow --label "lot=$lot"
create_test
managed=${containers[0]}
foreign=${containers[1]}
preview=$(scripts/clean.sh lot "$lot")
printf '%s\n' "$preview"
grep -Fq "$managed" <<<"$preview"
docker container inspect "$managed" >/dev/null
scripts/clean.sh lot "$lot" --apply
if docker container inspect "$managed" >/dev/null 2>&1; then
    echo "Le témoin étiqueté a survécu" >&2
    exit 1
fi
test "$(docker container inspect --format '{{.State.Running}}' "$foreign")" = true
echo "Conteneur sans étiquette toujours actif après application. Fin du témoin."

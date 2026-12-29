#!/usr/bin/env bash
# Témoin local sur deux vrais conteneurs. Isoler Git et interdire tout autre retrait.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
tmp=$(mktemp -d)
export REAL_DOCKER
REAL_DOCKER=$(type -P docker)
containers=()
finish() {
    for id in "${containers[@]}"; do
        if "$REAL_DOCKER" container inspect "$id" >/dev/null 2>&1; then
            "$REAL_DOCKER" container rm --force -- "$id" >/dev/null
        fi
    done
    rm -rf -- "$tmp"
}
trap finish EXIT
mkdir "$tmp/scripts" "$tmp/bin"
cp scripts/clean.sh scripts/cleanup*.py "$tmp/scripts/"
cd "$tmp"
git init --quiet -b main
git -c user.name=test -c user.email=test@example.invalid commit --quiet --allow-empty -m test
export MANAGED FOREIGN
MANAGED=$("$REAL_DOCKER" run --pull=never --network none -d --label project=hydroflow alpine:3 sleep 90)
containers+=("$MANAGED")
FOREIGN=$("$REAL_DOCKER" run --pull=never --network none -d alpine:3 sleep 90)
containers+=("$FOREIGN")
[[ $MANAGED =~ ^[0-9a-f]{64}$ && $FOREIGN =~ ^[0-9a-f]{64}$ && $MANAGED != "$FOREIGN" ]]
cat >bin/docker <<'SH'
#!/usr/bin/env bash
set -euo pipefail
case "$1 $2" in
    "version --format") exec "$REAL_DOCKER" "$@" ;;
    "container ls")
        "$REAL_DOCKER" "$@" | awk -v a="$MANAGED" -v b="$FOREIGN" '$0 == a || $0 == b'
        ;;
    "image ls"|"network ls"|"volume ls") exit 0 ;;
    "container inspect") [[ ${!#} == "$MANAGED" || ${!#} == "$FOREIGN" ]] || exit 1
        exec "$REAL_DOCKER" "$@" ;;
    "container rm") [[ $# == 5 && $3 == --force && $4 == -- && $5 == "$MANAGED" ]] || exit 1
        exec "$REAL_DOCKER" "$@" ;;
    *) exit 1 ;;
esac
SH
chmod +x bin/docker
export PATH="$tmp/bin:$PATH"
test "$(type -P docker)" = "$tmp/bin/docker"
preview=$(scripts/clean.sh phase)
grep -Fq "$MANAGED" <<<"$preview"
if grep -Fq "$FOREIGN" <<<"$preview"; then exit 1; fi
scripts/clean.sh phase --apply
if "$REAL_DOCKER" container inspect "$MANAGED" >/dev/null 2>&1; then exit 1; fi
test "$("$REAL_DOCKER" container inspect --format '{{.State.Running}}' "$FOREIGN")" = true
echo "Phase isolée réussie. Seul le conteneur témoin étiqueté a été supprimé."

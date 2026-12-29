#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../../../.."
case "${1:-}" in
  d|e|f) id="$1"; shift ;;
  *) exit 2 ;;
esac
test "$#" -eq 3
mapfile -t canonical < <(awk '/^```sh$/{p=1; next}/^```$/{p=0}p' .work/source/README.md)
test "${#canonical[@]}" -eq 3
for i in 0 1 2; do
  test "${1}" = "${canonical[$i]}" || { echo "Command $((i+1)) differs from the README"; exit 1; }
  shift
done
mkdir -p ".work/session-$id"
gate="$PWD/.work/session-$id"
test ! -e "$gate/results"
mkdir "$gate/results"
printf '%s\n' "${canonical[@]}" > "$gate/commands"
image=sha256:5738ddb39d7f2420a5d43b86be907de09eed5c0751a034f233b3a0aa2d5cbebe
echo "$image" > "$gate/image"
docker run --cidfile "$gate/cid" --rm --pull=never --network none \
  --label project=hydroflow --label lot=logiciel \
  --user "$(id -u):$(id -g)" --cap-drop ALL --security-opt no-new-privileges \
  -e HOME=/tmp -e CARGO_HOME=/tmp/cargo -e CARGO_NET_OFFLINE=true -e CARGO_BUILD_JOBS=3 \
  -v "$HOME/.rustup/toolchains/1.93.1-x86_64-unknown-linux-gnu:/tool:ro" \
  -v "$PWD/.work/source:/src:ro" -v "$PWD/.work/vendor:/vendor:ro" \
  -v "$PWD/.work/offline.toml:/offline.toml:ro" \
  -v "$gate/commands:/commands:ro" -v "$gate/results:/results" \
  "$image" bash -ec '
    export PATH="/tool/bin:$PATH"
    mkdir /tmp/cargo /tmp/repo
    cp /offline.toml /tmp/cargo/config.toml
    cd /tmp/repo
    cp -R /src/. .
    git rev-parse HEAD
    test ! -e target
    test ! -e .work
    test -z "$(git status --porcelain --untracked-files=all)"
    test -d /vendor
    echo "Clean checkout, target and .work absent, empty build cache, offline sources"
    rustc --version
    i=0
    while IFS= read -r line;do
      i=$((i+1))
      bash -ec "$line" > /results/$i.out 2>/results/$i.err || { tail /results/$i.err; exit 1; }
      echo "Command $i succeeded"
    done < /commands
    cp -r .work/runs /results/
    head -c 260 /results/3.out
    echo
  ' | tee "$gate/transcript"

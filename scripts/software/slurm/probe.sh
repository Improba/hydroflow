#!/bin/sh
set -eu

test "$(id -u)" -eq 10001
set -- /sys/class/net/*
test "$#" -eq 1
test "$1" = /sys/class/net/lo
printf 'uid=%s interface=%s\n' "$(id -u)" "${1##*/}"
unset LD_PRELOAD
exec /probe/bin/hydroflow --root /probe/work/runs run /probe/study.json >/probe/work/run.json

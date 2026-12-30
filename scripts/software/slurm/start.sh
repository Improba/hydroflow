#!/bin/bash
set -euo pipefail

install -d -m 0755 -o munge -g munge /run/munge
install -d -m 0700 -o slurm -g slurm /var/lib/hydroflow-slurm/controller
install -d -m 0755 /var/lib/hydroflow-slurm/worker
# Generate a throwaway key inside the isolated container on each start.
umask 077
head -c 1024 /dev/urandom >/etc/munge/munge.key
chown munge:munge /etc/munge/munge.key
umask 022
# start-stop-daemon changes identities without PAM or a host service manager.
start-stop-daemon --start --chuid munge:munge --exec /usr/sbin/munged -- --syslog
slurmctld -D &
controller=$!
slurmd -D &
worker=$!
trap 'kill "$controller" "$worker" 2>/dev/null || true' EXIT
trap 'exit 143' TERM
wait -n "$controller" "$worker"

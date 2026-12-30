#!/bin/sh
set -eu
# Each fake command records one argument per line and ends the call with a blank line.
{
    printf '%s\n' "$@"
    printf '\n'
} >> "$0.calls"
case "$0" in
    */scontrol)
        case "$*" in
            '-o show job 42_0'|'-o show job 42_1')
                reply="$0.$4"
                if [ -f "${0%/*}/scancel.calls" ]; then
                    reply="$reply.cancelled"
                fi
                exec /bin/cat "$reply.stdout"
                ;;
            'release 42') [ -f "$HYDROFLOW_TEST_BATCH/submission/job.json" ] && exit 0 ;;
        esac
        ;;
    */sbatch) exec /bin/cat "$0.stdout" ;;
    */scancel) [ "$#" -eq 1 ] && [ "$1" = 42 ] && exit 0 ;;
esac
printf 'unexpected fake Slurm invocation: %s %s\n' "$0" "$*" >&2
exit 1

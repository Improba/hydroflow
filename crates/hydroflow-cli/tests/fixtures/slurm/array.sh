#!/bin/sh
#SBATCH --array=0-1%1
#SBATCH --cpus-per-task=3
#SBATCH --time=3

set -eu
exec ./bin/hydroflow campaign slurm task . "$SLURM_ARRAY_TASK_ID"

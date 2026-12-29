# R0 gate replay on the reference machine

The coordinator ran the checks on 29 December 2026 in an independent local
clone under `.work/gate-clone/`. The [machine record](results.json) identifies
the exact revision, lock, rubric, timings, tests and data verification.
All five [smoke](smoke.json), [rapide](rapide.json), [standard](standard.json),
[etendu](etendu.json) and [campagne](campagne.json) reports retain the complete
runner data, reformatted for the archive. Every run started with clean Git
status. The 19 smoke entries represent 12 A families with variants and exact
companions, plus the manufactured vortex. There is no engine binary. The
verdict `waiting-engine` records the contract for D1.

An initial documentation check found a stale relative link after the R0
plan moved into the archive. During rehearsal each untracked profile report
also affected the next report’s clean flag. After correcting the link, we moved
each generated report out of the working files before running the next one.
Only the complete clean replay appears here. The earlier rehearsal also
detected a stale scorer digest after line wrapping. The syntax trees of the
two Python versions were identical. PR 23 bound the formatted file.

## Reproduction

Use a complete local clone, the repository toolchain, the verified data
cache (`DATA_CACHE`) and the isolated scientific interpreter (`PY`).
Export `DATA_CACHE` before running the checks. Start with an empty `.work` directory.

```bash
set -euo pipefail
mkdir -p .work
p=validation/reports/gates/r0
scripts/ci.sh
scripts/check_cases.sh --tests
scripts/fetch_data.sh --check reyran-gorge cordoba-jumps-zenodo-10581318 \
    cordoba-transient-zenodo-10581318 liege-urban-zenodo-5254164 vamonos-zenodo-5062775
scripts/validate.sh --list
for profile in smoke rapide standard etendu campagne
do
    test -z "$(git status --porcelain)"
    scripts/validate.sh "$profile" --list
    scripts/validate.sh "$profile"
    mv "validation/reports/$profile.json" .work/
done
python3 -B "$p/synthesis/check.py"
python3 -B "$p/cordoba-score/check.py" "$DATA_CACHE" | cmp - "$p/cordoba-score/results.json"
python3 -B "$p/invariant-freeze/replay_binding.py" | cmp - "$p/freeze/binding.json"
python3 -B "$p/invariant-freeze/review_caps.py" | cmp - "$p/invariant-freeze/caps.json"
python3 -B "$p/order-minima/verify.py" | cmp - "$p/order-minima/results.json"
python3 -B "$p/freeze/audit.py" | cmp - "$p/freeze/results.json"
python3 -B "$p/steep-bed/check.py"
"$PY" -B "$p/basins/replay.py" verify "$p/basins"
python3 -B validation/references/residuals/residual_vortex.py | cmp - "$p/order-minima/residual.json"
cp -r validation/references .work/
"$PY" -B .work/references/residuals/run_all.py
cmp .work/references/residuals/REPORT.txt "$p/residuals/output.txt"
test -z "$(git status --porcelain)"
```

The strict replay checks both locked digests and the synthetic worker
controls. The nine analytical programs include changed-formula witnesses
and CSV checks. The vortex has an independent Fourier balance and sampling
controls. The isolated `scripts/tests/docker_phase.sh` trial removed the
labelled container and left the unlabelled control running until teardown.
The [freeze decisions](../freeze/README.md) set the scope of each claim.

## Reading test

The coordinator supplied the unchanged root README, the instruction and
ten questions in three fresh contexts. No answer key, repository material
or prior conversation was supplied to readers. [GPT-6.2 Sol](readers/a.txt),
[GPT-6.2 Astra](readers/b.txt) and the small [GPT-6 Luna](readers/c.txt)
each scored 10/10. GPT-6.1 Terra independently applied the
[registered rubric](../../../../usage/readme/rubric.toml) to anonymized
answers and recorded [individual findings](readers/grading.json). Some
summaries omitted details. None contradicted a key idea. This is a reading
test by agents. Human comprehension, installation and live missions
remain untested.

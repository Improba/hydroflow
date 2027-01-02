# Contributing to HydroFlow

Read [the plan](docs/plans/README.md), then the code you are changing. The
[product specification](docs/PRODUCT.md) defines scope. The
[documentation index](docs/README.md) leads to everything else when you need it.

## One question before starting

What will the engine compute, or what will we know about it, once this is merged? If the
answer names only a document, a report or a protocol, do not start.

## Rules that protect the science

1. A program computes every published figure. Never invent a reference,
   measurement, tolerance or passing result.
2. Derive expected values independently of the code under test. Set thresholds
   before the run and leave them alone when a case fails.
3. Keep significant failures. Leave archived reports intact.
4. Changes to equations, numerical schemes or validation thresholds need a review
   by a different model in a fresh context, plus the `smoke` profile. Update the
   model sheet and [limits](docs/science/limits.md) in the same PR.
5. The engine author works from papers and may execute third-party solvers
   without reading or copying their code.
6. Register external data with its licence and digest. Keep large, restricted or
   confidential data outside Git.

## Rules that keep the work small

7. One task at a time, one branch, one PR. Finish or drop it before the next.
8. Everything else merges on green CI. No separate review, reading panel,
   protocol or evidence folder.
   GitHub runs short checks; run the full checks locally before merging.
9. Write a test in the suite before considering a report. A PR description is
   enough to explain a choice.
10. Stop after half a day without a visible result and ask the owner.
11. Code, tests and scripts stay under 500 lines per file. Repository text is in
    English, except the French texts of Studio in `front/src/lang/fr`. CI makes no model calls and downloads no datasets.

## Reserved for the owner

Licences, repository visibility, public name, external contacts, publication,
spending, accounts, customer data and the order of work.

## Commands

| Command | Purpose |
|---|---|
| `scripts/ci.sh` | Run local checks. See [testing](docs/testing.md) |
| `scripts/clean.sh lot <identifier>` | Preview cleanup. Add `--apply` to remove |

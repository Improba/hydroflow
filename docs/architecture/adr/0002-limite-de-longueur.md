# 0002. File length limits

**Status** Accepted

## Context

Short files make each part of the code easier to understand and changes easier to review.

## Decision

- Count physical lines, including comments and blank lines.
- Limit source files, tests and scripts to 500 lines. The check warns at 400 lines
  and fails above 500.
- Treat 500 lines as a guideline for documents. Exceeding it triggers a warning.
  The root `README.md` and `AGENTS.md` have a hard limit of 150 lines.
- Record justified exceptions in [`.linelimit-allow`](../../../.linelimit-allow)
  using the format specified there. Report new exceptions at phase close.
  The rule applies from the first commit, with no exemptions for existing files.

Split code by responsibility. Reserve module files for declarations. Put unit tests
in a neighboring file, group integration tests by behavior and put shared helpers
in a dedicated module. Separate solver stages and store coefficient tables as data.
Use one file per API resource. Build each interface page from components.

The [length check](../../../scripts/check_lines.sh) runs locally and in
[continuous integration](../../testing.md).

See [decision T8](../../plans/decisions.md).

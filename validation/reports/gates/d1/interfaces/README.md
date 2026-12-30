# Hydraulic studies through three interfaces

Agent-led software checks on Linux. See the [full run record](logiciel.md),
[model sheet](../../../../../docs/science/models/shallow-water-2d.md),
[limitations](../../../../../docs/science/limits.md) and
[restart evidence](../restart/README.md).

## Reproduction

Run `scripts/validate.sh logiciel` with the
[profile prerequisites](../../../../../docs/testing.md#software-verification).
The [parity program](../../../../../crates/hydroflow-server/tests/parity.py)
starts a separate archive for each protocol. This prevents a reused result
from counting as a fresh trial. It verifies all published file digests,
checks every requested field chunk over HTTP, and evaluates the initial
and final depths. The HTTP and MCP servers run only during the check.

The [nine runs](logiciel.md#hydraulic-parity) share the same study apart
from the requested workers. The check compares exact binary64 field
chunks, series and maxima bytes plus the canonical JSON representation
of the diagnostic summary. It checks both recorded thread counts and
all other resolved study values. The test only establishes reproducibility
on the tested machine. It does not qualify arrival times or accuracy at
a real site.

The [discovery check](logiciel.md#model-and-document-discovery) compares
all four documents with their checkout sources byte for byte. The report
is the immutable [D1-7 snapshot](../threads/standard.json). It predates
the interfaces and excludes the measurement profile. Check the report
commit before interpreting the coverage of a new build.

The [CLI](../../../../../crates/hydroflow-cli/tests/hydraulics/mod.rs)
and [HTTP tests](../../../../../crates/hydroflow-server/tests/http/hydraulic.rs)
exercise the deadline and a new run ID on continuation. The application
also verifies signal handling and rejects incompatible archives. Run
`scripts/ci.sh` to execute these tests, including both MCP transports.

## Mixed archive in React

The [Chrome check](browser.json) compares both displayed IDs, names of
models and study digests with two new CLI runs. It checks for page
overflow at desktop and mobile widths. Run from the repository root
with the CLI, runner, server and frontend dependencies already built,
Chrome installed and port 48327 free. Use a fresh temporary directory.

```sh
mkdir -p .work/browser
cp validation/reports/gates/d1/interfaces/mixed.mjs .work/browser/
npm --prefix .work/browser install --no-save --ignore-scripts --no-audit --no-fund playwright@1.61.1
node .work/browser/mixed.mjs
```

The browser automation dependency belongs only to the local trial.
The test records label and layout checks. Studio usability remains in D2.

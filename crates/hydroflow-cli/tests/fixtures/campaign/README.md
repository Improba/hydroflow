# A03-derived campaign fixture

The integration test writes a self-contained bundle with one `campaign.json`
and two complete studies. The fixture samples the frozen A03 formula at the
same 64 by 64 cell centres, one metre apart. It uses the same circular release,
zero initial discharge, closed walls, CFL and dry depth. Product studies order
the rows from north to south and carry a projected CRS, datum and UTC start
borrowed from the synthetic hydraulic example.

The campaign uses a four-second duration with fields recorded at 0, 2 and 4
seconds. Scheduled product outputs can clip the time step. Frozen A03 instead
uses 500 accepted steps. The product fixture gives each run two logical workers
to check thread-second accounting. Only the default Manning coefficient changes
between the two complete studies, from 0.03 to 0.04. The campaign permits one
run at a time.

The [frozen A03 case](../../../../../validation/cases/a03-conservation-volume/case.toml)
defines scientific thresholds. This short campaign checks dispatch, byte
inventories and replay. It contributes no new scientific thresholds.

From the repository root, build the companion runner and run the CLI check.

```sh
cargo build --frozen --profile ci -p hydroflow-app --bin hydroflow-runner
cargo test --frozen --profile ci -p hydroflow-app -p hydroflow-cli --test campaign
```

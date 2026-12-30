# Study activity replay

The test fixed the expected sequence before executing the calls. It restarted stdio before readback.

| Expected call | Expected outcome | Readback call | Readback outcome |
|---|---|---|---|
| `validate` | `ok` | `validate` | `ok` |
| `estimate` | `ok` | `estimate` | `ok` |
| `plan` for `launch` | `ok` | `plan` for `launch` | `ok` |
| `launch` | `error` | `launch` | `error` |
| `variant` | `ok` | `variant` | `ok` |

The variant digest returned one `variant` entry. The separate root returned zero entries for the original digest. Repeated reads returned the same page. Neither stored records nor readback contained the private test markers. Removing the final entry shortened readback from 5 to 4 entries and caused the sequence comparison to fail.

## Reproduce

Run the [independent sequence and deletion check](../../../../crates/hydroflow-mcp/tests/stdio/activity.rs)
from the checkout. The Markdown between the evidence markers comes from the test.

```sh
cargo build --frozen --profile ci --workspace
cargo test --frozen --profile ci -p hydroflow-mcp --test stdio \
  activity_replay_matches_independent_sequence_after_restart -- --nocapture
```

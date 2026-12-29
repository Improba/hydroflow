# CI time budgets

**Status** Accepted (E7, O6)

**Question.** Can CI finish within five minutes with the actual dependencies on GitHub runners for a private repository?
**Answer.** Each job met that limit in a trial workspace, even with a cold cache. The workspace excluded project code.

**Setup.** Four crates, 253 third-party Rust packages (including axum, tokio, utoipa, schemars, rmcp, zarrs, tiff, rayon and clap), and a frontend built with React, Vite and CesiumJS. The `ubuntu-latest` runner had two cores and 8 GB of memory. See [measurements](../../../validation/reports/gates/r0/e7-ci.json). Unless indicated, all passes reran the same workflow run on the same commit.

| Job duration in seconds | Cold cache, all passes | Warm cache, all passes |
|---|---|---|
| `rust`, without debug information | 136, 172, 182 | 37, 39, 40 |
| `rust`, standard profile with nextest | 164, 167, 220 | 49, 54, 61 |
| `front` | 18, 23, 24 | 19, 21, 23, plus 20 in another run |

The 300 s ceiling leaves 118 s for `rust` and 111 s for cache warm-up (one separate pass took 189 s, followed by a 37 s `rust` cache hit). Two single-pass trials took 63 s after adding a dependency (best case, as `uuid` was already locked) and 116 s cold without the archive crate. Runner CPUs varied. On the same model, cold builds took 182 s without debug information versus 220 s with the standard profile.

**Decision**
- Warm budgets are one minute for `hygiene` (D0 target retained, simpler checks took 6 to 8 s), three minutes for `rust` and two minutes for `front`. The allowances include deliberate headroom.
- Cold `rust` runs can exceed three minutes but must respect `timeout-minutes: 5`. No exception is needed for `front`. Use no paid runners.
- Use the `ci` profile without debug information to reduce cache size from 369 MB to 267 MB. Keep the default rust-lld linker. Skip nextest while tests take at most 2 s.
- Initially omit npm caching for simplicity. Its cache is 108 MB and cold and warm timings are similar. The exact benefit is unknown.
- Allow manual warm-up and run it on `main` when the lockfile, a `Cargo.toml`, the toolchain, Cargo configuration or a CI workflow changes. The project owner caps all GitHub CI jobs at five minutes, including warm-up. Share the key with `rust` and let only `main` write caches.
- GitHub evicts caches after [seven days without access](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching). Expect a cold start on the next PR after such a pause.

**Unmeasured.** End-to-end time including queueing, remaining credit and billed minutes, project code and `smoke`, license checks in `hygiene`, a new lockfile dependency, `front` without npm caching, a PR reading the `main` cache, and the linker (interference). A failed warm-up might not save the cache. Treat the next run as cold if needed.

**Revisit** if `rust` exceeds two minutes warm or four minutes cold. First try removing the archive crate from the default workspace members.

Codex GPT-6.2 Sol reviewed E7 at `59ef456` and approved the trial budgets and the checks for open PRs where the branch is either source or target.

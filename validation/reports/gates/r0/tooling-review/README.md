# Validation tooling and draft corpus review

**Decision.** I approve merging the validation infrastructure, protocol and draft
case definitions reviewed at commit `9d7b803c01785f4403e4e97bdc8fa8371fafaad4`
in PR 13. All ten objections from the third R-B1 review have been addressed for
this scope. Threshold qualification and engine performance remain open.

Independent technical reviewer, OpenAI Codex (GPT-6), 2026-12-29. Second
provider unavailable. I inspected the repository and ran local checks. This
records a repository-based review. Repeat the review with the second provider
when available.

| Previous objection | Evidence checked |
| --- | --- |
| R3-1. Convergence | Protocol section 1 and `xtask/src/order.rs` take the minimum over every adjacent pair. The regression test for errors 0.01, 1, 0.25 on 100, 200, 400 cells obtains approximately -6.644 and rejects the series. The positive second-order control passes. |
| R3-2. Git provenance | The provenance tests reject intent-to-add evidence and detect untracked files even when Git is configured to hide them. Protocol section 3 requires a clean gate clone. |
| R3-3. External references | Tests reject an untracked cited manifest and duplicate paths in a dataset. The lock binds external file digests. Section 3 requires a successful cache check and content checks alongside the gate report. |
| R3-4. Output replacement | Writers use exclusive creation in the destination directory before rename. The unit test with an existing temporary file preserves its contents and returns an error. |
| R3-5. Probe data | The CSV tests exercise quoted headers, duplicate columns, absent observations and nonfinite measurements. The family tests reject ambiguous file references. |
| R3-6. Bibliography | The entry parser and its unit test distinguish entry headings and table data from fenced examples, HTML comments and incomplete rows. |
| R3-7. Envelopes and matrix | Family tests reject a missing envelope and reversed bounds. CSV tests check aligned coordinates. Matrix tests cover Markdown links and images in free text. |
| R3-8. Stale executable | The wrapper compares a digest of its Rust build inputs with the embedded digest. The backdated-source regression test passes. Section 3 requires verified build inputs for gate evidence. |
| R3-9. Generated evidence | The output-path check covers the lock, matrix, profile reports and partial reports. A provenance test rejects a fixed report as a reference. |
| R3-10. Root path | The provenance test resolves a Git root with a trailing space. |

## Local replay

`cargo test --locked --offline --manifest-path xtask/Cargo.toml` passed all 228
tests, including the missing-threshold and wrong-digest negative controls.
I ran the debug executable against a disposable local clone at the reviewed
commit. Both `xtask check` and `xtask matrix --check` passed. The committed
lockfile contained only its header. The JSON from `xtask run standard` recorded
22 cases with verdict `draft-not-counted`. The `campagne` run recorded 26 with
that verdict, covering all four families present. Neither run exercised an engine.
These runs check corpus selection and reporting. Gate replay, external data
verification and scientific approval of individual thresholds require separate evidence.

# Pre-run review of the cutoff experiment

Agent-led V4 review on 29 December 2026 before running the [research protocol](protocol.md).
The GPT-6.2 Astra proposal was reviewed by GPT-6 Astra in a fresh context.
The reviewer read the frozen cases and model specification without looking at
solver implementations or running the solver.

The first version (SHA-256 `dd5206ddae33676cbf4762af08d58535b7997eb8a5b66d517c3a0c5e1fdc4328`)
was rejected because the neighbouring-depth tests in the bed force, the
strictly zero trace convention and the scope of the ignored-setting control
were ambiguous. The coordinator specified the effective cutoff for each
operation and retained the raw initial fields before projection.

The reviewer granted written agreement on revision
`2b382b65239ea45971aa223705ed01a51d6b46e7a914a266f71f87dcf2cd378f`
for the initialization, locked depth integrals, normalization, cutoff
mapping and negative controls. Check the digest with `sha256sum` before
running. The agreement sets no acceptance threshold and does not qualify
an implementation. L06 remains a research draft.

# R0 evidence guide

These are research trials. None qualifies the product for operational use. The original
records under this directory include French material from the first wave. Keep them
verbatim so that hashes, preregistered tolerances, review quotes and run inputs remain
verifiable. Use these English accounts to interpret them.

| Question | Evidence and interpretation |
|---|---|
| Which terrain can the prototype handle? | [Site comparison](../../../../docs/data/sites.md) and [vertical slice](../../../../docs/architecture/adr/fil-vertical.md) |
| Which thresholds survived independent review? | [Decisions, signed margins and exceptions](freeze/README.md) |
| What did the hydraulic checks establish? | [2D scheme](../../../../docs/science/models/shallow-water-2d.md), [known failures](../../../../docs/science/limits.md) and [wave experiments](../../../../docs/science/precision-adaptable.md) |
| Is the reference solver qualified? | [Scope of the independent checks](../../../../docs/architecture/adr/0011-code-tiers-oracle.md) |
| Are the analytical references reproducible? | [Nine checks and CSV inventory](residuals/replay.json) and [raw replay](residuals/output.txt) |
| Can a faulty result pass? | [Threshold review and targeted replays](threshold-review/README.md) |
| How do the technical trials compare? | [Architecture decisions](../../../../docs/README.md#architecture-decisions), [chart measurements](charts/README.md) and [Linux portability](portability/comparison.json) |
| Do the views and readings agree? | [Reyran integration](field/README.md) and [mockup review](usage/README.md) and [probe correction](probe-review/README.md) |
| Did readers understand the overview? | [Responses and grades](usage/readers.json) from three isolated OpenAI models, with only one provider available |
| When does one multilayer column recover the 2D flux? | [Exact reduction and two counterexamples](column-limit/README.md) |
| When is dropping detail unsafe? | [Conservative layer transfer and accumulated shear loss](layer-transfer/README.md) and [backward waves after changing pressure closure](wave-switch/README.md) and [a moving interface](moving-interface/README.md) |
| What did the independent agents accept? | [Starting equations](scheme-review/README.md) and [validation tooling](tooling-review/README.md) |
| Can thresholds be frozen? | [Draft invariants and A02 dry mask](corpus-review/README.md), [order analysis](order-review/README.md) and [TELEMAC on the same spacing](equal-grid/README.md) |
| What measured data can be retrieved? | [Córdoba, Liège and VAMONOS](measurements/README.md) with separate steady and transient records |
| How can the draft inputs be replayed? | [L07 random beds and L08 final state bytes](reproducibility/README.md) |
| What do the supplemental cases test? | [Isolated raised building](isolated-building/README.md) and [manufactured steady vortex pair](manufactured/README.md) |
| Is the A12 candidate supported on its actual grids? | [Conditional finite-grid proof](order-certificate/README.md) for identical rows and specified arithmetic |
| Do orders transfer from a smooth wave to a shock? | [Wet shock](wet-shock/README.md) and [the dry-front cutoff](ritter-tail/README.md) require distinct arguments |

## Follow-up evidence

- [Readiness audit](readiness/README.md) and [mixed invariants](mixed-invariants/README.md).
  The promotion and split run in disposable copies. Their diagnostics describe the original drafts.
- [Dry-front depth bound](dry-front/README.md), [steady vortex orders](vortex-orders/README.md)
  and [random-bed budgets](random-invariants/README.md). Each states its arithmetic assumptions.
- [Every fixed step on the dry strip](step-coverage/README.md). The variable-step output misses one state.
- [Moving dispersive interface](dispersive-interface/README.md). Low reflection can coexist with
  substantial work and physically excluded transmitted waves.
- [Steady stations](steady-profiles/README.md), [dam-break profiles](transient-profiles/README.md)
  and [district and weir records](measurement-coverage/README.md). Check the direction of the survey
  before choosing a boundary. Keep prescribed observations out of the score.

## Replaying the original 26-case audit

The original corpus review deliberately checks the exact inventory, case files,
bibliography and manifest, including their recorded hashes. To reproduce it
after the supplemental drafts and data registrations, check the original tree.

```sh
mkdir -p .work
baseline=$(mktemp -d .work/corpus-baseline.XXXXXX)
git archive 79d2d4cf0688c93a1e3a948d4bf61265fa77de18 | tar -x -C "$baseline"
python3 -B "$baseline/validation/reports/gates/r0/corpus-review/verify.py"
```

Run `scripts/check_cases.sh --tests` for the current inventory. The new
records are drafts. No archived digest, case verdict or limit has been replaced.

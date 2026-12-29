# R0 evidence guide

These are research trials. None qualifies the product for operational use. The original
records under this directory include French material from the first wave. Keep them
verbatim so that hashes, preregistered tolerances, review quotes and run inputs remain
verifiable. Use these English accounts to interpret them.

| Question | Evidence and interpretation |
|---|---|
| Which terrain can the prototype handle? | [Site comparison](../../../../docs/data/sites.md) and [vertical slice](../../../../docs/architecture/adr/fil-vertical.md) |
| What did the hydraulic checks establish? | [2D scheme](../../../../docs/science/models/shallow-water-2d.md), [known failures](../../../../docs/science/limits.md) and [wave experiments](../../../../docs/science/precision-adaptable.md) |
| Is the reference solver qualified? | [Scope of the independent checks](../../../../docs/architecture/adr/0011-code-tiers-oracle.md) |
| Are the analytical references reproducible? | [Nine checks and CSV inventory](residuals/replay.json) and [raw replay](residuals/output.txt) |
| Can a faulty result pass? | [Threshold review and targeted replays](threshold-review/README.md) |
| How do the technical trials compare? | [Architecture decisions](../../../../docs/README.md#architecture-decisions), [chart measurements](charts/README.md) and [Linux portability](portability/comparison.json) |
| Do the views and readings agree? | [Reyran integration](field/README.md) and [mockup review](usage/README.md) with an open finding on probe applicability |
| Did readers understand the overview? | [Responses and grades](usage/readers.json) from three isolated OpenAI models, with only one provider available |

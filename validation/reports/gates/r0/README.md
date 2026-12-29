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
| Do the views and readings agree? | [Reyran integration](field/README.md) and [mockup review](usage/README.md) and [probe correction](probe-review/README.md) |
| Did readers understand the overview? | [Responses and grades](usage/readers.json) from three isolated OpenAI models, with only one provider available |
| When does one multilayer column recover the 2D flux? | [Exact reduction and two counterexamples](column-limit/README.md) |
| When is dropping detail unsafe? | [Conservative layer transfer and accumulated shear loss](layer-transfer/README.md) and [backward waves after changing pressure closure](wave-switch/README.md) and [a moving interface](moving-interface/README.md) |
| What did the independent agents accept? | [Starting equations](scheme-review/README.md) and [validation tooling](tooling-review/README.md) |
| Can thresholds be frozen? | [Draft invariants and A02 dry mask](corpus-review/README.md), [order analysis](order-review/README.md) and [TELEMAC on the same spacing](equal-grid/README.md) |
| What measured data can be retrieved? | [Córdoba, Liège and VAMONOS](measurements/README.md) with separate steady and transient records |

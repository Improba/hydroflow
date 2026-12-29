# 0013. Time budgets through the first study

**R-SYN choice for O10, subject to the gate.** Start each clock on phase entry.
Estimates include review. Allow time for integration, reruns and corrections.

| Plan | Baseline items | Agent-days | Calendar cap |
|---|---|---:|---:|
| [D0](../../plans/d0.md) | 1 to 10 | 14 | 14 days |
| [D1](../../plans/d1.md) | 1 to 10 | 15 | 21 days |
| [D2](../../plans/d2.md) | 1 to 11 | 28 | 28 days |

D1 includes the two-day second-order decision. Implementation would add three
to five agent-days and requires a separate schedule. D2 assumes parallel work.
The [slice](fil-vertical.md) measured about 13.3 and 6.7 million active updates
per second on two different runs. Neither predicts delivery speed or hosted CI.
They justify measuring the actual solver and runner early, then rechecking the
site at D1-9 before committing to a demonstration window. Retain the five-minute
[CI ceiling](budgets-ci.md) and V5's single long validation at a time.
If a cap is threatened, report the remaining evidence and revise scope or timing.
An elapsed deadline cannot turn a failed check into a pass.

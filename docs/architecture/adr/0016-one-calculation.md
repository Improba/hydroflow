# 0016. Move to one calculation

**Decision by the owner, 2 January 2027.** HydroFlow moves to one calculation, the
[staggered scheme](../../science/models/staggered.md), with more detail in the
[zones chosen in the study](../../contracts/fine-zones.md). This replaces
[decision 0015](0015-optional-second-order.md).

- The scheme arrives as **experimental**. Its [limits](../../science/limits.md) S-20, S-21,
  S-23 and S-24 stay displayed. Its results are for research, not for engineering.
- Every new study writes `"scheme": {"kind": "staggered"}`. There is no new default.
- A study without `scheme` keeps its meaning for ever: first order.
- First and second order still run for earlier studies and as a comparison. They gain no features.
- Archived results stay readable, with the names `first_order` and `second_order`.

Three calculations mean three sets of side conditions, sheets and limits, and a choice that
a user cannot make. The staggered scheme still lacks evidence that first order has, so the
earlier schemes stay until the conditions below are met.

**Before an earlier scheme stops running:** a new study goes from creation to results
through Studio and MCP, and a refused study gets a clear message that says how to proceed.

**Before its code is removed:**

- Replacements for the cases that only it passes are reviewed, with thresholds set before the runs.
- The laboratory case m01 and a dry front with friction are judged with the staggered scheme.
- The cause of the maxima that change with the cell size is understood and displayed.
- The excess of maximum levels behind a steep front, S-24, is corrected before first order is removed.
- Archived runs of every scheme still open.

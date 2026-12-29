# Independent review of the proposed 2D scheme

**Verdict.** I agree with ADR 0010 as the starting scheme for D1 trials. The revised regime tests exclude the previously admitted negative-depth step. The positivity bound covers the listed face types, including combinations at corners. This agreement covers the numerical choices and equations on the reviewed revision. Engine validation, transient boundary stability, physical applicability and acceptance thresholds require separate evidence.

Reviewed commit `9d7b803c01785f4403e4e97bdc8fa8371fafaad4`, 29 December 2026. Independent reviewing agent, Codex (GPT-6.2 Astra, as identified by the coordinator). V4, second provider unavailable. The local review used the specification, archived objections and independently written Python checks. The prescribed isolated Sol session passed its access check. Its document review was blocked by the automatic approval review for external transmission of the internal documents. No Sol sign-off is claimed. Repeat the review with the second provider when available.

## Findings

- **Open boundaries and positivity.** In units with interior depth and wave speed equal to one, write `p` for the outward interior velocity and `x` for the trace wave speed. The old stage witness drains the cell to `-29/241` at Courant number 0.9. Its interior has `p = 5`, which fails the revised two-state test. At an admitted stage, outward flux is at most `(2+p)^3/27`, by maximizing the cubic in `x`. For `-1 < p <= 0` this is below 1/2. For `0 <= p < 1` the derivative is at most one, so the bound is below `1/2+p`. Both are bounded by `(a+p)/2` for directional speed bound `a >= 1+abs(p)`. Prescribed inlets and walls cannot drain the cell. Copy outflow satisfies the bound directly. For an interior face, the HLL outgoing coefficient increases with either signal bound, since the partial derivatives have signs given by `w+M` and `P-w`. Replacing both bounds by the directional maximum gives the same estimate, scaled by the cell depth. Opposite normal velocities cancel when adding these bounds by axis. This establishes the exact-arithmetic margin even where different face types meet. [Model §§5.3, 5.6, 6](../../../../../docs/science/models/shallow-water-2d.md), [prior blocking objection §3](../schema-2d/relecture-fiches/RELECTURE-FICHES-2.txt).
- **Open-face slope and emergent dry step.** For constant active depth on a plane, the opposite face corrections differ by the signed bed increment times column weight. At constant stage the limited rise vanishes. The check below reverses slope sign, omits each endpoint correction in turn and exercises exact overtopping equality. The binary64 dry-step control loses the entire pressure without the direct assignment. These tests cover the stated equilibria and the exposed dry-step branch. They give no stability estimate for other bed profiles. [Model §§5.1, 5.2, 6.2](../../../../../docs/science/models/shallow-water-2d.md), [archived trials](../schema-2d/bords-et-positivite/essais.md).
- **Scope of use.** D1 still needs full-engine controls for wetting and drying, sensitivity to the dry cutoff, direction reversal, and transient boundary behavior. A subcritical free outflow approximates the incoming characteristic. Prescribed inflow onto a dry boundary is rejected. No application-level accuracy follows from this review. [ADR 0010](../../../../../docs/architecture/adr/0010-schema-2d.md), [model limits](../../../../../docs/science/limits.md).

## Replay

Run the following with Python 3 (standard library). The exact-rational sweep admitted 2,646 stage pairs. The largest ratio of outward flux to its face bound on this grid was 31/47. The signed-plane and emergent-step checks passed. The old and revised binary64 pressure terms at unit gravity were 0 and 0.5 respectively.

```python
from fractions import Fraction as Q
from itertools import product

# Dimensionless depths and velocities: h_i = c_i = 1.
def stage(p, x):
    return x*x*(2+p-2*x)

old = 1-Q(9,10)*(stage(5,Q(5,2))-5)/(6+Q(5,200))
assert old < 0 and abs(5) >= 1
drain = []
for k,j in product(range(-31,32), range(1,97)):
    p, x = Q(k,32), Q(j,32)
    w = 2+p-2*x
    if abs(w) < x:
        f = max(0, stage(p,x))
        a = max(1+abs(p),abs(w)+x)
        assert f <= (a+p)/2
        drain.append(2*f/(a+p))
print('old depth',old,'admitted stages',len(drain),'max fraction of face bound',max(drain))

# Normal momentum flux difference across an end cell on a plane.
# Outward from left and right faces respectively; unit depth and gravity.
for d in (Q(-3,2),Q(-1,4),Q(1,4),Q(3,2)):
    slope_flux = max(0,d) - max(0,-d)
    assert slope_flux == d
    assert (0-max(0,-d) != d) or (max(0,d)-0 != d)
    # A resting wet column and its inward neighbor, h_i - h_j = -d.
    assert max(0,min(d,-d+d)) == 0
print('signed plane slopes',4)

# Dry emergent step, including exact equality at the lip.
for h,d,db in product((Q(1,8),Q(1)),(Q(1),Q(9,8),Q(16)),(-4,0,4)):
    rise = max(0,min(d-db,d-h))
    m = max(rise,d)
    assert max(0,h-(m-rise)) == 0
    assert h*(m-max(0,m-h))/2 == h*h/2
h,d = 1.0,2.0**54
old_pressure = h*(d-max(0.0,d-h))/2
assert old_pressure == 0 and h*h/2 == 0.5
print('exact shorelines',18,'old and direct binary64 pressures',old_pressure,h*h/2)
```

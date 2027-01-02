# 0015. Offer second order and local enrichment as options

**Decision by the owner, 31 December 2026.** The engine gains an optional second-order
scheme and one optional layer of bed pressure where it matters. First order stays the
default and the D1 reference. This follows the condition for revisiting
[decision 0014](0014-second-order.md), which stays valid for the default.

The reason is physical. First-order fluxes erase the waves that enrichment is meant to
represent, so [local enrichment](../../science/local-enrichment.md) needs second order.
Two layers stay in research because they did not converge at Malpasset.

A study that omits `scheme` gives the same bits as before. The
[scheme sheet](../../science/models/second-order.md) gives the method, the cases that
pass and those that do not. Promotion to default needs its own thresholds, a
requalification and comparison with measurements.

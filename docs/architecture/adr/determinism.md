# Numerical determinism

**Status** D1 implementation rule, subject to independent review.

Use one `Real` alias for IEEE 754 binary64 in the CPU kernel.
Use the pure Rust `libm` crate for transcendental functions. Use binary64
square root and basic operators without fast math, reassociation or implicit
contraction. Do not rely on native library implementations of transcendental functions.
This includes `hypot`. Clippy rejects the native functions in the crates that
compute results, through `clippy.toml`. Tests may use them.

Programs built before 2 January 2027 used the native `hypot` for maximum speeds, maximum
Froude numbers, hazard peaks, exported speeds, and the directions of sections and
structures. Their values can differ from new ones in the last digits. In a study
with structures, this can reach every field. Other depths and velocity components
are unchanged.

Index each variable in a separate flat array, x increasing first and rows
from south to north. Allocate all work buffers before the time loop.
Read only the previous state for one explicit step. Each output cell has
one writer. Form opposite-face differences before combining x and y terms.

Visit cells in ascending linear index in contiguous blocks of 256 cells,
including one shorter last block when needed. Accumulate each floating-point
sum in this order starting from positive zero. Combine partial sums in
ascending block index from positive zero regardless of thread count.
Reject non-finite inputs before extrema. Keep CFL maxima and diagnostic
reductions independent of worker scheduling.

Use a private Rayon pool per parallel hydraulic run. Partition independent
writes into disjoint regions. Preserve the sequence of accepted times and
run the observer on the calling thread. Combine boundary blocks serially.
The requested and effective pool sizes must match.

The [scheme](0010-schema-2d.md) defines physical choices. The [D1 plan](../../plans/archive/d1.md)
requires thread-count comparisons and a reversed-reduction control before
claiming bitwise reproducibility. No cross-platform guarantee follows here.

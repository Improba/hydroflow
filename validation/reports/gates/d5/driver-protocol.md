# Direct CUDA transport checks

The [revised decision](../../../../docs/architecture/adr/device-transport.md)
keeps the kernel, D1 comparisons and output scope of the [resident protocol](resident-protocol.md).
Use the same immutable input and CPU reference digests, hardware, affinity,
arithmetic, limits and alternating order. Repeat the complete qualification
and three timing pairs on a new pinned executable. Keep the first
[resident results](resident.md) with their original dependency graph.

Check native lifecycle, failed loads and isolation before timing. Require
clear failures with no device, no compiler and missing symbols. Verify
that a failed submission cannot lead to another step. Exercise interleaved
sessions and a thread move with the previous context restored. Check the
[CUDA context rules](https://docs.nvidia.com/cuda/archive/12.8.0/cuda-driver-api/group__CUDA__CTX.html)
against all owned allocations. Keep native libraries external. Run
`scripts/check_accelerator.py` on both reviewed Cargo files and include
adverse controls for edits and changes in the approved dependencies.

This run cannot claim whole-valley speed, product archive performance,
other driver versions, Windows support or adaptive physics.

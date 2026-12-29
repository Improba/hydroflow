# Linux campaign binaries and installers

**Status** Proposed for E5. Independently reviewed for planning at `8822827`.

Can a self-contained executable retain the throughput of a conventional Linux build?
The [comparison](../../../validation/reports/gates/r0/portability/comparison.json)
covers GNU dynamic and musl static builds of the disposable CPU kernel. Each used the
system allocator and [dlmalloc](https://docs.rs/dlmalloc/0.2.14/dlmalloc/struct.GlobalDlmalloc.html)
in turn. Each configuration ran three times on Ubuntu and three times in a Debian container.

The [primary runs](../../../validation/reports/gates/r0/portability/runs.json) show similar
median throughput for the two system-allocator builds. The alternative allocator had no
consistent advantage. The final field fingerprints matched across successful runs.
On Alpine, the static executables ran and both GNU executables failed to start because
the requested loader was absent. The [first series](../../../validation/reports/gates/r0/portability/shared-load.json)
remains available separately because concurrent CPU load changed sharply during that series.

**Decision proposed.** Use static musl with the default allocator for standalone Linux
x86-64 campaign workers. Keep a conventional GNU build for Linux desktop packaging
and test the complete installer separately. Keep the system allocator for both.

The test covers a single thread, one short computation and one shared Linux kernel.
It excludes startup, transfers and archive writes. Changing libc also changes the build,
so the test cannot attribute a speed difference to static linking alone.
Revisit when the production solver includes its I/O dependencies, before deployment
to a cluster or if real workloads show a repeatable slowdown. Windows remains untested.

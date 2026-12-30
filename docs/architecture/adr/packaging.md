# Per-user packaging and a headless service trial

Status: trial for D6-2, F-DIS-003 and F-DIS-004.

Stage the CLI, HTTP service, worker and MCP binary from one locked Rust
build. Resolve the worker beside the installed executable. Keep studies
outside the application directory. Verify the payload against the build
record before launch. The service must bind only to loopback and enforce
host, origin and study-root checks.

Target a per-user AppImage on Ubuntu 24.04 x86-64 and a per-user NSIS
installer on Windows 11 Pro 25H2 x64. Keep the desktop build separate
from the engine workspace. Defer shell and Studio integration under T10.

The [Linux trial](../../../validation/reports/gates/d6/packaging.md)
checks the staged service independently of the shell. It cannot establish
installation, reproducibility or Windows compatibility. Require two clean
builds per target, native installation and removal, preserved studies,
and the remaining [D6 controls](../../plans/d6.md) before qualification.

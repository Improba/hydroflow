# Check the staged Linux service

This developer check exercises the files that would go into a package.
No desktop installer is available from this trial.

Use a clean checkout on Ubuntu 24.04 x86-64 with the locked Rust toolchain,
cached dependencies, Python 3, ss and permission to bind a loopback port.
Check the [prerequisites and trial record](../../validation/reports/gates/d6/packaging.md)
first. From the repository root, use a fresh label for each attempt.

```sh
scripts/software/packaging/linux.sh first
python3 -B scripts/software/packaging/preflight.py .work/packaging/first
```

Check the hashes in `payload.sha256` and the result in `preflight.json`
under `.work/packaging/first/`. Expect a passed status, a closed listener
and a worker exit after cancellation. Preserve the records and any errors.
Check for surviving trial processes before removing only that scratch
directory. Use disposable fixtures, never a real study or an unverified
installer. Keep operating system protections enabled.

AppImage installation, Windows compatibility, native NSIS installation
and matching clean builds are still open. See the [decision](../architecture/adr/packaging.md).

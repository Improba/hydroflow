"""Check the licence choice and registry integrity of each tracked npm dependency."""

import json
from pathlib import Path
import subprocess

APPROVED = {
    "MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause",
    "BlueOak-1.0.0", "ISC", "Python-2.0", "(MIT OR CC0-1.0)",
}


def verify(document):
    packages = document.get("packages", {})
    if document.get("lockfileVersion") != 3 or "" not in packages or len(packages) < 2:
        raise ValueError("use a complete version 3 lockfile")
    for path, entry in packages.items():
        if not path:
            continue
        if entry.get("license") not in APPROVED:
            raise ValueError(f"{path} has a missing or unapproved licence ({entry.get('license')})")
        if not entry.get("resolved", "").startswith("https://registry.npmjs.org/"):
            raise ValueError(f"{path} must use a pinned npm registry release")
        if not entry.get("integrity", "").startswith("sha512-"):
            raise ValueError(f"{path} needs SHA-512 registry integrity metadata")
    return len(packages) - 1


def main():
    paths = subprocess.check_output(["git", "ls-files", "-z", "*package-lock.json"])
    for name in paths.decode().split("\0"):
        if name:
            count = verify(json.loads(Path(name).read_text(encoding="utf-8")))
            print(f"{name} passed for {count} dependency entries")


if __name__ == "__main__":
    main()

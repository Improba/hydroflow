"""Check the licence choice and registry integrity of each tracked npm dependency."""

import hashlib
import json
from pathlib import Path
import subprocess

APPROVED = {
    "MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause",
    "BlueOak-1.0.0", "ISC", "Python-2.0", "(MIT OR CC0-1.0)",
}


# Only the archived map trial can use these combined or dedicated declarations.
# Its entire lock is pinned so changing any transitive release triggers fresh review.
TRIAL = "validation/reports/gates/d1/giro3d/package-lock.json"
TRIAL_SHA256 = "c8150e44a50eded14f4b61f9a854b6b5328c6569ac535620992a6289807bce44"
TRIAL_TERMS = {
    "node_modules/pako": "(MIT AND Zlib)",
    "node_modules/xml-utils": "CC0-1.0",
    "node_modules/zstddec": "MIT AND BSD-3-Clause",
}


def verify(document, *, trial=False):
    packages = document.get("packages", {})
    if document.get("lockfileVersion") != 3 or "" not in packages or len(packages) < 2:
        raise ValueError("use a complete version 3 lockfile")
    for path, entry in packages.items():
        if not path:
            continue
        if trial and path in TRIAL_TERMS:
            if entry.get("license") != TRIAL_TERMS[path]:
                raise ValueError(f"{path} changed its trial licence")
        elif entry.get("license") not in APPROVED:
            raise ValueError(f"{path} has a missing or unapproved licence ({entry.get('license')})")
        if not entry.get("resolved", "").startswith("https://registry.npmjs.org/"):
            raise ValueError(f"{path} must use a pinned npm registry release")
        if not entry.get("integrity", "").startswith("sha512-"):
            raise ValueError(f"{path} needs SHA-512 registry integrity metadata")
    return len(packages) - 1


def check_lock(name, content):
    trial = name == TRIAL
    if trial and hashlib.sha256(content).hexdigest() != TRIAL_SHA256:
        raise ValueError("review the changed Giro3D trial lock before accepting it")
    return verify(json.loads(content), trial=trial)


def main():
    paths = subprocess.check_output(["git", "ls-files", "-z", "*package-lock.json"])
    for name in paths.decode().split("\0"):
        if name:
            count = check_lock(name, Path(name).read_bytes())
            print(f"{name} passed for {count} dependency entries")


if __name__ == "__main__":
    main()

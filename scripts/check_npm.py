"""Check the licence choice and registry integrity of each tracked npm dependency."""

import hashlib
import json
from pathlib import Path
import subprocess

APPROVED = {
    "MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause",
    "BlueOak-1.0.0", "ISC", "Python-2.0", "(MIT OR CC0-1.0)",
}


# These two map graphs were reviewed separately. Any transitive change needs a new review.
STUDIO = "front/package-lock.json"
STUDIO_SHA256 = "3895ec2e8cf717643a11c9ec4f4f099ff5bbe85e4932e38f1d5d1a8e9690f836"
TRIAL = "validation/reports/gates/d1/giro3d/package-lock.json"
TRIAL_SHA256 = "c8150e44a50eded14f4b61f9a854b6b5328c6569ac535620992a6289807bce44"
MAP_TERMS = {
    "node_modules/pako": "(MIT AND Zlib)",
    "node_modules/xml-utils": "CC0-1.0",
    "node_modules/zstddec": "MIT AND BSD-3-Clause",
}


def verify(document, *, map_lock=False):
    packages = document.get("packages", {})
    if document.get("lockfileVersion") != 3 or "" not in packages or len(packages) < 2:
        raise ValueError("use a complete version 3 lockfile")
    for path, entry in packages.items():
        if not path:
            continue
        if map_lock and path in MAP_TERMS:
            if entry.get("license") != MAP_TERMS[path]:
                raise ValueError(f"{path} changed its reviewed map licence")
        elif entry.get("license") not in APPROVED:
            raise ValueError(f"{path} has a missing or unapproved licence ({entry.get('license')})")
        if not entry.get("resolved", "").startswith("https://registry.npmjs.org/"):
            raise ValueError(f"{path} must use a pinned npm registry release")
        if not entry.get("integrity", "").startswith("sha512-"):
            raise ValueError(f"{path} needs SHA-512 registry integrity metadata")
    return len(packages) - 1


def check_lock(name, content):
    digest = hashlib.sha256(content).hexdigest()
    if name == TRIAL and digest != TRIAL_SHA256:
        raise ValueError("review the changed Giro3D trial lock before accepting it")
    studio = name == STUDIO and digest == STUDIO_SHA256
    return verify(json.loads(content), map_lock=name == TRIAL or studio)


def main():
    paths = subprocess.check_output(["git", "ls-files", "-z", "*package-lock.json"])
    for name in paths.decode().split("\0"):
        if name:
            count = check_lock(name, Path(name).read_bytes())
            print(f"{name} passed for {count} dependency entries")


if __name__ == "__main__":
    main()

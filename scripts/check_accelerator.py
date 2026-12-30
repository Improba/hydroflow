"""Verify the reviewed CUDA dependency graph without loading native code in CI."""

from hashlib import sha256
from pathlib import Path
import tomllib

ROOT = Path(__file__).resolve().parents[1]
CUDA = ROOT / "accelerators/cuda"
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
# Review both files together with all-feature cargo metadata before changing these pins.
MANIFEST = "cce2ad1d1b271230207cf7ee07d466c58923f373b390cee164a78ec44b6c0c4d"
LOCK = "0f4bf6df07fc19d283a4bd6aae9b32f7941e01ede3b873cc8b442ff985ce2254"
# Only these releases fall outside the root licence traversal.
EXTRA = {
    ("bytemuck", "1.25.2", "95832e849adfb21180ccb6826a99da14e5d266ae5c2e668e1602cf234f153797"): "MIT",
}


def identity(package):
    return package["name"], package["version"], package["checksum"]


def check(manifest, lock, workspace, allowed):
    if sha256(manifest).hexdigest() != MANIFEST or sha256(lock).hexdigest() != LOCK:
        raise ValueError("review the changed CUDA dependencies and licence choices")
    for package in workspace:
        if package["name"] in {"hydroflow-gpu", "cudarc"}:
            raise ValueError("the root CPU workspace must not resolve the CUDA backend")
    shared = {identity(p) for p in workspace if p.get("source") == REGISTRY}
    packages = tomllib.loads(lock.decode())["package"]
    for package in packages:
        if "source" not in package and package["name"] in {
            "hydroflow-model", "hydroflow-engine", "hydroflow-gpu",
            "hydroflow-app", "hydroflow-geo", "hydroflow-store"
        }:
            continue
        if package.get("source") != REGISTRY:
            raise ValueError("unapproved CUDA dependency source")
        key = identity(package)
        if key in shared:
            continue
        if EXTRA.get(key) not in allowed:
            raise ValueError(f"{key[0]} {key[1]} requires CUDA dependency review")
    return len(packages)


if __name__ == "__main__":
    count = check(
        (CUDA / "Cargo.toml").read_bytes(),
        (CUDA / "Cargo.lock").read_bytes(),
        tomllib.loads((ROOT / "Cargo.lock").read_text())["package"],
        tomllib.loads((ROOT / "deny.toml").read_text())["licenses"]["allow"],
    )
    print(f"Checked {count} packages in the isolated accelerator lock")

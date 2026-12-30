"""Shared case keys and serialization for replay of the retained measurements."""

import hashlib
import json

A12 = "a12-onde-simple"
L10 = "l10-manufactured-vortex"
FIELDS = ("h", "qx", "qy")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(content):
    return hashlib.sha256(content).hexdigest()


def checked(content, expected, label):
    require(digest(content) == expected, f"SHA-256 mismatch for {label}")
    return content


def encode(data):
    return json.dumps(data, separators=(",", ":"), ensure_ascii=False, allow_nan=False).encode()


def run_id(method, short, grid):
    return f"{short}-{method}-{grid}"

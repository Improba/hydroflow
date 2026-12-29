"""Check the pinned TELEMAC outputs at the recorded intervals for the dry strip."""

from hashlib import sha256
import json
from pathlib import Path
import re
import struct
import sys

HERE = Path(__file__).resolve().parent
STEP = 1 / 128
N = 768
RECORD = 16 + 3 * (8 + 2005 * 8)


def verify(directory, name, axis):
    run = directory / f"a06-{axis}"
    result = json.loads((HERE / f"{name}.json").read_text())["cases"]["a06"]["axes"][axis]
    for path, digest in result["sha256"].items():
        if sha256((run / path).read_bytes()).hexdigest() != digest:
            raise ValueError(f"{name} {axis}: mismatched {path}")
    if name == "fixed":
        log = (run / "solver.log").read_text()
        steps = re.findall(r"RECOMMENDED TIME-STEP \(WITH CFL = 0.9\):\s+(\S+)", log)
        if [float(value) for value in steps] != [STEP] * N:
            raise ValueError("Check every CFL diagnostic")
    if result["solver_steps"] != N or result["stored_steps"] != N - (name == "variable"):
        raise ValueError("Unexpected count")
    data = (run / "result.slf").read_bytes()
    count = result["stored_steps"] + 1
    body = memoryview(data)[-count * RECORD:]
    for i in range(count):
        size, time, end = struct.unpack_from(">idi", body, i * RECORD)
        k = i + int(name == "variable" and i > 0)
        if (size, time, end) != (8, k * STEP, 8):
            raise ValueError(f"{name} {axis}: bad time at record {i}")
    return body


def compare(variable, fixed):
    if variable[:RECORD] != fixed[:RECORD] or variable[RECORD:] != fixed[2 * RECORD:]:
        raise ValueError("Mismatch at a shared timestamp")


if __name__ == "__main__":
    for direction in ("x", "y"):
        first = verify(Path(sys.argv[1]), "variable", direction)
        second = verify(Path(sys.argv[2]), "fixed", direction)
        compare(first, second)
        changed = bytearray(first)
        changed[2 * RECORD - 5] ^= 1
        try:
            compare(changed, second)
        except ValueError:
            print(f"{direction}: initial and 767 common updates match, single-byte fault rejected")
        else:
            raise RuntimeError("Missed altered depth")

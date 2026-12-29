"""Reproduce the finite-grid bound from case inputs and the reduced equations."""
import hashlib
import pathlib
import subprocess
import tempfile
import tomllib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[4]


def read(name, digest):
    data = (ROOT / name).read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"{name} has changed, recheck the proof assumptions")
    return data.decode()


def replay():
    read(
        "docs/science/models/shallow-water-2d.md",
        "9ae2cdbe7b46a347cc74104f2e302862e3b06d8a18f40de5070daf3690d8d6b7",
    )
    case = tomllib.loads(read(
        "validation/cases/a12-onde-simple/case.toml",
        "bb1a815b8eccaab30f8d46892b14691c9d4e42e17d5d17629b6dec64f1271a92",
    ))
    inputs = []
    for n, file in zip(case["setup"]["cells_along"], case["reference"]["files"], strict=True):
        lines = read(file["path"], file["sha256"]).splitlines()
        depths = [line.split(",")[1] for line in lines if not line.startswith("#")]
        if len(depths) != n:
            raise ValueError(file["path"])
        inputs.extend(depths)
    with tempfile.TemporaryDirectory() as work:
        target = pathlib.Path(work) / "enclose"
        subprocess.run(["g++", "-std=c++17", "-O2", "-Wall", "-ffp-contract=off", "-fno-fast-math",
                        HERE / "enclose.cpp", "-o", target], check=True)
        subprocess.run([target], input="\n".join(inputs), text=True, check=True, cwd=work)


if __name__ == "__main__":
    replay()

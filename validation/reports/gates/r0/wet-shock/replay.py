"""Reproduce the wet-shock calculation with the archived active-strip interval operators."""
from hashlib import sha256
from pathlib import Path
import subprocess
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]


def read(path, digest):
    data = path.read_bytes()
    if sha256(data).hexdigest() != digest:
        raise ValueError(f"{path} changed, review the calculation")
    return data.decode()


def source():
    code = read(
        HERE.parent / "order-certificate/enclose.cpp",
        "899077bc6493caeae9c74bdecf606b15763fb9dafb66ba216d333280c4ec76df",
    )
    # Reuse interval primitives, flux and characteristic propagation unchanged.
    operators = code[code.index("struct D {"):code.index("Pair certify")]
    code = code[:code.index(", end_time=")] + ";\n" + operators
    code = code.replace("require(v.mag()<63);", "const double radius=up(0x1p-52*v.mag());")
    code = code.replace("box(0x1p-47)", "box(radius)")
    # The final subtractions need the full state range for their relative
    # rounding allowances. The projected derivatives are assembled manually.
    code = code.replace("D(s.h)-D(w)", "s.input(false,0)-D(w)")
    code = code.replace("D(s.q)-D(w)", "s.input(true,0)-D(w)")
    if "D(s.h)" in code or "D(s.q)" in code:
        raise ValueError("state range substitution failed")
    return code + (HERE / "shock.cpp").read_text()


def replay():
    read(
        ROOT / "docs/science/models/shallow-water-2d.md",
        "9ae2cdbe7b46a347cc74104f2e302862e3b06d8a18f40de5070daf3690d8d6b7",
    )
    case = tomllib.loads(read(
        ROOT / "validation/cases/l01-convergence-ruptures/case.toml",
        "8378343bc526a914bc9becac62339e4ed5ae3b29d4542b604098461073fa0969",
    ))
    inputs = []
    for n, file in zip(case["setup"]["cells_along"], case["reference"]["files"][:5], strict=True):
        lines = read(ROOT / file["path"], file["sha256"]).splitlines()
        depths = [line.split(",")[1] for line in lines if not line.startswith("#")]
        if len(depths) != n:
            raise ValueError(file["path"])
        inputs.extend(depths)
    with tempfile.TemporaryDirectory() as work:
        path = Path(work) / "shock.cpp"
        path.write_text(source())
        target = path.with_suffix("")
        subprocess.run(["g++", "-std=c++17", "-O2", "-Wall", "-ffp-contract=off", "-fno-fast-math",
                        path, "-o", target], check=True)
        subprocess.run([target], input="\n".join(inputs), text=True, check=True, cwd=work)


if __name__ == "__main__":
    replay()

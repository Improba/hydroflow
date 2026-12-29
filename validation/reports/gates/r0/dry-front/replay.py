"""Enclose Ritter averages, depth errors and finite-grid slopes with rational arithmetic."""
from fractions import Fraction as Q
from hashlib import sha256
from math import ceil, floor, inf, isqrt, nextafter
from pathlib import Path
import subprocess
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
G, H = Q("9.81"), Q(".005")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read(path, digest):
    data = (ROOT / path).read_bytes()
    require(sha256(data).hexdigest() == digest, f"review changed file {path}")
    return data.decode()


def trajectory():
    scratch = ROOT / ".work"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=scratch) as work:
        exe = Path(work) / "trajectory"
        subprocess.run(["g++", "-std=c++20", "-O2", "-ffp-contract=off", "-fno-fast-math",
                        "-Wall", "-Wextra", HERE / "trajectory.cpp", "-o", exe], check=True)
        return iter(subprocess.check_output([exe], text=True, cwd=work).splitlines())


def root(x):
    k = 10**36
    i = isqrt(floor(x*k*k))
    a, b = Q(i, k), Q(i+1, k)
    require(a*a <= x < b*b, "root bracket")
    return a, b


def mean(c, x, dx):
    """Integrate the clipped Ritter profile at fixed wave speed."""
    head, tip = 5-6*c, 5+12*c
    a = min(x+dx, max(x, head))
    b = min(x+dx, max(x, tip))
    mass = (a-x)*c*c/G + ((tip-a)**3 - (tip-b)**3)/(27*G*36)
    return mass/dx


def outward(lo, hi):
    """Include exact values and binary64 rounding for one operation."""
    a, b = Q(nextafter(float(lo), -inf)), Q(nextafter(float(hi), inf))
    require(a <= lo <= hi <= b, "endpoint conversion")
    return a, b


def accumulate(total, h, ref, spacing):
    a, b = outward(h-ref[1], h-ref[0])
    low = max(0, a, -b)
    high = max(-a, b)
    p, q = outward(low*spacing[0], high*spacing[1])
    return outward(total[0]+p, total[1]+q)


def errors(n, raw, stream):
    dx = Q(10, n)
    spacing = outward(dx, dx)
    c, d = root(G*H)
    require(0 < 5-6*d < 5+12*d < 10, "wave outside domain")
    csv = [Q(line.split(",")[1]) for line in raw.splitlines() if not line.startswith("#")]
    require(len(csv) == n, "reference length")
    error = control = (Q(0), Q(0))
    gap = Q(0)
    for i, stored in enumerate(csv):
        lo, hi = mean(c, i*dx, dx), mean(d, i*dx, dx)
        left, right = outward(stored, stored)
        gap = max(gap, hi-left, right-lo)
        ref = min(lo, left), max(hi, right)
        h = Q(float.fromhex(next(stream)))
        require(h >= 0 and hi >= lo >= 0, "depth")
        error = accumulate(error, h, ref, spacing)
        control = accumulate(control, H if i < n//2 else Q(0), ref, spacing)
    require(error[0] > 0 and control[0] > 0, "positive error")
    return error, control, gap


def ratio(a, b):
    return outward(a[0]/b[1], a[1]/b[0])


def slope(bounds):
    low, high = bounds
    require(1 < low <= high < 2, "ratio outside (1,2)")
    l, h = Q(0), Q(1)
    left, right = (Q(1), Q(1)), (Q(2), Q(2))
    for _ in range(40):
        m = (l+h)/2
        a, b = root(left[0]*right[0])[0], root(left[1]*right[1])[1]
        if low > b:
            l, left = m, (a, b)
        elif high < a:
            h, right = m, (a, b)
        else:
            break
    return l, h


def decimal(x, upper=True, places=22):
    k = 10**places
    v = ceil(x*k) if upper else floor(x*k)
    return f"{v//k}.{v%k:0{places}d}"


def interval(bounds, places=22):
    return decimal(bounds[0], False, places) + " " + decimal(bounds[1], True, places)


def replay():
    read("docs/science/models/shallow-water-2d.md",
         "9ae2cdbe7b46a347cc74104f2e302862e3b06d8a18f40de5070daf3690d8d6b7")
    case = tomllib.loads(read("validation/cases/l01-convergence-ruptures/case.toml",
                             "8378343bc526a914bc9becac62339e4ed5ae3b29d4542b604098461073fa0969"))
    stream = trajectory()
    for x, token in zip((H, G, Q("1e-6"), Q(".9")), next(stream).split(), strict=True):
        y = float.fromhex(token)
        require(Q(nextafter(y, -inf))+Q(y) < 2*x < Q(y)+Q(nextafter(y, inf)), "constant rounding")
    print("midpoint, sign, binade, subnormal and square root controls passed")
    print("N steps verified_ops activations resets min_gap_m_rounded max_csv_gap_m E_low_m2 E_high_m2")
    records = []
    for n, file in zip(case["setup"]["cells_along"], case["reference"]["files"][5:], strict=True):
        count, *stats, nearest = next(stream).split()
        require(int(count) == n, "grid order")
        e, frozen, gap = errors(n, read(file["path"], file["sha256"]), stream)
        print(n, *stats, decimal(Q(float.fromhex(nearest)), False), decimal(gap), interval(e))
        records.append((n, e, frozen))
    require(next(stream, None) is None, "unexpected data")
    print("N 2N ratio_low ratio_high order_low order_high frozen_initial_ratio_upper")
    orders = []
    for (n, e, f), (m, g, h) in zip(records, records[1:]):
        r, broken = ratio(e, g), ratio(f, h)
        order = slope(r)
        require(order[0] > 0 and broken[1] < r[0], "separation")
        print(n, m, interval(r, 14), interval(order, 12), decimal(broken[1], True, 12))
        orders.append(order)
    require(orders[-1][1] < min(o[0] for o in orders[:-1]), "limiting pair")
    print("minimum", interval(orders[-1], 12))


if __name__ == "__main__":
    replay()

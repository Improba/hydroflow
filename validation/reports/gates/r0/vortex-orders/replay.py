"""Rational input, reference and order enclosures for the L10 arithmetic witness."""
from fractions import Fraction as Q
from functools import cache
from hashlib import sha256
from math import ceil, floor, inf, isqrt, nextafter
from pathlib import Path
import struct
import subprocess
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
HEADER = HERE.parent / "dry-front" / "dyadic.hpp"
GRAVITY = Q("9.81")
SCALE = 10**48


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read(path, digest):
    data = path.read_bytes()
    require(sha256(data).hexdigest() == digest, f"review changed file {path}")
    return data.decode()


def root(x):
    i = isqrt(floor(x*SCALE*SCALE))
    lo, hi = Q(i, SCALE), Q(i+1, SCALE)
    require(lo*lo <= x < hi*hi, "root bracket")
    return lo, hi


def times(a, b):
    p = [x*y for x in a for y in b]
    return min(p), max(p)


def atan_inverse(d):
    def term(k):
        return Q((-1)**k, (2*k+1)*d**(2*k+1))
    low = sum(map(term, range(40)))
    return low, low + term(40)


def pi():
    a, b = atan_inverse(5)
    c, d = atan_inverse(239)
    return Q(floor((16*a-4*d)*SCALE), SCALE), Q(ceil((16*b-4*c)*SCALE), SCALE)


@cache
def cosine(n, k):
    """cos(k*pi/(2*n)) for dyadic n."""
    k %= 4*n
    if k > 2*n:
        return cosine(n, 4*n-k)
    if k > n:
        a, b = cosine(n, 2*n-k)
        return -b, -a
    if k == 0 or k == n:
        value = Q(k == 0)
        return value, value
    a, b = cosine(n, 2*k)
    return root((1+a)/2)[0], root((1+b)/2)[1]


def nearest(bounds):
    low, high = bounds
    y = float(low)
    require(Q(nextafter(y, -inf))+Q(y) < 2*low <= 2*high < Q(y)+Q(nextafter(y, inf)),
            "ambiguous input rounding")
    return y


def samples(n):
    def sin(k):
        return cosine(n, n-k)

    a, b = pi()
    scale = times(times(sin(1), sin(2)), (2*n*n/(b*b), 2*n*n/(a*a)))
    u = times(root(GRAVITY), (Q(1, 5),)*2)
    projected = times(u, scale)
    for j in range(n):
        sy, cy = sin(4*j+2), cosine(n, 4*j+2)
        for i in range(n):
            sx, cx = sin(2*i+1), cosine(n, 2*i+1)
            x, y = times(sx, sx), times(sy, sy)
            bed = (-(4*x[1]+y[1])/200, -(4*x[0]+y[0])/200)
            qx = times(projected, times(sx, cy))
            qy = times(times(projected, times(cx, sy)), (Q(-1, 2),)*2)
            yield bed, qx, qy


def word(value):
    return str(struct.unpack(">Q", struct.pack(">d", value))[0])


def number(token):
    return Q(struct.unpack(">d", struct.pack(">Q", int(token)))[0])


def witness(grids):
    header = read(HEADER, "685242d217a744970bb93eee8a139e5f52f4683cef68e38347c161811c313875")
    inputs = [word(nearest((v, v))) for v in (GRAVITY, Q("1e-6"), Q(".9"))]
    for grid in grids:
        inputs.extend(word(nearest(x)) for cell in grid for x in cell)
    scratch = ROOT / ".work"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=scratch) as work:
        exe = Path(work) / "witness"
        (Path(work) / "dyadic.hpp").write_text(header)
        subprocess.run(["g++", "-std=c++20", "-O2", "-ffp-contract=off", "-fno-fast-math",
                        "-Wall", "-Wextra", "-I", work, HERE / "witness.cpp", "-o", exe], check=True)
        return iter(subprocess.check_output([exe], input="\n".join(inputs), text=True, cwd=work).split())


# Metric arithmetic adapted from the dry-front certificate.
def outward(a, b):
    low, high = Q(nextafter(float(a), -inf)), Q(nextafter(float(b), inf))
    require(low <= a <= b <= high, "endpoint conversion")
    return low, high


def accumulate(total, x, bounds, area):
    low, high = bounds
    rounded = Q(nearest(bounds))
    a, b = outward(x-max(high, rounded), x-min(low, rounded))
    p, q = outward(area*max(0, a, -b), area*max(-a, b))
    return outward(total[0]+p, total[1]+q)


def errors(n, refs, stream, label):
    count, steps, checked, least = [next(stream) for _ in range(4)]
    require(int(count) == n and len(refs) == n*n, "wrong grid size")
    totals = [(Q(0), Q(0))]*3
    for _, qx, qy in refs:
        for i, bounds in enumerate(((Q(1), Q(1)), qx, qy)):
            x = number(next(stream))
            totals[i] = accumulate(totals[i], x, bounds, Q(20, n)**2)
    require(all(a > 0 for a, _ in totals), "invalid order series")
    print(label, n, steps, checked, decimal(number(least), False))
    for key, value in zip(("h", "qx", "qy"), totals, strict=True):
        print("  ", key, interval(value))
    return totals


def ratio(a, b):
    require(0 < a[0] <= a[1] and 0 < b[0] <= b[1], "nonpositive error")
    return outward(a[0]/b[1], a[1]/b[0])


def slope(bounds):
    low, high = bounds
    require(Q(1, 4) <= low <= high <= 4, "ratio outside search range")
    l, h = Q(-2), Q(2)
    left, right = (Q(1, 4),)*2, (Q(4),)*2
    for _ in range(42):
        m = (l+h)/2
        a, b = root(left[0]*right[0])[0], root(left[1]*right[1])[1]
        if low > b:
            l, left = m, (a, b)
        elif high < a:
            h, right = m, (a, b)
        else:
            break
    return l, h


def decimal(x, upper, places=12):
    k = 10**places
    v = ceil(x*k) if upper else floor(x*k)
    return ("-" if v < 0 else "") + f"{abs(v)//k}.{abs(v)%k:0{places}d}"


def interval(bounds):
    return decimal(bounds[0], False) + " " + decimal(bounds[1], True)


def controls():
    try:
        ratio((0, 0), (1, 1))
    except ValueError:
        pass
    else:
        raise ValueError("accepted frozen rounded state")
    for x, y in ((1, 0), (2, 1), (Q(1, 2), -1)):
        lo, hi = slope((x, x))
        require(lo <= y <= hi, "logarithm control")
    # 3² > 2³ and 3⁵ < 2⁸. Test strict exclusion on each side of one.
    a, b = slope((3, 3))
    c, d = slope((Q(1, 3), Q(1, 3)))
    require(Q(3, 2) < a <= b < Q(8, 5) and Q(-8, 5) < c <= d < Q(-3, 2), "slope separation")


def replay():
    controls()
    case = tomllib.loads(read(ROOT / "validation/cases/l10-manufactured-vortex/case.toml",
                             "2b5e21fd7be1e2942402e43f1cacd8217a1157a65e28d99f5203d300d7fae1cc"))
    read(ROOT / case["model"], "9ae2cdbe7b46a347cc74104f2e302862e3b06d8a18f40de5070daf3690d8d6b7")
    for file in case["reference"]["files"]:
        read(ROOT / file["path"], file["sha256"])
    ns = case["setup"]["cells_per_side"]
    grids = [list(samples(n)) for n in ns]
    stream = witness(grids)
    print("rounding, zero error and logarithm controls passed")
    print("bed N steps verified_ops min_cell_depth_lower_m, followed by E_low E_high")
    series = {"curved": [], "flat": []}
    for n, grid in zip(ns, grids, strict=True):
        for label, totals in series.items():
            totals.append(errors(n, grid, stream, label))
    require(next(stream, None) is None, "unexpected data")
    print("bed field N 2N ratio_low ratio_high order_low order_high")
    minima = {}
    for label, totals in series.items():
        for i, field in enumerate(("h", "qx", "qy")):
            orders = []
            for n, e, f in zip(ns[:-1], totals[:-1], totals[1:], strict=True):
                r = ratio(e[i], f[i])
                order = slope(r)
                print(label, field, n, 2*n, interval(r), interval(order))
                orders.append(order)
            bounds = min(x for x, _ in orders), min(y for _, y in orders)
            if label == "curved":
                require(0 < orders[0][0] and orders[0][1] < orders[1][0], "limiting pair")
            minima[label, field] = bounds
            print("minimum", label, field, interval(bounds))
    for field in ("h", "qx", "qy"):
        require(minima["curved", field][0] > minima["flat", field][1], "flat control overlaps")


if __name__ == "__main__":
    replay()

"""Reproduce the exact hydrostatic transfer experiment with Python 3 and the standard library."""

import json
from fractions import Fraction as Q
from itertools import accumulate, product


G = Q(10)
ZERO = (0, 0, 0)


def require(condition, context):
    if not condition:
        raise AssertionError(context)


def difference(a, b):
    return tuple(x - y for x, y in zip(a, b))


def intervals(depths):
    top = Q(0)
    for d in depths:
        if d < 0:
            raise ValueError("negative thickness")
        yield top, top + d
        top += d


def transfer(layers, target):
    """Layers are (thickness, u, v) from bed up. Compute target means and within-layer covariance."""
    source = list(intervals(d for d, _, _ in layers))
    destination = list(intervals(target))
    if not source or not destination or source[-1][1] != destination[-1][1]:
        raise ValueError("expected two partitions of the same column")

    result = []
    xx = xy = yy = Q(0)
    for a, b in destination:
        if a == b:
            result.append((0, 0, 0))
            continue
        pieces = []
        for (c, e), (_, u, v) in zip(source, layers):
            width = min(b, e) - max(a, c)
            if width > 0:
                pieces.append((width, u, v))
        x = sum(w * u for w, u, v in pieces) / (b - a)
        y = sum(w * v for w, u, v in pieces) / (b - a)
        result.append((b - a, x, y))
        for w, u, v in pieces:
            xx += w * (u - x)**2
            xy += w * (u - x) * (v - y)
            yy += w * (v - y)**2
    return result, (xx, xy, yy)


def integrated(layers):
    """Independent integral of conserved state, hydrostatic tensor and horizontal kinetic energy."""
    h = sum(Q(d) for d, _, _ in layers)
    pressure = G * h**2 / 2
    qx = qy = xy = energy = Q(0)
    xx = yy = pressure
    for d, u, v in layers:
        qx += d * u
        qy += d * v
        xx += d * u**2
        xy += d * u * v
        yy += d * v**2
        energy += Q(d) * (u**2 + v**2) / 2
    return (h, qx, qy), (xx, xy, yy), energy


def psd(xx, xy, yy):
    return xx >= 0 and yy >= 0 and xx * yy >= xy**2


def fits(loss, budget, pressure_bound):
    """Sufficient bound for all unit normals. Unknown pressure change prevents certification."""
    if pressure_bound is None:
        return False
    if pressure_bound < 0 or budget < 0:
        raise ValueError("negative bound")
    xx, xy, yy = loss
    b = budget - pressure_bound
    return psd(b - xx, -xy, b - yy)


def audit(layers, target):
    result, loss = transfer(layers, target)
    state, tensor, energy = integrated(layers)
    new_state, new_tensor, new_energy = integrated(result)
    require(new_state == state, "mass or horizontal momentum")
    require(loss == difference(tensor, new_tensor), "momentum flux tensor")
    require(psd(*loss), "negative directional loss")
    require(2 * (energy - new_energy) == loss[0] + loss[2], "horizontal energy")
    require(transfer(result, target) == (result, ZERO), "idempotence")
    return result, loss


def exhaustive():
    """Compare with equal-volume samples, without using geometric overlap in the reference."""
    count = exact = 0
    for n in range(1, 7):
        grids = []
        for mask in product([False, True], repeat=n - 1):
            edges = [0] + [k for k, keep in enumerate(mask, 1) if keep] + [n]
            grids.append(list(difference(edges[1:], edges[:-1])))
        for grid in grids:
            source = [(d, k - 2, 1 - k**2) for k, d in enumerate(grid)]
            samples = [(u, v) for d, u, v in source for _ in range(d)]
            for target in grids:
                result, loss = audit(source, target)
                start = 0
                expected = []
                for stop in accumulate(target):
                    d = stop - start
                    u, v = zip(*samples[start:stop])
                    expected.append((d, Q(sum(u), d), Q(sum(v), d)))
                    start = stop
                require(result == expected, (source, target))
                nested = set(accumulate(grid)) <= set(accumulate(target))
                require(fits(loss, 0, 0) == nested, "each source edge has a jump")
                count += 1
                exact += nested
    return {"ordered_pairs": count, "zero_loss": exact}


def controls():
    source = [(1, 3, 1), (0, 700, 10), (1, 1, -3)]
    result, loss = audit(source, [2])
    require(result == [(2, 2, -1)] and loss == (2, 4, 8), "column-limit shear witness")
    # The rank-one tensor acts on (1,2) by multiplication by 10.
    require(fits(loss, 10, 0) and not fits(loss, 8, 0), "oblique direction")
    require(not fits(ZERO, 0, None), "pressure unknown")
    require(not fits(ZERO, 0, 6) and fits(ZERO, 6, 6), "column-limit pressure witness")
    uniform = [(1, 2, -1), (1, 2, -1), (1, 0, 3)]
    require(audit(uniform, [2, 0, 1])[1] == ZERO, "lossless merge of equal neighbours")
    require(audit(uniform, [1, Q(3, 2), Q(1, 4), Q(1, 4)])[1] != ZERO, "more layers can mix")
    for layers, target in [(source, [1]), (source, [-1, 3]), ([(-1, 0, 0), (3, 1, 1)], [2])]:
        try:
            transfer(layers, target)
        except ValueError:
            continue
        raise AssertionError("invalid geometry accepted")
    return {
        "collapse": {"state": integrated(result)[0], "defect": loss},
        "diagonal_only_at_8": max(loss[0], loss[2]) <= 8,
        "all_directions_at_8": fits(loss, 8, 0),
        "all_directions_at_10": fits(loss, 10, 0),
        "unknown_pressure_certified": fits(ZERO, 0, None),
    }


def fan(x, t):
    """Dry branch or interior of the frictionless fan, c0 = 5."""
    xi = Q(x) / t
    require(xi >= -5, "outside trial domain")
    if xi >= 10:
        return Q(0), Q(0)
    c = (10 - xi) / 3
    return c**2 / G, (5 + xi) * Q(2, 3)


def shoreline():
    records = []
    times = [(Q(1, 4), 0), (Q(2, 5), 0), (Q(1, 2), Q(2, 45)), (1, Q(2, 5))]
    for sign in [1, -1]:
        for t, depth in times[::sign]:
            h, u = fan(4, t)
            require(h == depth, "front depth")
            source = [(h / 2, sign * u, sign), (0, 900, -20), (h / 2, sign * u, -sign)]
            result, loss = audit(source, [h / 3, 0, 2 * h / 3])
            require(loss == (0, 0, h / 2), "wet or dry loss")
            if h == 0:
                require(result == [(0, 0, 0)] * 3, "dry placeholder leaked")
            records.append({"t": sign * t, "H": h, "qx": sign * h * u, "Dyy": loss[2]})
    return records


def switches():
    # Fractions of the water depth are material between switches in this particular flow.
    profile = [(Q(1, 2), 1), (Q(1, 2), -1)]
    cumulative = Q(0)
    budget = Q(1, 2)
    records = []
    for j in range(1, 9):
        a = Q(j)
        t, x = a**3, 10 * a**3 - 6 * a**2
        h, u = fan(x, t)
        require((h, u) == (Q(2, 5) / a**2, 10 - 4 / a), "material trajectory")
        source = [(h * fraction, u, v) for fraction, v in profile]
        cut = Q(1, 3) if j % 2 else Q(1, 2)
        result, loss = audit(source, [h * cut, h * (1 - cut)])
        profile = [(d / h, v) for d, _, v in result]
        cumulative += loss[2] / h
        state, tensor, energy = integrated(result)
        # Exact untransferred fan carries v = +/-1 at all times.
        reference = (h * u**2 + G * h**2 / 2, 0, h + G * h**2 / 2)
        require(state == (h, h * u, 0), "untransferred state")
        require(difference(reference, tensor) == (0, 0, h * cumulative), "accumulated flux")
        require(1 + u**2 - 2 * energy / h == cumulative, "accumulated energy per mass")
        require(cumulative == 1 - Q(1, 2)**j, "analytic attenuation")
        local_ok = fits(loss, h * budget, 0)
        history_ok = fits((0, 0, h * cumulative), h * budget, 0)
        require(local_ok and history_ok == (j == 1), "resetting the allowance must falsely accept")
        records.append({
            "switch": j, "t": t, "x": x, "H": h, "cut": cut,
            "step_Dyy_over_H": loss[2] / h, "total_Dyy_over_H": cumulative,
            "total_energy_loss_per_mass": cumulative / 2,
            "step_only_accepts": local_ok, "history_accepts": history_ok,
        })
    return records


if __name__ == "__main__":
    report = {
        "partitions": exhaustive(), "controls": controls(),
        "front": shoreline(), "forced_switches": switches(),
    }
    print(json.dumps(report, indent=2, default=str))

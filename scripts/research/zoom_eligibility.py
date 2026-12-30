"""Audit accepted D1 states and screen the entire synthetic strip for incoming waves."""

from math import fsum, isfinite, sqrt

import numpy as np


G = 9.81
CUTS = (128, 160)
ROUND = 128 * 2.0**-52


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def residual(a, b, updates, name, scale=1.):
    """Signed SI residual. Count both contributing clocks, excluding the leading 1."""
    limit = ROUND * (1 + updates) * max(1., abs(a), abs(b), scale)
    delta = a - b
    if not (isfinite(delta) and isfinite(scale) and isfinite(limit) and abs(delta) <= limit):
        raise ValueError(f"{name} residual {delta} exceeds {limit}")
    return delta


def bounds():
    drop = 2 * (1.5 - 1.15) * sqrt(G * (1.5 + 1.15) / (2 * 1.5 * 1.15))
    speed = 4.8 - sqrt(G * 1.5 * (1.5 + .95) / (2 * .95))
    require(drop > .7 and speed > 0, "incoming jump not ruled out")
    return dict(minimum_drop_m_s=drop, minimum_left_shock_speed_m_s=speed)


def primitive(cell):
    h, q, r = cell
    require(all(map(isfinite, cell)), "nonfinite state")
    require(h >= 0, "negative depth")
    return (h, q / h, r / h) if h > 1e-6 else (h, 0., 0.)


def margin(state):
    h, u, v = state
    require(all(map(isfinite, state)) and h >= 0, "invalid state")
    return u - sqrt(G * h) - .1 * sqrt(G * h)


def screen(state):
    require(state is not None, "missing bound")
    h, u, v = state
    safe = margin(state) > 0
    if h <= 1e-6:
        return "dry"
    if u < 0:
        return "reversal"
    if not safe:
        return "margin"
    if not (.95 <= h <= 1.15 and 4.8 <= u <= 5.5 and v == 0):
        return "envelope"
    return None


def coverage(faces, ny, dy):
    require(len(faces) == ny and dy * ny == 8, "missing span")
    for j, face in enumerate(faces):
        require((face.lo, face.hi) == (j * dy, (j + 1) * dy), "wrong width")


def clock(tr, truncated=False):
    require(tr.x0 in (0, *CUTS) and tr.y0 == 0 and tr.dx == tr.dy in (.25, 1)
            and tr.ny * tr.dy == 8 and tr.x0 + tr.nx * tr.dx in (208, 448)
            and tr.gravity == G and tr.dry_depth == 1e-6, "unexpected grid or physics")
    cuts = tuple(c for c in CUTS if c > tr.x0)
    require(tuple(tr.cuts) == cuts, "missing cut")
    t = 0.
    for i, step in enumerate(tr.steps, 1):
        require(i == step.index and step.start == t and t < step.end <= int(t) + 1
                and isfinite(step.dt) and step.dt > 0, "clock gap or duplicate")
        require(step.end == t + step.dt or step.dt == step.end - t, "unverified dt")
        t = step.end
    require(tr.steps and t == tr.final.time and tr.final.index == len(tr.steps)
            and (t == 36 and tr.refusal is None or
                 truncated and t < 36 and tr.refusal is not None), "incomplete clock")


def check_row(row, nx, adverse):
    h, q, r = [np.asarray(col) for col in (row.h, row.qx, row.qy)]
    require(all(col.shape == (nx,) and np.isfinite(col).all() for col in (h, q, r)),
            "incomplete or nonfinite row")
    require(h.min() >= 0, "negative depth")
    require(h.min() > 1e-6, "dry")
    u = q / h
    require(np.isfinite(u).all() and not r.any(), "invalid velocity")
    limits = tuple(map(float, (h.min(), h.max(), u.min(), u.max())))
    if not adverse:
        lo, hi, slow, fast = limits
        require(.95 <= lo and hi <= 1.15 and 4.8 <= slow and fast <= 5.5, "cell envelope")
    return limits


def cell(row, x):
    return float(row.h[x]), float(row.qx[x]), float(row.qy[x])


def wall_checks(tr, step):
    require(set(step.wall_fluxes) == {"south", "north"}, "missing wall")
    for name, row in (("south", step.state[0]), ("north", step.state[-1])):
        wall = step.wall_fluxes[name]
        # With v = 0 the mirror trace equals its adjacent state everywhere.
        for col in (wall.mass, wall.tangent):
            require(len(col) == tr.nx and not np.any(col), "leaking wall")
        p = .5 * G * np.asarray(row.h)**2
        for col in (wall.normal_left, wall.normal_right):
            value = np.asarray(col)
            scale = np.maximum(1., np.maximum(abs(value), p))
            require(len(col) == tr.nx and np.isfinite(value).all() and np.isfinite(p).all()
                    and np.all(abs(value - p) <= 2 * ROUND * scale), "wall pressure")


def upwind(face):
    """Decompose the applied flux and verify it independently against the wet trace."""
    h, u, v = face.trace_left or face.trace_right
    q, normal_l, normal_r, tangent = face.flux
    residual(q, h * u, 1, "mass")
    adv = h * u**2
    pressure = .5 * G * h**2
    for normal, source in zip((normal_l, normal_r), face.source, strict=True):
        residual(source, 0., 1, "source")
        residual(normal, fsum((adv, pressure, source)), 1, "normal")
    residual(tangent, h * u * v, 1, "tangent")
    return q, adv, pressure, tangent, face.source[0], normal_l


def states_at(face, key, row, column, refused):
    states = {}
    if key != "west":
        require(face.left == cell(row, column - 1), "left state mismatch")
        states["left"] = primitive(face.left)
    if key != "east":
        require(face.right == cell(row, column), "right state mismatch")
        states["right"] = primitive(face.right)
    for name in ("left", "right"):
        trace = getattr(face, "trace_" + name)
        interior = isinstance(key, int)
        required = interior or (name == "left" and key == "west" and not refused
                                or name == "right" and key == "east")
        if required:
            require(trace is not None, "missing bound")
        if trace is not None:
            states["trace_" + name] = trace
            if interior:
                for a, b in zip(trace, states[name], strict=True):
                    residual(a, b, 1, "flat reconstruction")
    return states


def outgoing_trace(key, x, states):
    if key == "east":
        expected, actual = states["left"], states["trace_right"]
    elif key == "west" and x == 0:
        expected, actual = (1., 5., 0.), states["trace_left"]
    else:
        return
    for a, b in zip(expected, actual, strict=True):
        residual(a, b, 1, "physical boundary")


class Refusals:
    """One volume per offending face interval and one duration per affected clock interval."""

    def __init__(self):
        self.first = self.first_margin = None
        self.duration = {}
        self.amounts = []

    def observe(self, t, j, face, states, step=None):
        reasons = {k: reason for k, s in states.items() if (reason := screen(s))}
        if not reasons:
            return
        if self.first is None:
            self.first = dict(time_s=t, south_row=j, reasons=reasons, states=states)
        if self.first_margin is None and any(margin(s) <= 0 for s in states.values()):
            self.first_margin = dict(time_s=t, south_row=j, states=states)
        if step is not None:
            self.duration[t] = step.end - t
            self.amounts.append(abs(face.flux[0]) * (face.hi - face.lo) * step.dt)

    def report(self, truncated=False):
        return dict(first=self.first, first_margin=self.first_margin,
                    affected_face_intervals=len(self.amounts),
                    duration_s=fsum(self.duration.values()), absolute_volume_m3=fsum(self.amounts),
                    lower_bound=truncated)


def investigate(tr, adverse=False):
    """Observe both adjacent cells, all traces and every accepted state including the last."""
    clock(tr, truncated=adverse)
    east = int(tr.x0 + tr.nx * tr.dx)
    if adverse:
        require(east == 208 and (tr.boundaries["west"], tr.boundaries["east"]) in (
                ("supercritical_inflow", "wall"), ("discharge", "level")), "adverse forcing")
    else:
        require(tr.boundaries["west"] == "supercritical_inflow"
                and tr.boundaries["east"] == "outflow", "outgoing forcing")
    positions = dict(west=int(tr.x0), east=east)
    positions.update({c: c for c in tr.cuts})
    incidents = {x: Refusals() for x in positions.values()}
    limits, minimum, headroom = [], float("inf"), float("inf")
    for item in (*tr.steps, tr.final):
        last = item is tr.final
        t = item.time if last else item.start
        require(len(item.state) == item.rows and item.rows in (1, tr.ny), "missing rows")
        limits.extend(check_row(row, tr.nx, adverse) for row in item.state)
        if not last:
            wall_checks(tr, item)
            require(isfinite(item.outflow_headroom) and item.outflow_headroom >= 0
                    and 0 <= item.outflow_cell < tr.nx * tr.ny, "D1 outflow bound")
            headroom = min(headroom, item.outflow_headroom)
        require(item.faces.keys() == positions.keys(), "missing section")
        for key, x in positions.items():
            faces = item.faces[key]
            coverage(faces, tr.ny, tr.dy)
            for j, face in enumerate(faces):
                row = item.state[j % item.rows]
                states = states_at(face, key, row, int((x-tr.x0)/tr.dx), last and tr.refusal)
                incidents[x].observe(t, j, face, states, None if last else item)
                minimum = min(minimum, *map(margin, states.values()))
                if not adverse:
                    outgoing_trace(key, x, states)
                if not last:
                    require(all(map(isfinite, (*face.flux, *face.source))), "nonfinite flux")
                    if not adverse:
                        upwind(face)
    refusals = {str(x): entry.report(tr.refusal is not None)
                for x, entry in incidents.items() if entry.first is not None}
    hmin, hmax, umin, umax = zip(*limits)
    return dict(eligible=not adverse and not refusals, refusals=refusals,
                minimum_outflow_headroom_m=headroom, minimum_margin_m_s=minimum,
                h_range_m=[min(hmin), max(hmax)], u_range_m_s=[min(umin), max(umax)],
                jump_bounds=bounds(), steps=len(tr.steps), end_s=tr.final.time)


def reflected(tr):
    if __package__:
        from .zoom_reference import arrival, wall
    else:
        from zoom_reference import arrival, wall
    clock(tr)
    require(tr.x0 == 0 and tr.nx * tr.dx == 208 and tr.boundaries["east"] == "wall",
            "wrong reflected grid")
    threshold = wall()["threshold"]
    reports = {}
    for c in CUTS:
        crossings = {}
        for step, after in zip(tr.steps, (*tr.steps[1:], tr.final), strict=True):
            faces = after.faces[c]
            coverage(faces, tr.ny, tr.dy)
            for j, face in enumerate(faces):
                if j not in crossings and face.right[0] > threshold:
                    require(margin(primitive(face.right)) <= 0, "undetected returning shock")
                    crossings[j] = arrival(c, tr.dx, step.end, step.dt)
        require(len(crossings) == tr.ny, "reflected wave missing")
        reports[str(c)] = [crossings[j] for j in range(tr.ny)]
    return reports


def local_loss(tr):
    clock(tr, truncated=True)
    require(tr.x0 in CUTS and tr.x0 + tr.nx * tr.dx == 208
            and tr.boundaries["east"] == "wall", "wrong local wall grid")
    losses = Refusals()
    for item in (*tr.steps, tr.final):
        last = item is tr.final
        t = item.time if last else item.start
        faces = item.faces["west"]
        coverage(faces, tr.ny, tr.dy)
        for j, face in enumerate(faces):
            losses.observe(t, j, face, dict(right=primitive(face.right)), None if last else item)
    require(losses.first_margin is not None, "local inlet return not detected")
    if (failure := tr.refusal) is not None:
        require(failure.side == "west" and failure.time == tr.final.time
                and failure.cell is not None and failure.cell % tr.nx == 0
                and 0 <= failure.cell < tr.nx * tr.ny
                and failure.state == tr.final.faces["west"][failure.cell // tr.nx].right
                and margin(primitive(failure.state)) <= 0, "unrelated abort")
    return losses.report(tr.refusal is not None)

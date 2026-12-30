"""Direct flux histories, held replay and conservation checks for the fixed strip."""

import hashlib
import json
from math import fsum, isfinite
from struct import pack

if __package__:
    from . import zoom_eligibility as physics
else:
    import zoom_eligibility as physics

CUTS, Refusals, clock, coverage = physics.CUTS, physics.Refusals, physics.clock, physics.coverage
require, residual, screen = physics.require, physics.residual, physics.screen
upwind, reflected = physics.upwind, physics.reflected


class Total:
    """Neumaier compensated prefix sum."""

    def __init__(self):
        self.main = self.tail = 0.

    def add(self, amount):
        new = self.main + amount
        if abs(self.main) >= abs(amount):
            self.tail += (self.main - new) + amount
        else:
            self.tail += (amount - new) + self.main
        self.main = new
        return new + self.tail


def applied(step, key):
    return fsum((face.hi - face.lo) * face.flux[0] * step.dt for face in step.faces[key])


def volumes(tr):
    """Timed publication uses actual dt on each grid, with both interface sides retained."""
    clock(tr)
    histories = {}
    for c in CUTS:
        if c < tr.x0:
            continue
        key = "west" if c == tr.x0 else c
        total, values = Total(), [0.]
        for step in tr.steps:
            coverage(step.faces[key], tr.ny, tr.dy)
            volume = total.add(applied(step, key))
            require(isfinite(volume), "nonfinite volume")
            if step.end == len(values):
                values.append(volume)
        require(len(values) == 37, "missing volume")
        histories[c] = values
    return histories


def uniform(faces, ny, dy):
    """Allow a full-side signal or lossless ledger reduction only after per-row checks."""
    coverage(faces, ny, dy)
    first = faces[0]
    for f in faces[1:]:
        require(f.left == first.left and f.right == first.right and f.flux == first.flux
                and f.source == first.source and f.trace_left == first.trace_left
                and f.trace_right == first.trace_right, "nonuniform face")
    return first


def history(tr, cut):
    clock(tr)
    require(tr.x0 == 0 and tr.dx == 1 and cut in tr.cuts, "wrong donor")
    for step in tr.steps:
        f = uniform(step.faces[cut], tr.ny, tr.dy)
        h, q = f.left[0], f.flux[0]
        require(isfinite(h) and isfinite(q) and h > 1e-6 and q > 0, "invalid donor")
        yield step.start, step.end, step.dt, h, q


def replay(tr, cut, subcritical=False):
    data = list(history(tr, cut))

    def signal(index):
        samples = [dict(time_s=s[0], value=s[index]) for s in data]
        return dict(series=dict(interpolation="hold", samples=samples))

    params = dict(inflow_m2_s=signal(4), tangent_m_s=dict(constant=0.))
    if subcritical:
        return dict(discharge=params)
    for _, _, _, h, q in data:
        require(screen((h, q / h, 0.)) is None, "unsafe projection")
    return dict(supercritical_inflow=dict(**params, depth_m=signal(3)))


def storage(tr, item, east):
    # The binary trace certifies identical copies when a single row is stored.
    columns = int((east - tr.x0) / tr.dx)
    require(0 < columns <= tr.nx and item.rows in (1, tr.ny)
            and item.rows == len(item.state), "incomplete storage")
    row_sum = fsum(fsum(row.h[:columns]) for row in item.state)
    return row_sum * (tr.ny // item.rows) * tr.dx * tr.dy


class Budget:
    """Close each prefix against storage, independently of reported D1 diagnostics."""

    def __init__(self, initial):
        self.initial, self.inlet, self.outlet = initial, Total(), Total()
        self.absolute_amounts = Total()
        self.worst = self.gross_in = self.gross_out = 0.

    def close(self, updates, stored, inlet, outlet):
        self.gross_in = self.inlet.add(inlet)
        self.gross_out = self.outlet.add(outlet)
        expected = fsum((self.initial, self.gross_in, -self.gross_out))
        scale = self.initial + self.absolute_amounts.add(abs(inlet) + abs(outlet))
        delta = residual(stored, expected, updates, "storage",
                         scale)
        self.worst = max(self.worst, abs(delta))
        self.last = stored

    def summary(self):
        return dict(initial_m3=self.initial, final_m3=self.last, max_abs_residual_m3=self.worst,
                    west_m3=self.gross_in, east_m3=self.gross_out)


def audit(tr, adverse=False):
    report = physics.investigate(tr, adverse)
    budgets = {}
    # South and north have individually verified zero mass flux at every column.
    for key in ("east", *tr.cuts):
        x = key if key != "east" else tr.x0 + tr.nx * tr.dx
        budget = Budget(storage(tr, tr.steps[0], x))
        for step, after in zip(tr.steps, (*tr.steps[1:], tr.final), strict=True):
            budget.close(step.index, storage(tr, after, x),
                         applied(step, "west"), applied(step, key))
        budgets[str(key)] = budget.summary()
    return dict(**report, budgets=budgets)


def paired(donor, receiver, cut, truncated=False):
    clock(donor)
    clock(receiver, truncated)
    require(donor.x0 == 0 and donor.dx == 1 and cut in CUTS and receiver.x0 == cut
            and receiver.dx == .25 and donor.nx == cut + receiver.nx * .25, "wrong pairing")
    idx = 0
    for local in receiver.steps:
        if local.start == donor.steps[idx].end:
            idx += 1
        upstream = donor.steps[idx]
        require(upstream.start <= local.start < local.end <= upstream.end, "missed donor knot")
        removed = uniform(upstream.faces[cut], donor.ny, donor.dy)
        admitted = uniform(local.faces["west"], receiver.ny, receiver.dy)
        yield upstream, local, removed, admitted


def discharge(donor, receiver, cut):
    """Check discharge alone on the subcritical challenge."""
    for tr in (donor, receiver):
        require(tr.boundaries["west"] == "discharge" and tr.boundaries["east"] == "level",
                "expected discharge alone and downstream stage")
    worst = 0.
    for upstream, local, f, g in paired(donor, receiver, cut):
        worst = max(worst, abs(residual(f.flux[0], g.flux[0], 2, "subcritical replay")))
    return dict(max_abs_q_error_m2_s=worst, intervals=len(receiver.steps))


def local_loss(receiver, donor=None):
    """Require the return at the local inlet, even when D1 refuses the next step."""
    result = physics.local_loss(receiver)
    if donor is not None:
        for _, _, f, g in paired(donor, receiver, receiver.x0, truncated=True):
            projected(f, g)
            residual(f.flux[0], g.flux[0], 2, "uniform discharge replay")
        result["verified_inlet_intervals"] = len(receiver.steps)
    return result


def portions(a, b):
    """Actual dt prorated by the overlap fraction of each accepted clock span."""
    start, stop = max(a[0], b[0]), min(a[1], b[1])
    require(stop > start, "empty intersection")
    return tuple(s[2] * ((stop - start) / (s[1] - s[0])) for s in (a, b))


COMPONENTS = ("mass", "advection", "pressure", "tangent", "source", "normal")


def interval(name, p, q, width, end, dt_a, dt_b):
    a, b = p * width * dt_a, q * width * dt_b
    scale = width * max(1., end) * max(abs(p), abs(q))
    return a, b, residual(a, b, 2, name, scale)


class Ledger:
    """One repeated subface, one repeated donor span or the entire channel width."""

    def __init__(self, width):
        self.width = width
        self.hash = hashlib.sha256()
        self.totals = [(Total(), Total()) for _ in COMPONENTS]
        self.max_interval = [0.] * len(COMPONENTS)
        self.max_prefix = [0.] * len(COMPONENTS)

    def push(self, end, updates, removed, admitted, dt_a, dt_b):
        pairs = zip(COMPONENTS, self.totals, removed, admitted, strict=True)
        for k, (name, (out, into), p, q) in enumerate(pairs):
            a, b, diff = interval(name, p, q, self.width, end, dt_a, dt_b)
            # Outgoing flux components are nonnegative or identically zero.
            running = residual(out.add(a), into.add(b), updates, "prefix " + name)
            self.max_interval[k] = max(self.max_interval[k], abs(diff))
            self.max_prefix[k] = max(self.max_prefix[k], abs(running))
            self.hash.update(pack("<5d", end, a, b, diff, running))
            yield name, a, b, diff, running

    def summary(self):
        return dict(interval_max_abs=dict(zip(COMPONENTS, self.max_interval)),
                    prefix_max_abs=dict(zip(COMPONENTS, self.max_prefix)),
                    history_sha256=self.hash.hexdigest())


def projected(f, g):
    expected = f.left[0], f.flux[0] / f.left[0], 0.
    require(screen(expected) is None and screen(g.trace_left) is None, "unsafe projection")
    for p, q in zip(expected, g.trace_left, strict=True):
        residual(p, q, 2, "projected trace")


def transfer(donor, receiver, cut, emit=None):
    """Recreate all ledger rows by providing emit(end_s, width_m, records) to this function.

    The repeated rows for widths .25 and 1 are identical at all offsets j*width by
    the exact row checks in paired(). Each component record contains removed,
    admitted, interval residual and prefix residual in SI, in this order.
    """
    east = donor.nx
    initial = storage(donor, donor.steps[0], cut) + storage(receiver, receiver.steps[0], east)
    budget = Budget(initial)
    ledgers = [Ledger(w) for w in (.25, 1., 8.)]
    section_out = Total()
    for a, b, f, g in paired(donor, receiver, cut):
        # The last substep at a knot uses the left limit. The next one uses
        # the right limit, including even the shortest representable change.
        projected(f, g)
        times = portions((a.start, a.end, a.dt), (b.start, b.end, b.dt))
        removed, admitted = upwind(f), upwind(g)
        for ledger in ledgers:
            records = list(ledger.push(b.end, a.index + b.index, removed, admitted, *times))
            if emit is not None:
                emit(b.end, ledger.width, records)
        exterior = section_out.add(applied(b, "east"))
        if b.end == a.end:
            donor_after = donor.steps[a.index] if b.end < 36 else donor.final
            local_after = receiver.steps[b.index] if b.end < 36 else receiver.final
            stored = storage(donor, donor_after, cut) + storage(receiver, local_after, east)
            budget.close(a.index + b.index, stored, applied(a, "west"), exterior)
            section_out = Total()
    projected(f, uniform(receiver.final.faces["west"], receiver.ny, receiver.dy))
    return dict(composite=budget.summary(), intersections=len(receiver.steps) * receiver.ny,
                by_width_m={str(x.width): x.summary() for x in ledgers})


def rotated(rows):
    # Every integer second is an exact endpoint, including the wrap cut at 35 s.
    # Rotate the two pieces separately to avoid cancelling small early times.
    pivot = next(i for i, row in enumerate(rows) if row[0] == 35.)
    output = []
    for group, shift in ((rows[pivot:], -35.), (rows[:pivot], 1.)):
        for t, end, dt, h, q in group:
            output.append((t + shift, end + shift, dt, h, q))
    return output


def fingerprint(rows):
    raw = json.dumps(rows, separators=(",", ":"), allow_nan=False).encode()
    return hashlib.sha256(raw).hexdigest(), json.loads(raw)


def challenge(original, mutated):
    # Serialize and verify the replacement's own fresh hash before the physical check.
    digest, rows = fingerprint(mutated)
    require(fingerprint(rows)[0] == digest and digest != fingerprint(original)[0],
            "mutation digest")
    i = j = 0
    t = 0.
    fault, duration, volume = None, [], []
    while i < len(original) and j < len(rows):
        a, b = original[i], rows[j]
        stop = min(a[1], b[1])
        require(max(a[0], b[0]) == t and stop > t, "mutation gap or duplicate")
        dt, local_dt = portions(a, b)
        p, q = a[4], b[4]
        try:
            interval("mass", p, q, .25, stop, dt, local_dt)
        except ValueError as exc:
            if fault is None:
                fault = dict(south_row=0, time_s=t, reason=str(exc))
            duration.append(stop - t)
            volume.append(8 * abs(q) * local_dt)
        i += a[1] == stop
        j += b[1] == stop
        t = stop
    require(i == len(original) and j == len(rows) and t == 36., "mutation incomplete")
    require(fault is not None, "undetected mutation")
    return dict(first=fault, duration_s=fsum(duration), absolute_volume_m3=fsum(volume),
                affected_face_intervals=32*len(volume), history_sha256=digest, lower_bound=False)


def mutations(donor, cut):
    rows = list(history(donor, cut))
    i = max(range(len(rows)), key=lambda j: rows[j][4])
    raised = rows.copy()
    raised[i] = (*rows[i][:4], 1.01 * rows[i][4])
    shifted = rotated(rows)
    def volume(samples, elapsed=False):
        return fsum(8 * (end-start if elapsed else dt) * q for start, end, dt, h, q in samples)

    updates = len(rows) + len(shifted)
    delta = residual(volume(shifted), volume(rows), updates, "rotation volume")
    held = residual(volume(shifted, True), volume(rows, True), updates, "held volume")
    return dict(original_sha256=fingerprint(rows)[0], first_peak_step=i + 1,
                raised=challenge(rows, raised), shifted=challenge(rows, shifted),
                rotated_volume_difference_m3=delta, held_volume_difference_m3=held)


def controls():
    """Faults must hit a specific guard, including the zero-demand rest operator."""
    from math import sqrt
    from types import SimpleNamespace as Record
    G, bounds, primitive = physics.G, physics.bounds, physics.primitive

    answer = {"bounds": bounds()}

    def reject(name, reason, operation):
        try:
            operation()
        except ValueError as exc:
            require(reason in str(exc), f"{name}: wrong guard {exc}")
            answer[name] = str(exc)
            return
        raise ValueError(f"{name} escaped {reason}")

    reject("missing_bound", "missing bound", lambda: screen(None))
    reject("negative", "negative depth", lambda: primitive((-.1, 0., 0.)))
    reject("perturbed_storage", "storage", lambda: Budget(1.).close(1, 1.01, 5., 5.))
    reject("wrong_width", "wrong width",
           lambda: coverage([Record(lo=float(j), hi=j+.99) for j in range(8)], 8, 1.))
    prototype = Record(dx=1., dy=1., x0=0., y0=0., nx=448, ny=8,
                       gravity=G, dry_depth=1e-6, cuts=CUTS,
                       final=Record(time=36., index=36), refusal=None)
    steps = [Record(start=float(i), end=i+1., index=i+1, dt=1.) for i in range(36)]
    prototype.steps = steps
    clock(prototype)
    for name, changes in (("gap", []), ("duplicate", [steps[2], steps[2]])):
        prototype.steps = steps[:2] + changes + steps[3:]
        reject(name, "gap or duplicate", lambda: clock(prototype))

    far = 5 - 3 * sqrt(5*G/8) + 8 * sqrt(G)
    ambient = (1., 5., 0.)
    require(screen(ambient) is None and far > 1.1 * sqrt(36*G), "jump endpoints")
    for name, right, reason in (
            ("dry_mismatch", (0., 0., 0.), "dry"),
            ("reversal", (1., -5., 0.), "reversal"),
            ("drowned", (2., 2.5, 0.), "margin"),
            ("incoming_jump", (36., far, 0.), "envelope"),
            ("hidden_face", (1., 1., 0.), "margin")):
        incidents = Refusals()
        for step in steps[:3]:
            for j in range(32):
                bad = j == 13 and step.index == 2
                states = dict(left=ambient, right=right if bad else ambient)
                f = Record(lo=j/4, hi=(j+1)/4, flux=(5., 0., 0., 0.))
                incidents.observe(step.start, j, f, states, step)
        got = incidents.report()
        require(got["first"]["reasons"] == {"right": reason}
                and got["first"]["south_row"] == 13 and got["first"]["time_s"] == 1.
                and got["duration_s"] == 1. and got["absolute_volume_m3"] == 1.25, name)
        answer[name] = got
    require(screen((1., (31*5+1)/32, 0.)) is None, "mean should hide the single face")

    def operator(h, q):
        normal = q*q/h + G*h*h/2
        return upwind(Record(trace_left=(h, q/h, 0.), source=(0., 0.),
                             flux=(q, normal, normal, 0.)))

    rest = operator(1., 0.)
    answer["rest"] = list(Ledger(.25).push(1., 2, rest, rest, 1., 1.))
    reject("datum", "pressure", lambda: list(Ledger(.25).push(
        1., 2, rest, operator(.99, 0.), 1., 1.)))
    a, b, m = (operator(1., q) for q in (5., 6., 5.5))
    answer["mass_difference"] = residual(a[0] + b[0], 2*m[0], 4, "mean mass")
    reject("mean", "advection", lambda: residual(a[1] + b[1], 2*m[1], 4, "advection"))
    return answer

"""Configure and read lossless fixed-zoom traces from the disposable D1 build."""

from collections.abc import Sequence
from dataclasses import dataclass
import hashlib
import mmap
from pathlib import Path
import runpy
import struct
import sys


def trace_env(path):
    """Environment addition for a fresh trace path in a CLI worker."""
    return {"HYDROFLOW_ZOOM_TRACE": str(Path(path).resolve())}


def _patch():
    script = Path(__file__).with_name("zoom_trace") / "patch.py"
    return runpy.run_path(str(script))


def patch_bytes(clone):
    """Deterministic patch bytes for the pinned commit in the given clone."""
    return _patch()["patch_bytes"](clone)


def instrument_clone(clone):
    """Patch the clean disposable checkout and return the applied diff bytes."""
    return _patch()["instrument"](clone)


@dataclass(frozen=True, slots=True)
class Face:
    lo: float
    hi: float
    left: tuple | None
    right: tuple | None
    trace_left: tuple | None
    trace_right: tuple | None
    flux: tuple | None
    source: tuple = (0., 0.)


@dataclass(frozen=True, slots=True)
class StateRow:
    h: Sequence
    qx: Sequence
    qy: Sequence


@dataclass(frozen=True, slots=True)
class WallFlux:
    mass: Sequence
    normal_left: Sequence
    normal_right: Sequence
    tangent: Sequence


@dataclass(frozen=True, slots=True)
class Step:
    index: int
    start: float
    end: float
    dt: float
    outflow_headroom: float
    outflow_cell: int
    rows: int
    faces: dict
    state: tuple | None
    wall_fluxes: dict | None


@dataclass(frozen=True, slots=True)
class Final:
    index: int
    time: float
    rows: int
    faces: dict
    state: tuple | None


@dataclass(frozen=True, slots=True)
class Refusal:
    index: int
    time: float
    side: str | None
    cell: int | None
    state: tuple | None
    reason: str


@dataclass(frozen=True, slots=True)
class History:
    run_id: str
    study_sha256: str
    sha256: str
    nx: int
    ny: int
    dx: float
    dy: float
    x0: float
    y0: float
    gravity: float
    dry_depth: float
    boundaries: dict
    cuts: tuple
    steps: tuple
    final: Final
    refusal: Refusal | None


class Constant(Sequence):
    """An exactly constant binary64 field without materializing repeated values."""

    def __init__(self, value, count):
        self.value = value
        self.count = count

    def __len__(self):
        return self.count

    def __getitem__(self, index):
        if isinstance(index, slice):
            return Constant(self.value, len(range(self.count)[index]))
        range(self.count)[index]
        return self.value

    def __iter__(self):
        from itertools import repeat

        return repeat(self.value, self.count)


class Reader:
    def __init__(self, source):
        self.source = source
        self.offset = 0

    def take(self, length):
        offset = self.offset
        self.offset += length
        if self.offset > len(self.source):
            raise ValueError(f"truncated trace at {offset}")
        return offset

    def raw(self, length):
        start = self.take(length)
        return self.source[start:start + length]

    def read(self, fmt):
        return fmt.unpack_from(self.source, self.take(fmt.size))

    def byte(self):
        return self.source[self.take(1)]

    def uint(self):
        return self.read(U32)[0]

    def string(self):
        return self.raw(self.uint()).decode("utf-8")

    def options(self, fmt):
        flag = self.byte()
        if flag > 1:
            raise ValueError("invalid trace option")
        return self.read(fmt) if flag else None

    def field(self, nx, include, prev=()):
        flag = self.byte()
        if flag == 0:
            start = self.take(nx * 8)
            if not include:
                return None
            if sys.byteorder == "little":
                return memoryview(self.source)[start:start + nx * 8].cast("d")
            return struct.unpack_from(f"<{nx}d", self.source, start)
        if flag == 1:
            value, = self.read(REAL)
            return Constant(value, nx) if include else None
        if flag == 2:
            index = self.byte()
            if index < len(prev):
                return prev[index]
        raise ValueError("invalid trace field encoding")

    def state(self, nx, ny, include):
        rows = self.uint()
        if rows not in (1, ny):
            raise ValueError("invalid proof of state rows")
        fields = (tuple(self.field(nx, include) for _ in range(3)) for _ in range(rows))
        state = tuple(StateRow(*row) for row in fields)
        return rows, state if include else None

    def faces(self, ny, spans, keys, terminal):
        result = {}
        for key in keys:
            count = self.uint()
            if count not in (1, ny):
                raise ValueError("invalid proof of face rows")
            values = []
            for _ in range(count):
                states = tuple(self.options(VEC3) for _ in range(4))
                flux = self.options(VEC4)
                if (flux is None) != terminal:
                    raise ValueError("invalid applied flux record")
                values.append((*states, flux))
            if count == 1:
                values *= ny
            result[key] = tuple(Face(lo, hi, *row) for (lo, hi), row in zip(spans, values, strict=True))
        return result

    def walls(self, nx, include):
        fields = []
        for _ in range(8):
            fields.append(self.field(nx, include, prev=fields))
        if include:
            return dict(south=WallFlux(*fields[:4]), north=WallFlux(*fields[4:]))
        return None


U32 = struct.Struct("<I")
REAL = struct.Struct("<d")
VEC3 = struct.Struct("<3d")
VEC4 = struct.Struct("<4d")
GRID = struct.Struct("<6d")
STEP = struct.Struct("<Q4dI")
FINAL = struct.Struct("<Qd")
SIDE = ("west", "east", "south", "north")
BOUNDARY = ("wall", "outflow", "supercritical_inflow", "discharge", "level")


def read_history(path, *, include_state=True, include_walls=True):
    """Read closed trace bytes, optionally skipping dense fields for timed extraction."""
    with open(path, "rb") as file:
        source = mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ)
    r = Reader(source)
    if r.raw(8) != b"HFZOOM1\0":
        raise ValueError("unknown zoom trace format")
    nx, ny = r.read(struct.Struct("<2I"))
    dx, dy, x0, y0, gravity, dry_depth = r.read(GRID)
    if not (0 < nx <= 1792 and 0 < ny <= 32):
        raise ValueError("invalid zoom dimensions")
    boundaries = dict(south="wall", north="wall")
    for key in ("west", "east"):
        kind = r.byte()
        if kind >= len(BOUNDARY):
            raise ValueError("invalid boundary kind")
        boundaries[key] = BOUNDARY[kind]
    run, study = r.string(), r.string()
    if not run or len(study) != 64 or set(study) - set("0123456789abcdef"):
        raise ValueError("incomplete trace identities")
    cuts = tuple(r.uint() for _ in range(r.byte()))
    if cuts not in ((), (160,), (128, 160)):
        raise ValueError("invalid interior cuts")
    spans = tuple((y0 + j * dy, y0 + (j + 1) * dy) for j in range(ny))
    keys = ("west", *cuts, "east")
    steps = []
    tag = r.byte()
    while tag == ord("S"):
        clock = r.read(STEP)
        rows, state = r.state(nx, ny, include_state)
        faces = r.faces(ny, spans, keys, terminal=False)
        walls = r.walls(nx, include_walls)
        steps.append(Step(*clock, rows, faces, state, walls))
        tag = r.byte()
    if tag != ord("F"):
        raise ValueError("missing final trace")
    index, time = r.read(FINAL)
    rows, state = r.state(nx, ny, include_state)
    faces = r.faces(ny, spans, keys, terminal=True)
    final = Final(index, time, rows, faces, state)
    status = r.byte()
    refusal = None
    if status == ord("R"):
        side = r.byte()
        if side == 255:
            side, cell, value = None, None, None
        elif side < len(SIDE):
            side, cell, value = SIDE[side], r.uint(), r.read(VEC3)
        else:
            raise ValueError("invalid refusing side")
        refusal = Refusal(index + 1, time, side, cell, value, r.string())
    elif status != ord("C"):
        raise ValueError("missing trace status")
    if r.offset != len(source):
        raise ValueError("trailing trace bytes")
    digest = hashlib.sha256(source).hexdigest()
    return History(run, study, digest, nx, ny, dx, dy, x0, y0, gravity, dry_depth,
                   boundaries, cuts, tuple(steps), final, refusal)

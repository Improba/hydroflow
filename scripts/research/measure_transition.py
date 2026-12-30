"""Run the preregistered one-face energy screen. Never evolve a mixed state."""

import argparse
import hashlib
import json
from pathlib import Path
import platform
import subprocess
import sys

import flint
from flint import arb
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))

import transition_certificate as cert
from transition_checks import EndpointAudit, HistoryAudit, beta_check, local_row_tests, require

DESIGN = "381ac988f37688605d37fa2c14b78b7f1295f698"
BITS = 160


def inputs(pin):
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()

    require(pin == git("rev-parse", "HEAD") and not git("status", "--porcelain", "-uall"),
            "use the full pinned revision in a clean checkout")
    git("merge-base", "--is-ancestor", DESIGN, pin)
    controls = [
        "docs/science/" + stem + ".md" for stem in
        ("transition-bound", "packet-spacing", "distant-cost", "wave-junction")
    ] + [
        "validation/reports/research/" + stem + ".json" for stem in
        ("spacing-reference", "distant-qualification", "distant-cost")
    ] + [
        "scripts/research/" + stem + ".py" for stem in
        ("spacing_reference", "spacing_scoring", "distant_observations", "distant_oracle")
    ]
    git("diff", "--exit-code", DESIGN, pin, "--", *controls)
    files = controls + [f"scripts/research/{name}.py" for name in
                        ("transition_certificate", "transition_checks", "measure_transition")]
    return {path: hashlib.sha256((ROOT / path).read_bytes()).hexdigest() for path in files}


def scalar_controls(modes):
    for shear in (None, 0.125, -0.5):
        try:
            cert.screen(modes, shear=shear)
        except ValueError:
            continue
        raise ValueError(f"invalid shear accepted: {shear}")
    rows = {}
    for value, verdict in ((1, "satisfied"), (2, "satisfied"), (3, "strict_violation")):
        early = cert.early_test(arb(1), arb(value), 4, arb(4))
        final = cert.necessary_test(arb(1), [arb(value)]*4, arb(4))
        require(early["relation"] == final["relation"] == verdict, "threshold control")
        rows[str(value)] = verdict
    return dict(zero_shear_required=True, early_and_full_cut_at_two=rows)


def serialize(value):
    if isinstance(value, arb):
        require(value.is_finite(), "nonfinite enclosure")
        return value.str(35, radius=True)
    raise TypeError(type(value).__name__)


def run(record):
    cert.configure_precision(BITS)
    modes = cert.build_modes()
    require(len(modes) == 111 and tuple(cert.score_steps()) == tuple(range(3840, 7169, 4)),
            "wrong modal support or sampling")
    require(all(m.a.is_finite() and m.a > 0 for m in modes), "invalid modal weights")
    require(cert.norm([arb("0 +/- 1e-40"), arb(1)]).contains(1), "zero-crossing square")
    record["scalar_controls"] = scalar_controls(modes)
    record["weak_form"] = local_row_tests()
    record["observation"] = beta_check()
    endpoint, history = EndpointAudit(), HistoryAudit()
    result = cert.screen(modes, shear=0, on_endpoint=endpoint, on_history=history)
    require(flint.ctx.prec == BITS, "unexpected precision change")
    step = result["stop_step"]
    require(endpoint.last == step and 0 < step <= 7168, "trajectory coverage")
    require(set(history.errors) == {"near", "far"}, "missing probe")
    record["binary64_max_errors_in_band_units"] = dict(
        face=endpoint.error, increment=endpoint.delta_error, histories=history.errors)
    record["remaining_scored_saves"] = sum(n >= step for n in cert.score_steps())
    record["completed_endpoints"] = step + 1
    record["screen"] = result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pin", required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    record = dict(design=DESIGN, pin=args.pin, sha256=inputs(args.pin),
                  python=platform.python_version(), numpy=np.__version__,
                  python_flint=flint.__version__, precision_bits=BITS,
                  scope="Sufficient energy certificate only. No mixed evolution or cost evidence.",
                  complete=False)
    with args.output.open("x") as stream:
        try:
            run(record)
            require(record["sha256"] == inputs(args.pin), "changed source during screen")
            record["complete"] = True
        except Exception as exc:
            record["failure"] = str(exc)
            raise
        finally:
            print(json.dumps(record, sort_keys=True, indent=2, allow_nan=False, default=serialize),
                  file=stream)


if __name__ == "__main__":
    main()

"""Check the mixed solver's all-one and all-cubic controls against Q12-E."""

import json
from hashlib import sha256
from pathlib import Path

import numpy as np

if __package__:
    from . import distant_oracle as oracle, mixed_score as check
else:
    import distant_oracle as oracle
    import mixed_score as check


BASELINE = check.s.REFERENCE.with_name("distant-qualification.json")
BASELINE_HASH = "ff9ec7fd16d1c3a358ff35659510b080624d356f3a8e43d8121c58a34e0d08e4"


def verify_cells(measured, expected, start):
    """Check all three native fields over the full domain, regardless of probe position."""
    return {
        name: check.enforce_error(measured[:, i], expected[:, i], f"uniform native {name}",
                                  scale=check.obs.A, offset=start)
        for i, name in enumerate(("eta", "q", "p"))
    }


def modal_fault_controls():
    _, modes = oracle.oracle("one", shear=0.)
    lo, hi = check.SAVES - 2, check.SAVES
    correct = oracle.cells(modes, lo, hi)
    corrupt = correct.copy()
    corrupt[-1, 0, 27] += 1e-6
    wrong_branch = oracle.cells(oracle.missing_branch("one", shear=0.), lo, hi)
    wrong_pressure = oracle.cells(oracle.wrong_pressure("one", shear=0.), lo, hi)
    return {
        name: check.refused(lambda: verify_cells(wrong, correct, lo))
        for name, wrong in (("late_off_probe", corrupt), ("missing_temporal_branch", wrong_branch),
                            ("midpoint_instead_of_endpoint_pressure", wrong_pressure))
    }


def initial_faces(case, audit, faces):
    columns = 1 if case == "one" else 2
    n = check.obs.N
    mask = audit / "mask.bin"
    check.require(mask.stat().st_size == n and np.all(np.fromfile(mask, dtype="u1") == columns),
                  "wrong uniform degree mask")
    shape = (7169, n + 1, 2)
    coefficients = audit / "psi.bin"
    check.require(coefficients.stat().st_size == 8 * np.prod(shape), "wrong audit psi length")
    initial = np.memmap(coefficients, dtype="<f8", mode="r", shape=shape)[0]
    check.require(initial[0].tobytes() == initial[-1].tobytes(), "uniform launch seam differs")
    if columns == 1:
        check.require(np.all(initial[:, 1] == 0.), "nonzero absent uniform shape at launch")
    return check.enforce_error(initial[:, :columns], faces, "uniform face launch", scale=check.obs.A)


def modal_histories(modes):
    """Evaluate every save directly from the independent Q12-E discrete modes."""
    k = (np.pi / 256) * np.r_[6:36, 72:153]
    kh = k / 32
    speed = np.sqrt(np.tanh(k) / k)
    inverse_cell_average = kh / np.sin(kh)
    histories = {}
    for name, x in check.replay.PROBES.items():
        phase = np.exp(1j * k * (x - 10)) * inverse_cell_average / check.obs.A
        eta, q, p = [(field @ phase).real for field in modes]
        projected = (modes[1] @ (phase / speed)).real
        histories[name] = dict(eta=eta, q=q, p=p, right=(eta + projected) / 2, left=(eta - projected) / 2)
    return histories


def verify(case: str, output: Path, audit: Path, *, history_path: Path | None = None) -> dict:
    check.require(case in ("one", "cubic"), "expected a uniform one or cubic control")
    check.require_controls()
    source = BASELINE.read_bytes()
    check.require(sha256(source).hexdigest() == BASELINE_HASH, "unexpected Q12-E qualification digest")
    prior = json.loads(source)
    check.require(prior["complete"] is True, "incomplete Q12-E qualification")
    archived = prior["records"][case]["scores"]["probes"]
    faces, modes = oracle.oracle(case, shear=0.)
    launch = initial_faces(case, audit, faces)
    native = check.read_trace(output)
    maxima = {}
    for lo in range(0, check.SAVES, 32):
        hi = min(lo + 32, check.SAVES)
        check.update_maxima(maxima, verify_cells(native[lo:hi], oracle.cells(modes, lo, hi), lo))
    history_path = audit / "histories.json" if history_path is None else history_path
    score = check.score(output, history_path)
    history = json.loads(history_path.read_text(encoding="utf-8"))
    modal = modal_histories(modes)
    measured = {name: {field: np.array(values, dtype=np.float64) for field, values in row.items()}
                for name, row in history["native"].items()}
    modal_errors = check.compare_histories(measured, modal, "Q12-E discrete modal history")
    target = check.replay.airy()
    modal_scores, score_errors = {}, {}
    expect_pass = {"near": case == "cubic", "far": True}
    for name in check.s.PROBES:
        cropped = {key: values[check.FIRST:] for key, values in modal[name].items()}
        modal_scores[name] = check.replay.passage(name, cropped, target[name])
        score_errors[name] = {
            "modal_vs_native": check.compare_scores(score["probes"][name], modal_scores[name],
                                                     f"{case} {name} discrete modal scores"),
            "q12e_vs_native": check.compare_scores(score["probes"][name], archived[name],
                                                    f"{case} {name} Q12-E scores"),
        }
        check.require(score["probes"][name]["passed"] is expect_pass[name],
                      f"unexpected {case} {name} gate outcome")
    return {
        **score, "case": case, "verified": True, "q12e_qualification_sha256": BASELINE_HASH,
        "initial_face_error": launch, "cell_errors": maxima, "modal_history_errors": modal_errors,
        "modal_scores": modal_scores, "uniform_score_errors": score_errors,
    }

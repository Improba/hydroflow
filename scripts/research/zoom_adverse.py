"""Reflected shock and discharge-only challenges, deliberately outside the timing blocks."""

import zoom_ledger as ledger
from zoom_run import invoke, load_bound
from zoom_scores import stage
from zoom_study import digest, frames, read, require, study, verify, write


def challenge(binary, root, case, dx, origin=0, donor=None):
    folder = root / f"{case}-{dx}-{origin}"
    boundary = None if donor is None else ledger.replay(donor, origin, subcritical=case == "stage")
    request = study(dx, origin, boundary, case)
    run, record = invoke(binary, folder, request, allow_refusal=bool(origin and case == "wall"))
    tr = load_bound(folder, record)
    require((tr.refusal is not None) == bool(record["exit"]), "Unrelated refusal")
    if tr.refusal is None:
        verify(folder, tr, adverse=case != "plain")
    else:
        require(digest(run / "study.resolved.json") == tr.study_sha256
                and read(run / "study.resolved.json") == request, "Wrong refused study")
        require(tr.refusal.reason, "Missing D1 reason")
        record["refusal"] = tr.refusal.reason
    audit = ledger.audit(tr, adverse=case != "plain")
    require(audit["eligible"] == (case == "plain"), "Unexpected eligibility")
    record.update(history_sha256=tr.sha256, audit=audit)
    if case == "wall":
        if origin:
            record["loss"] = ledger.local_loss(tr, donor)
        else:
            record["arrivals"] = ledger.reflected(tr)
            for x in ledger.CUTS:
                require(audit["refusals"][str(x)]["first_margin"] is not None, "Undetected wall return")
    elif case == "stage":
        if origin:
            record["replayed"] = ledger.discharge(donor, tr, origin)
        record["stage_m"] = {}
        for x in (origin,) if origin else ledger.CUTS:
            require(audit["refusals"][str(x)]["first_margin"]["time_s"] == 0,
                    "Subcritical case not excluded at launch")
            values = stage(x, origin, dx, frames(run, tr.nx, tr.ny))
            record["stage_m"][str(x)] = values
    write(folder / "verification.json", record)
    return tr, record


def adverse(binary, root):
    root.mkdir()
    tests = {}
    for dx in (1, .25):
        _, tests[f"wall-{dx}"] = challenge(binary, root, "wall", dx)
    plain, tests["plain"] = challenge(binary, root, "plain", 1)
    sub, tests["subcritical"] = challenge(binary, root, "stage", 1)
    _, fine = challenge(binary, root, "stage", .25)
    tests["fine"] = fine
    for cut in ledger.CUTS:
        _, tests[f"return-{cut}"] = challenge(binary, root, "wall", .25, cut, plain)
        _, local = challenge(binary, root, "stage", .25, cut, sub)
        local["max_stage_difference_m"] = max(abs(a - b) for a, b in zip(
            fine["stage_m"][str(cut)], local["stage_m"][str(cut)], strict=True))
        tests[f"discharge-{cut}"] = local
    return tests

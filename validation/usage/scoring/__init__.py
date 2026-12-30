"""Executor-side scoring of isolated usability observations, independent of Studio."""
import math
import re
import tomllib
from collections import Counter
from decimal import Decimal
from pathlib import Path

from .evidence import derive, dry_fixture, preflight, require

__all__ = ["aggregate", "dry_fixture", "preflight", "score"]
PROTOCOL = tomllib.loads((Path(__file__).parents[1] / "protocol.toml").read_text())


def matches(actual, expected):
    if isinstance(expected, list):
        return (type(actual) is list and all(type(x) is str for x in actual)
                and sorted(actual) == sorted(expected))
    if type(actual) is not type(expected):
        return False
    if isinstance(expected, str) and expected.endswith(" m"):
        if not re.fullmatch(r"[+-]?[0-9]{1,309}\.[0-9]{2} m", actual):
            return False
        return Decimal(actual[:-2]) == Decimal(expected[:-2])
    return actual == expected


def count(value):
    require(type(value) is int and value >= 0, "invalid count")
    return value


def observations(mission, attempt):
    actions = count(attempt["actions"])
    elapsed = attempt["elapsed_seconds"]
    require(type(elapsed) in (float, int) and math.isfinite(elapsed) and elapsed >= 0, "invalid elapsed time")
    gestures = attempt.get("gestures", [])
    require(isinstance(gestures, list) and len(gestures) == actions, "incomplete action log")
    route = []
    for gesture in gestures:
        screen = gesture["screen"]
        if not route or route[-1] != screen:
            route.append(screen)
    limits = PROTOCOL["observations"]
    notes = attempt.get("notes", {})
    keys = ("help_requests", "expressed_doubts", "unfamiliar_words", "error_messages")
    require(all(isinstance(notes.get(k, []), list) for k in keys), "invalid observation list")
    return {
        "actions": actions,
        "elapsed_seconds": elapsed,
        "difficulty": actions >= limits["action_ratio"] * len(mission["reference_path"]),
        "backtracks": sum(a == c for a, c in zip(route, route[2:])),
        "undos": sum(g.get("undo") is True for g in gestures),
        "revisited_screens": sorted(k for k, n in Counter(route).items() if n >= limits["revisit_count"]),
        "ineffective_clicks": sum(g["kind"] == "click" and g["ineffective"] is True for g in gestures),
        "failed_requests": count(attempt["failed_requests"]),
        **{k: notes.get(k, []) for k in keys},
    }


def score(mission, attempt, fixture, state):
    """A missing record, late submission or unverified archive cannot produce a success."""
    require(mission["id"] == attempt["mission_id"], "wrong mission")
    metrics = observations(mission, attempt)
    status = attempt["status"]
    budget = mission["budget"]
    exhausted = (metrics["actions"] >= budget["actions"] or metrics["elapsed_seconds"] >= budget["seconds"]
                 or status == "budget_exhausted")
    errors = count(attempt["console_errors"])
    answers = attempt.get("answers", [])
    require(isinstance(answers, list), "answers must be ordered")
    result = {
        "mission_id": mission["id"], "tester": attempt["tester"], "repeat": attempt["repeat"],
        "status": status, "metrics": metrics, "console_errors": errors, "success": False,
        "synthetic": fixture.get("synthetic") is not False,
        "abandoned": exhausted or status == "tester_abandoned", "wrong_readings": 0,
        "reason": status, "unverified": False, "missed": [],
    }
    if attempt.get("trace_error"):
        result.update(unverified=True, reason="trace_error")
        return result
    if status == "unexecuted":
        return result
    if exhausted:
        result["reason"] = "budget_exhausted"
        return result
    if status not in {"submitted", "tester_abandoned", "execution_error"}:
        raise ValueError("unrecognized attempt status")
    if status != "submitted":
        return result
    if mission["kind"] == "reference" and state.get("example_exposed") is False:
        result.update(reason="example_unavailable")
        return result
    try:
        preflight(mission, fixture)
        expected = derive(mission, fixture, state)
    except ValueError as exc:
        result.update(unverified=True, reason=str(exc))
        return result
    missed = [q["id"] for i, (q, target) in enumerate(zip(mission["questions"], expected, strict=True))
              if i >= len(answers) or not matches(answers[i], target)]
    if len(answers) > len(expected):
        missed.append("unexpected_answer")
    result.update(missed=missed, wrong_readings=len(missed))
    if missed:
        result["reason"] = "incorrect_or_missing_answer"
    elif errors:
        result["reason"] = "console_error"
    else:
        result.update(success=True, reason="verified")
    return result


def identity(tester):
    return tester["tier"], tester["provider"], tester["model"]


def aggregate(rows, mission_ids, testers):
    """Report each model separately. An incomplete schedule cannot satisfy a batch."""
    exe = PROTOCOL["execution"]
    rule = PROTOCOL["mandatory"]
    repeats = exe["passes_per_model_per_mission"]
    require(len(testers) == exe["main_models"] + 1 and len({identity(t)[1:] for t in testers}) == len(testers)
            and Counter(t["tier"] for t in testers) == {"main": exe["main_models"], "small": 1},
            "wrong tester panel")
    require(PROTOCOL["review"] == "approved", "protocol review outstanding")
    require(mission_ids in exe["public_batches"], "unregistered public batch")
    scheduled = {(key, identity(t), r) for key in mission_ids for t in testers for r in range(1, repeats + 1)}
    keys = {(r["mission_id"], identity(r["tester"]), r["repeat"]) for r in rows}
    require(keys == scheduled and len(rows) == len(keys) <= exe["max_passes_per_execution"],
            "missing, duplicate or unplanned attempt")
    gaps = {}
    panel = []
    warnings = []
    by_task = {}
    for task in mission_ids:
        by_task[task] = []
        for tester in testers:
            group = [r for r in rows if r["mission_id"] == task and identity(r["tester"]) == identity(tester)]
            successes = sum(r["success"] for r in group)
            by_task[task].append({"tester": tester, "attempts": len(group), "successes": successes,
                                  "abandoned": sum(r["abandoned"] for r in group),
                                  "reasons": dict(Counter(r["reason"] for r in group))})
            if task == "first-study" and tester["tier"] == "main":
                panel.append(successes >= rule["reference_successes_per_main_model"])
        small = next(r["successes"] for r in by_task[task] if r["tester"]["tier"] == "small")
        main = [r["successes"] for r in by_task[task] if r["tester"]["tier"] == "main"]
        gaps[task] = [n - small for n in main]
        if small < repeats and min(main) == repeats:
            warnings.append(task)
    wrong = sum(r["wrong_readings"] for r in rows)
    errors = sum(r["console_errors"] for r in rows)
    incomplete = sum(r["status"] in ("unexecuted", "execution_error") or r["unverified"] for r in rows)
    synthetic = any(r["synthetic"] for r in rows)
    return {
        "attempts": len(rows), "missions": by_task, "small_model_only_failures": warnings,
        "main_minus_small_successes": gaps,
        "wrong_readings": wrong, "console_errors": errors, "incomplete": incomplete, "synthetic": synthetic,
        "passed": (not synthetic and not incomplete and all(panel)
                   and wrong <= rule["max_wrong_readings"]
                   and errors <= rule["max_unhandled_console_errors"]),
    }

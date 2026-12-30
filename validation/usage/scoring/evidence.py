"""Reduce executor-only records. Displayed numbers and tester claims are never inputs."""
import hashlib
import json
import re
from copy import deepcopy
from decimal import Decimal, ROUND_HALF_UP, localcontext
from pathlib import Path


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def digest(value):
    canonical = json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False)
    return hashlib.sha256(canonical.encode()).hexdigest()


def dry_fixture():
    """Synthetic runner check only. No live archive or qualification claim."""
    source = Path(__file__).resolve().parents[2] / "reports/gates/r0/fixture-controls/fixtures.json"
    data = json.loads(source.read_text())["valid"]
    pins = {}
    runs = {}
    for label in ("original", "copy"):
        run = data[label]
        run.update(schema_version=1, study_schema=1, study_id=label, inventory_verified=True)
        run["inputs"].update(terrain="r0", settings="fixed", conditions="fixed")
        run["mask"].update(version=1, source="synthetic", registered=True)
        run["river_bed"] = {"origin": "assumed"}
        pins[label] = pin(run)
        runs[label] = run
    document = {"name": "Original", "inputs": deepcopy(runs["original"]["inputs"])}
    return {
        "schema_version": 1, "synthetic": True, "original_document_digest": digest(document),
        "sampling_s": data["sampling_s"], "period_s": data["period_s"], "probe": data["probe"],
        "pins": pins, "reference": {"runs": runs, "original_study": document},
    }


def pin(run):
    """Build the manifest from the prepared source, never from a tester-generated result."""
    return dict(study_id=run["study_id"], inputs_digest=digest(run["inputs"]),
                study_digest=digest([run["study_id"], run["inputs"]]), run_id=run["id"])


def number(n):
    require(type(n) in (float, int, Decimal), "non-numeric sample")
    v = Decimal(str(n))
    require(v.is_finite() and (not v or -324 <= v.adjusted() <= 308), "invalid sample")
    return v


def rounded(value):
    with localcontext() as ctx:
        ctx.prec = 700
        return value.quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)


def covers(box, point):
    west, south, east, north = map(number, box)
    require(west < east and south < north, "invalid coverage")
    x, y = map(number, point)
    return west <= x <= east and south <= y <= north


def bridge(fixture, run):
    probe = fixture["probe"]
    require(probe["id"] == "bridge" and probe["crs"], "invalid bridge identifier")
    require(run["probe"] == probe and run["unit"] == "m", "wrong probe or unit")
    mask = run.get("mask")
    require(mask and mask["run_id"] == run["id"] and mask["crs"] == probe["crs"]
            and mask["version"] == 1 and mask["source"] and mask["registered"] is True
            and mask["period_s"] == fixture["period_s"] and covers(mask["coverage"], probe["xy"])
            and isinstance(mask["excluded"], list), "unverified mask")
    for box in mask["excluded"]:
        require(not covers(box, probe["xy"]), "excluded probe")
    times = [number(t) for t, _ in run["series"]]
    require(len(times) >= 2 and times == list(map(number, fixture["sampling_s"]))
            and [times[0], times[-1]] == list(map(number, fixture["period_s"]))
            and all(a < b for a, b in zip(times, times[1:])), "incomplete sampling")
    depths = [number(d) for _, d in run["series"]]
    require(min(depths) >= 0, "negative depth")
    return max(depths)


def validate_run(run, pin_record, quality, fresh, *, state="completed"):
    require(type(run["schema_version"]) is int and run["schema_version"] == 1
            and type(run["study_schema"]) is int and run["study_schema"] == 1, "unsupported record")
    require(run["state"] == state and run["quality"] == quality
            and run["inventory_verified"] is True and run["id"], "inadmissible archive")
    require({"terrain", "bed", "conditions", "settings"} <= run["inputs"].keys(), "missing input")
    current = pin(run)
    for field in ("study_id", "inputs_digest", "study_digest"):
        require(current[field] == pin_record[field], f"unexpected {field}")
    require((current["run_id"] != pin_record["run_id"]) == fresh, "wrong archive identity")


def derive(mission, fixture, state, *, preparing=False):
    """Verify normalized archive exports and derive expected answers in question order."""
    try:
        return _derive(mission, fixture, state, preparing)
    except (KeyError, TypeError, IndexError, ArithmeticError, AttributeError) as error:
        raise ValueError(f"invalid or missing evidence: {error}") from error


def _derive(mission, fixture, state, preparing):
    require(type(fixture["schema_version"]) is int and fixture["schema_version"] == 1, "fixture schema")
    checks = mission["checks"]
    kind = mission["kind"]
    runs = state["runs"]
    required = checks.get("archives_valid", ["original"])
    expected = {}
    for label in required:
        run = runs[label]
        fresh = not preparing and kind in ("reference", "recovery")
        if kind == "quality" and fixture.get("synthetic") is False:
            # A finalized archive can record a solver failure. Keep the actual
            # application status and distinguish this case from any other error.
            validate_run(run, fixture["pins"][label], "unconverged", fresh, state="failed")
            require(run["raw_state"] == "failed" and run["raw_quality"] == "unconverged"
                    and type(run["step_count"]) is int and type(run["step_limit"]) is int
                    and run["step_count"] == run["step_limit"] == 100_000
                    and run["failed_check"] == "accepted_step_limit",
                    "missing evidence of an exhausted hydraulic step budget")
        else:
            quality = "failed" if kind == "quality" else "passed"
            validate_run(run, fixture["pins"][label], quality, fresh)
    if checks.get("original_unchanged"):
        require(isinstance(state["original_study"], dict) and state["original_study"]
                and digest(state["original_study"]) == fixture["original_document_digest"],
                "source changed")
    if kind in ("reference", "compare", "read"):
        peak = bridge(fixture, runs["original"])
        expected["original.bridge.depth_peak"] = f"{rounded(peak)} m"
    if kind in ("reference", "compare"):
        a, b = runs["original"], runs["copy"]
        require(a["id"] != b["id"] and a["study_id"] != b["study_id"], "duplicate runs or studies")
        left, right = a["inputs"], b["inputs"]
        require(left.keys() == right.keys(), "missing keys")
        changed = sorted(k for k in left if digest(left[k]) != digest(right[k]))
        require(changed == checks["changed_inputs"] == ["incoming_flow"], "physical changes")
        other = bridge(fixture, b)
        require(rounded(peak) != rounded(other), "ambiguous winner")
        expected["comparison.changed_inputs"] = changed
        expected["comparison.bridge.deeper_study"] = "original" if peak > other else "copy"
        with localcontext() as ctx:
            ctx.prec = 700
            expected["comparison.bridge.peak_difference"] = f"{rounded(other - peak)} m"
    if kind == "quality":
        check = runs["original"]["failed_check"]
        require(check and check == fixture["failed_check"], "wrong quality control")
        expected.update({"quality.reliable": False, "quality.failed_check": check})
    if kind == "provenance":
        origin = runs["original"]["river_bed"]["origin"]
        require(origin == fixture["bed_origin"] == "assumed", "bed provenance")
        expected["original.river_bed.origin"] = origin
    if kind == "recovery":
        cause = state["rejection"]["missing_field"]
        terrain = runs["corrected"]["inputs"]["terrain"]
        name = terrain["file_name"]
        require(re.fullmatch(r"[a-f0-9]{64}", terrain["sha256"])
                and terrain["sha256"] == fixture["corrected_sha256"], "incorrect terrain bytes")
        require(cause and cause == fixture["missing_field"] and name
                and name == fixture["corrected_file"], "unexpected rejection or corrected terrain")
        expected.update({"rejection.missing_field": cause, "corrected.terrain.file_name": name})
    if not preparing and "observed_in_order" in checks:
        require(isinstance(state["events"], list), "event log missing")
        stream = iter(state["events"])
        for event in checks["observed_in_order"]:
            require(event in stream, f"missing event: {event}")
    return [expected[q["expected"]] for q in mission["questions"]]


def preflight(mission, fixture):
    return derive(mission, fixture, fixture.get("reference", {}), preparing=True)

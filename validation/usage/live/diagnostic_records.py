"""Reduce archived bed provenance and numerical quality diagnostics."""

from archive import physical_inputs, require

FAILED_CHECK = "accepted_step_limit"
STEP_LIMIT = 100_000


def bed_source(archive):
    bed = archive.manifest["terrain_metadata"]["bed"]
    require(bed["kind"] == "assumption" and bed["description"], "unverified assumed bed provenance")
    return archive.normalized(physical_inputs(archive.study)) | {
        "river_bed": {"origin": "assumed", "record": bed},
    }


def quality(archive):
    manifest = archive.manifest
    steps = archive.diagnostics["step_count"]
    explanation = f"stop time not reached after {STEP_LIMIT} steps"
    require(steps == STEP_LIMIT and 0 < archive.diagnostics["elapsed_s"] < archive.duration
            and any(explanation in warning for warning in manifest["warnings"])
            and any(explanation in event.get("warning", "") for event in archive.events),
            "missing accepted-step budget failure")
    record = archive.normalized(physical_inputs(archive.study), unconverged=True)
    return record | {
        "failed_check": FAILED_CHECK, "raw_state": manifest["state"], "raw_quality": "unconverged",
        "step_count": steps, "step_limit": STEP_LIMIT,
    }

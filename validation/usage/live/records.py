"""Prepare and capture the five public archive-based Studio missions."""

import argparse
import csv
import json
import sys
from subprocess import TimeoutExpired
from datetime import datetime, timezone
from decimal import Decimal, ROUND_HALF_UP
from pathlib import Path

from archive import Archive, digest, json_value, physical_inputs, published
from archive import read_json, require, run_study, sha256, write_json
from bridge_archive import description, reading
from diagnostic_records import FAILED_CHECK, bed_source, quality
from fixture_inputs import bridge_sources, identity, original_document, quality_source
from series_exports import save_series_export, verify_series_file

MISSIONS = ("first-study", "bridge-peak", "compare-depths", "bed-source", "review-quality")
FIXTURE = "fixture.json"
CHECKSUM = "fixture.sha256"
EVIDENCE_ERRORS = (
    ValueError, KeyError, TypeError, OSError, ArithmeticError, IndexError, EOFError,
    csv.Error, TimeoutExpired,
)


def prepare_studies(mission_id, directory):
    if mission_id == "review-quality":
        return quality_source(directory), {"failed_check": FAILED_CHECK}
    pair = mission_id in ("first-study", "compare-depths")
    copy_name = "Fictional bridge tutorial, variant" if mission_id == "compare-depths" else "Reduced"
    studies = bridge_sources(directory, pair=pair, copy_name=copy_name)
    if mission_id == "bed-source":
        return studies, {"bed_origin": "assumed"}
    return studies, description(studies["original"])


def normalize(mission_id, archive, fixture, label):
    if mission_id == "review-quality":
        return quality(archive)
    if mission_id == "bed-source":
        return bed_source(archive)
    editable_copy = mission_id == "first-study" and label == "copy"
    study_id = identity(archive.study) if editable_copy else archive.study_sha
    record = archive.normalized(physical_inputs(archive.study), study_id=study_id)
    return record | reading(archive, fixture)


def expected_pin(study_id, inputs, run_id):
    return {"study_id": study_id, "inputs_digest": digest(inputs), "study_digest": digest([study_id, inputs]),
            "run_id": run_id}


def check_inputs(record, pin):
    current = expected_pin(record["study_id"], record["inputs"], record["id"])
    for key in ("study_id", "inputs_digest", "study_digest"):
        require(current[key] == pin[key], f"{record['id']}: unexpected {key}")


def check_pair(runs):
    a, b = runs["original"], runs["copy"]
    require(a["id"] != b["id"] and a["study_id"] != b["study_id"], "duplicate runs or studies")
    left, right = a["inputs"], b["inputs"]
    require(left.keys() == right.keys(), "missing physical inputs")
    require([key for key in left if digest(left[key]) != digest(right[key])] == ["incoming_flow"],
            "bridge pair must differ only in incoming_flow")
    peaks = [Decimal(str(max(depth for _, depth in record["series"]))) for record in (a, b)]
    cent = Decimal("0.01")
    rounded = [peak.quantize(cent, rounding=ROUND_HALF_UP) for peak in peaks]
    require(rounded[0] != rounded[1], "ambiguous rounded bridge peaks")


def preflight(mission_id, directory):
    require(directory.is_dir() and not directory.is_symlink() and not any(directory.iterdir()),
            "preflight requires a new empty fixture directory")
    studies, specification = prepare_studies(mission_id, directory)
    source_dir = directory / "studies"
    run_root = directory / "runs"
    export_dir = directory / "exports"
    source_dir.mkdir()
    run_root.mkdir()
    export_dir.mkdir()
    pins, reference_runs, manifests, quality_labels = {}, {}, {}, {}
    for label, study in studies.items():
        path = source_dir / f"{label}.json"
        write_json(path, study)
        expected = physical_inputs(study)
        archive = run_study(run_root, path)
        require(not archive.manifest["inputs"], "expected inline inputs for the reference study")
        require(digest(archive.study) == digest(study), "reference archive does not resolve the pinned study")
        editable_copy = mission_id == "first-study" and label == "copy"
        study_id = identity(study) if editable_copy else archive.study_sha
        pins[label] = expected_pin(study_id, expected, archive.id)
        record = normalize(mission_id, archive, specification, label)
        require(archive.raw_quality == record.get("raw_quality", "complete"), "unexpected raw CLI quality")
        quality_labels[label] = archive.raw_quality
        check_inputs(record, pins[label])
        save_series_export(export_dir, label, archive, record)
        reference_runs[label] = record
        manifests[label] = sha256(archive.path / "manifest.json")
    if "copy" in studies:
        check_pair(reference_runs)

    source_files = sorted((directory / "sources").iterdir()) + sorted(source_dir.iterdir())
    source_files += sorted(export_dir.iterdir())
    fixture = {
        "schema_version": 1, "synthetic": False, "mission_id": mission_id, "pins": pins,
        "reference": {"runs": reference_runs}, "reference_manifest_sha256": manifests,
        "reference_cli_quality": quality_labels,
        "file_sha256": {path.relative_to(directory).as_posix(): sha256(path) for path in source_files},
        **specification,
    }
    if mission_id == "first-study":
        document = json_value(studies["original"])
        fixture["reference"]["original_study"] = document
        fixture["original_document_digest"] = digest(document)
        fixture["fresh_after"] = datetime.now(timezone.utc).isoformat()
    write_json(directory / FIXTURE, fixture)
    (directory / CHECKSUM).write_text(sha256(directory / FIXTURE) + "\n", encoding="ascii")
    return fixture


def open_fixture(mission_id, directory):
    path = directory / FIXTURE
    require(sha256(path) == (directory / CHECKSUM).read_text(encoding="ascii").strip(),
            "fixture manifest digest changed")
    fixture = read_json(path)
    require(fixture["mission_id"] == mission_id, "wrong fixture mission")
    for relative, expected in fixture["file_sha256"].items():
        file = directory / relative
        require(file.is_file() and not file.is_symlink() and sha256(file) == expected,
                f"pinned fixture file changed: {relative}")
    for label, pin in fixture["pins"].items():
        archive_dir = directory / "runs" / pin["run_id"]
        require(sha256(archive_dir / "manifest.json") == fixture["reference_manifest_sha256"][label],
                "reference archive manifest changed")
        archive = Archive(archive_dir)
        record = normalize(mission_id, archive, fixture, label)
        require(record == fixture["reference"]["runs"][label], "reference archive record changed")
        check_inputs(record, pin)
        verify_series_file(directory / "exports" / f"{label}.csv", archive, record)
    return fixture


def check_run(mission_id, fixture, label, archive):
    pin = fixture["pins"][label]
    if mission_id == "first-study":
        references = {entry["run_id"] for entry in fixture["pins"].values()}
        require(archive.id not in references, "stale reference run ID")
        queued = datetime.fromisoformat(archive.manifest["timestamps"]["queued_at"])
        cutoff = datetime.fromisoformat(fixture["fresh_after"])
        require(queued > cutoff, "archive predates the prepared attempt")
        require(not archive.manifest["inputs"], "unexpected archived input files for the offline example")
    else:
        require(archive.id == pin["run_id"], "wrong reference run ID")
        require(sha256(archive.path / "manifest.json") == fixture["reference_manifest_sha256"][label],
                "run differs from the pinned reference archive")
    record = normalize(mission_id, archive, fixture, label)
    check_inputs(record, pin)
    return record


def capture(mission_id, directory, root):
    fixture = open_fixture(mission_id, directory)
    runs, archives, errors = {}, {}, []
    first = mission_id == "first-study"
    labels = {pin["run_id"]: label for label, pin in fixture["pins"].items()}
    for path in published(root):
        try:
            archive = Archive(path)
            if first:
                label = "original" if archive.study_sha == fixture["pins"]["original"]["study_id"] else "copy"
            else:
                label = labels.get(archive.id)
            require(label in fixture["pins"], f"unexpected run: {archive.id}")
            record = check_run(mission_id, fixture, label, archive)
            require(label not in runs, f"ambiguous {label} archives")
            runs[label] = record
            archives[label] = archive
        except EVIDENCE_ERRORS as error:
            errors.append(f"{path.name}: {error}")
    state = {"runs": runs}
    missing = fixture["pins"].keys() - runs.keys()
    if missing:
        errors.append("missing verified archives: " + ", ".join(sorted(missing)))
    if not errors:
        try:
            if "copy" in runs:
                check_pair(runs)
            if first:
                current = json_value(original_document(archives, root))
                require(digest(current) == fixture["original_document_digest"], "original study changed")
                state["original_study"] = current
                exports = root / ".usage-series"
                exports.mkdir(mode=0o700)
                for label, archive in archives.items():
                    save_series_export(exports, label, archive, runs[label])
        except EVIDENCE_ERRORS as error:
            errors.append(str(error))
    if errors:
        # Keep observations for replay but never provide an admissible set when verification failed.
        return {"runs": {}, "observed_runs": runs, "archive_errors": errors}
    return state


def absolute(path):
    resolved = Path(path)
    if not resolved.is_absolute():
        raise argparse.ArgumentTypeError("expected an absolute directory path")
    return resolved


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("operation", choices=("preflight", "capture"))
    parser.add_argument("mission_id", choices=tuple(MISSIONS))
    parser.add_argument("fixture_dir", type=absolute)
    parser.add_argument("run_root", type=absolute, nargs="?")
    args = parser.parse_args()
    if (args.operation == "capture") != (args.run_root is not None):
        parser.error("capture requires RUN_ROOT")
    try:
        if args.operation == "preflight":
            output = preflight(args.mission_id, args.fixture_dir)
        else:
            output = capture(args.mission_id, args.fixture_dir, args.run_root)
        print(json.dumps(output, allow_nan=False))
    except EVIDENCE_ERRORS as error:
        print(f"{args.mission_id} {args.operation}: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

"""Compress a local execution trace and publish a bounded summary without screenshots or tester text."""

import hashlib
import json
import os
from pathlib import Path
import re
import sys
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[3]
REPORT = ROOT / "validation/reports/usage.md"


def read(path):
    return json.loads(path.read_bytes())


def package(directory):
    archive = directory.with_suffix(directory.suffix + ".tar.gz")
    # Include only regular files in this new execution directory. Do not follow links.
    with archive.open("xb") as stream:
        os.fchmod(stream.fileno(), 0o600)
        with tarfile.open(fileobj=stream, mode="w:gz") as tar:
            for path in sorted(directory.rglob("*")):
                if path.is_symlink() or not (path.is_dir() or path.is_file()):
                    raise ValueError("Nonregular trace entry")
                if path.is_file():
                    tar.add(path, arcname=str(path.relative_to(directory)), recursive=False)
    with archive.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def label(value):
    return re.sub("[^A-Za-z0-9._+ -]", "?", str(value))[:80]


def render(directory):
    batch = read(directory / "batch.json")
    dry = batch["mode"] == "dry"
    result = read(directory / ("dry-summary.json" if dry else "summary.json"))
    entries = []
    versions = set()
    for row in batch["schedule"]:
        name = row["id"]
        if not re.fullmatch(r"[a-z0-9-]+", name):
            raise ValueError("Invalid trace name")
        path = directory / name
        attempt = read(path / "attempt.json")
        identity = read(path / "versions.json")
        decision = read(path / "score.json")
        if attempt["mission_id"] != row["mission_id"] or attempt["tester"] != row["tester"]:
            raise ValueError("Unexpected tester or mission")
        browser = str(identity.get("browser")).replace("/", " ")
        versions.add((identity["commit"], identity["dirty"], label(browser)))
        if attempt["status"] == "submitted" and not attempt.get("trace_error"):
            for item in ("actions.jsonl", "network.jsonl", "console.jsonl", "final-state.json"):
                if not (path / item).is_file():
                    raise ValueError(f"Missing trace file {item}")
            shots = list((path / "screenshots").glob("*.png"))
            if len(shots) < attempt["actions"] + 2:
                raise ValueError("Missing action screenshot")
        entries.append((name, attempt, decision))
    digest = package(directory)
    heading = "Studio runner dry run" if dry else "Studio mission batch"
    lines = [f"# {heading}", "", "Local execution with the [usage runner](../usage/runner.md).", ""]
    for commit, dirty, browser in sorted(versions):
        status = "tracked edits present" if dirty else "clean tracked checkout"
        lines.append(f"- Revision `{label(commit)}`, {status}. Browser {browser}.")
    lines += [f"- Local compressed trace SHA-256 `{digest}`.", ""]
    if dry:
        lines += [
            "The scripted browser control uses the D0 run list and a synthetic scoring fixture.",
            "The second route hides the example after successful preparation.",
            "Both attempts submit the expected answers. Neither supplies the required hydraulic archives.",
            "The removed example fails independently of any submitted answer or claimed result.",
            "A passing dry run requires both observations and two failed missions.",
            "There were no blind testers or scored Studio missions.",
            "",
            "| Control | Example visible | Route witnessed | Mission success |",
            "|---|---|---|---|",
        ]
        for item in result["outcomes"]:
            lines.append(f"| {label(item['id'])} | {item['example_exposed']} | {item['witnessed']} "
                         f"| {item['mission_success']} |")
    else:
        lines += [
            f"Wrong readings {result['wrong_readings']}. "
            f"Unhandled console errors {result['console_errors']}.",
            f"Unexecuted or unverifiable attempts {result['incomplete']}.",
            "The assessment concerns these agent attempts only. Human usability remains unmeasured.",
            "",
            "| Mission | Model | Tier | Successes | Attempts | Abandonments |",
            "|---|---|---|---|---|---|",
        ]
        for task, records in result["missions"].items():
            for record in records:
                tester = record["tester"]
                lines.append(f"| {label(task)} | {label(tester['model'])} | {label(tester['tier'])} "
                             f"| {record['successes']} | {record['attempts']} | {record['abandoned']} |")
        lines.extend(["", "Small-model-only failures include " +
                      (", ".join(map(label, result["small_model_only_failures"])) or "no missions") + "."])
    lines += [
        "", f"**{'Dry-run checks' if dry else 'Batch checks'} "
        f"{'passed' if result['passed'] else 'failed'}.**",
        "", "| Attempt | Status | Actions | Seconds | Difficulty flag | Console errors | Success |",
        "|---|---|---|---|---|---|---|",
    ]
    for name, attempt, decision in entries:
        metrics = decision["metrics"]
        lines.append(f"| {name} | {label(attempt['status'])} | {metrics['actions']} "
                     f"| {metrics['elapsed_seconds']:.3f} | {metrics['difficulty']} "
                     f"| {decision['console_errors']} | {decision['success']} |")
    lines.extend(["", "The private trace contains the detailed metrics and immediate observations."])
    if dry:
        lines.extend(["", "The intact screen lacks the hydraulic run pair. "
                      "The broken route fails the example availability check."])
    with tempfile.NamedTemporaryFile(mode="w", dir=REPORT.parent, delete=False) as output:
        output.write("\n".join(lines) + "\n")
    os.replace(output.name, REPORT)


if __name__ == "__main__":
    render(Path(sys.argv[1]).resolve(strict=True))

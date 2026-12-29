"""Product catalogue columns, identifiers, and evidence."""

import re
from pathlib import PurePosixPath

from . import markdown

CATALOGUE = PurePosixPath("docs/PRODUCT.md")
IDENTIFIER_FORMAT = r"F-[A-Z0-9]+-[0-9]{3}"
COLUMNS = ["Identifier", "Feature", "Status", "Phase", "Surfaces", "Evidence", "Details"]
STATUSES = {"delivered", "in progress", "planned", "under consideration", "excluded"}
PHASES = {"S0", "R0", "D0", "D1", "D2", "D3", "D4a", "D4b", "D5", "D6", "C1", "unscheduled", "none"}


def cells(line):
    return [cell.strip() for cell in re.split(r"(?<!\\)\|", line.strip().strip("|"))]


def check(repository, documents):
    content = repository.files.get(CATALOGUE)
    if content is None:
        return set(), [f"{CATALOGUE}: catalogue missing or unreadable"]

    identifiers = set()
    errors = []
    in_table = False
    for number, line in enumerate(markdown.prepare(content).splitlines(), start=1):
        fields = cells(line)
        if fields == COLUMNS:
            in_table = True
            continue
        if not in_table:
            continue
        if "|" not in line:
            in_table = False
            continue
        if all(re.fullmatch(r":?-+:?", field) for field in fields):
            continue

        prefix = f"{CATALOGUE}:{number}"
        if len(fields) != len(COLUMNS):
            errors.append(f"{prefix}: invalid number of catalogue columns")
            continue

        identifier, _, status, phase, _, proof, _ = fields
        identifier, status, phase = (value.strip("`") for value in (identifier, status, phase))
        if not re.fullmatch(IDENTIFIER_FORMAT, identifier):
            errors.append(f"{prefix}: malformed identifier: {identifier!r}")
        elif identifier in identifiers:
            errors.append(f"{prefix}: duplicate identifier: {identifier}")
        else:
            identifiers.add(identifier)
        if status not in STATUSES:
            errors.append(f"{prefix}: unknown status: {status!r}")
        if phase not in PHASES:
            errors.append(f"{prefix}: unknown phase: {phase!r}")
        if status == "delivered" and not documents.has_proof(CATALOGUE, proof):
            errors.append(f"{prefix}: valid evidence link required for {identifier}")

    if not identifiers and not errors:
        errors.append(f"{CATALOGUE}: no catalogue rows found")
    return identifiers, errors

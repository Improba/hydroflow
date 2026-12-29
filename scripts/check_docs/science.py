"""Check model specifications and the status of scientific references."""

import re
from pathlib import PurePosixPath

from . import catalogue, markdown

MODELS = PurePosixPath("docs/science/models")
BIBLIOGRAPHY = PurePosixPath("docs/science/bibliography.md")
VERIFICATION = re.compile(r"^ {0,3}Verification[ \t]*:[ \t]*\S", re.MULTILINE)
STATUS = re.compile(r"(?:source consulted|indirect evidence|cross-checked derivation|hypothesis)\b")
STATUS_FIELD = re.compile(r"^ {0,3}-\s+\*\*Status\*\*\s*:\s*(.*)")


def bibliography_errors(content):
    """Long entries occupy a section, short ones a table row."""
    pending = None
    status_column = None
    entries = 0
    for number, line in enumerate(markdown.prepare(content).splitlines(), start=1):
        if markdown.ATX_HEADING.match(line):
            if pending is not None:
                yield f"{BIBLIOGRAPHY}:{pending}: missing or unknown status"
            pending = None
            if re.match(r"^ {0,3}####\s+", line):
                pending = number
                entries += 1
        field = STATUS_FIELD.match(line)
        if field and STATUS.match(field[1]):
            pending = None

        if not line.lstrip().startswith("|"):
            status_column = None
            continue
        cells = catalogue.cells(line)
        if cells[0] in ("Key", "Claim"):
            if "Status" not in cells:
                yield f"{BIBLIOGRAPHY}:{number}: missing Status column"
                status_column = None
            else:
                status_column = cells.index("Status")
        elif status_column is not None and not re.fullmatch(r":?-+:?", cells[0]):
            entries += 1
            if len(cells) <= status_column or not STATUS.match(cells[status_column]):
                yield f"{BIBLIOGRAPHY}:{number}: missing or unknown status"
    if pending is not None:
        yield f"{BIBLIOGRAPHY}:{pending}: missing or unknown status"
    if not entries:
        yield f"{BIBLIOGRAPHY}: no bibliography entries found"


def check(repository):
    for path, content in repository.files.items():
        if path.is_relative_to(MODELS) and path.suffix == ".md":
            if not VERIFICATION.search(markdown.prepare(content or "")):
                yield f"{path}: missing or empty verification line"
        elif path == BIBLIOGRAPHY:
            yield from bibliography_errors(content or "")

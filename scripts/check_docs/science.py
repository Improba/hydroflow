"""Vérification des fiches de modèle et statut des références scientifiques."""

import re
from pathlib import PurePosixPath

from . import catalogue, markdown

MODELS = PurePosixPath("docs/science/models")
BIBLIOGRAPHY = PurePosixPath("docs/science/bibliography.md")
VERIFICATION = re.compile(r"^ {0,3}Vérification[ \t]*:[ \t]*\S", re.MULTILINE)
STATUS = re.compile(r"(?:source consultée|relevé indirect|dérivation recoupée|hypothèse)\b")
STATUS_FIELD = re.compile(r"^ {0,3}-\s+\*\*Statut\*\*\s*:\s*(.*)")


def bibliography_errors(content):
    """Les entrées longues occupent une section, les autres une ligne de tableau."""
    pending = None
    status_column = None
    entries = 0
    for number, line in enumerate(markdown.prepare(content).splitlines(), start=1):
        if markdown.ATX_HEADING.match(line):
            if pending is not None:
                yield f"{BIBLIOGRAPHY}:{pending}: statut absent ou inconnu"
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
        if cells[0] in ("Clé", "Affirmation"):
            if "Statut" not in cells:
                yield f"{BIBLIOGRAPHY}:{number}: colonne Statut absente"
                status_column = None
            else:
                status_column = cells.index("Statut")
        elif status_column is not None and not re.fullmatch(r":?-+:?", cells[0]):
            entries += 1
            if len(cells) <= status_column or not STATUS.match(cells[status_column]):
                yield f"{BIBLIOGRAPHY}:{number}: statut absent ou inconnu"
    if pending is not None:
        yield f"{BIBLIOGRAPHY}:{pending}: statut absent ou inconnu"
    if not entries:
        yield f"{BIBLIOGRAPHY}: aucune entrée bibliographique trouvée"


def check(repository):
    for path, content in repository.files.items():
        if path.is_relative_to(MODELS) and path.suffix == ".md":
            if not VERIFICATION.search(markdown.prepare(content or "")):
                yield f"{path}: ligne de vérification absente ou vide"
        elif path == BIBLIOGRAPHY:
            yield from bibliography_errors(content or "")

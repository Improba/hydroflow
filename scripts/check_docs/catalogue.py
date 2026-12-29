"""Colonnes, identifiants et preuves du catalogue produit."""

import re
from pathlib import PurePosixPath

from . import markdown

CATALOGUE = PurePosixPath("docs/PRODUCT.md")
IDENTIFIER_FORMAT = r"F-[A-Z0-9]+-[0-9]{3}"
COLUMNS = ["Identifiant", "Fonctionnalité", "Statut", "Phase", "Surfaces", "Preuve", "Détail"]
STATUSES = {"livré", "en cours", "prévu", "à l'étude", "écarté"}
PHASES = {"S0", "R0", "D0", "D1", "D2", "D3", "D4a", "D4b", "D5", "D6", "C1", "non placée", "aucune"}


def cells(line):
    return [cell.strip() for cell in re.split(r"(?<!\\)\|", line.strip().strip("|"))]


def check(repository, documents):
    content = repository.files.get(CATALOGUE)
    if content is None:
        return set(), [f"{CATALOGUE}: catalogue absent ou non lisible"]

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
            errors.append(f"{prefix}: nombre de colonnes invalide dans le catalogue")
            continue

        identifier, _, status, phase, _, proof, _ = fields
        identifier, status, phase = (value.strip("`") for value in (identifier, status, phase))
        if not re.fullmatch(IDENTIFIER_FORMAT, identifier):
            errors.append(f"{prefix}: identifiant mal formé : {identifier!r}")
        elif identifier in identifiers:
            errors.append(f"{prefix}: identifiant en double : {identifier}")
        else:
            identifiers.add(identifier)
        if status not in STATUSES:
            errors.append(f"{prefix}: statut hors vocabulaire : {status!r}")
        if phase not in PHASES:
            errors.append(f"{prefix}: phase hors vocabulaire : {phase!r}")
        if status == "livré" and not documents.has_proof(CATALOGUE, proof):
            errors.append(f"{prefix}: preuve liée valide requise pour {identifier}")

    if not identifiers and not errors:
        errors.append(f"{CATALOGUE}: aucune ligne de catalogue trouvée")
    return identifiers, errors

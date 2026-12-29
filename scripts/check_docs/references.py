"""Présence des identifiants cités dans le catalogue."""

import re

from .catalogue import CATALOGUE, IDENTIFIER_FORMAT

REFERENCE = re.compile(rf"(?<!\w){IDENTIFIER_FORMAT}(?!\w)")


def check(repository, identifiers):
    for path, content in repository.files.items():
        if path == CATALOGUE or content is None:
            continue
        for number, line in enumerate(content.splitlines(), start=1):
            cited = {match.group() for match in REFERENCE.finditer(line)}
            for unknown in sorted(cited - identifiers):
                yield f"{path}:{number}: identifiant absent du catalogue : {unknown}"

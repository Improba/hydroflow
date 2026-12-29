"""Contrôle des métadonnées des pages de maquette."""

import re
from collections import defaultdict
from html.parser import HTMLParser
from pathlib import PurePosixPath

from . import markdown

PAGES = PurePosixPath("docs/design/mockups")
JOURNEYS = PAGES.parent / "journeys.md"
STEP = re.compile(r"(P[1-9][0-9]*) étape ([1-9][0-9]*)")


class Metadata(HTMLParser):
    def __init__(self, content):
        super().__init__()
        self.in_head = False
        self.values = defaultdict(list)
        self.feed(content)
        self.close()

    def handle_starttag(self, tag, attrs):
        if tag in {"head", "body"}:
            self.in_head = tag == "head"
        if tag == "meta" and self.in_head:
            fields = dict(attrs)
            self.values[fields.get("name")].append(fields.get("content") or "")

    def handle_endtag(self, tag):
        if tag == "head":
            self.in_head = False


def steps(content):
    """Répertorier les étapes numérotées sous chaque titre de parcours."""
    current = None
    for line in markdown.prepare(content).splitlines():
        if line.startswith("## "):
            current = re.match(r"## (P[1-9][0-9]*)\.", line)
        row = re.match(r"\|\s*([1-9][0-9]*)\s*\|", line)
        if current and row:
            yield current[1], row[1]


def check(repository, identifiers):
    known = set(steps(repository.files.get(JOURNEYS) or ""))
    for path, content in repository.files.items():
        if PAGES not in path.parents or path.suffix.lower() not in {".htm", ".html"}:
            continue
        tags = Metadata(content or "").values
        features = tags["hydroflow:lignes"]
        if len(features) != 1 or not features[0].strip():
            yield f"{path}: renvoi au catalogue absent ou multiple"
        else:
            for identifier in features[0].split():
                if identifier not in identifiers:
                    yield f"{path}: ligne de catalogue invalide : {identifier}"

        routes = tags["hydroflow:parcours"]
        if len(routes) != 1 or not routes[0].strip():
            yield f"{path}: renvoi à un parcours absent ou multiple"
        else:
            for item in routes[0].split(","):
                match = STEP.fullmatch(item.strip())
                if not match or match.groups() not in known:
                    yield f"{path}: étape de parcours inconnue : {item.strip()}"

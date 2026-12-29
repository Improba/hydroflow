"""Accessibilité des fichiers de documentation depuis leur index."""

from pathlib import PurePosixPath

from .mockups import PAGES

INDEX = PurePosixPath("docs/README.md")


def check(repository, documents):
    if INDEX not in documents.destinations:
        yield f"{INDEX}: index de la documentation absent ou non lisible"
        return

    reached = {INDEX}
    pending = [INDEX]
    while pending:
        for path in documents.destinations.get(pending.pop(), ()):
            if path not in reached:
                reached.add(path)
                pending.append(path)

    for path in sorted(repository.files.keys() - reached):
        if PAGES in path.parents and path.suffix.lower() not in {".md", ".markdown"}:
            if path != PAGES / "index.html":
                continue
        if path.parts[0] == "docs":
            yield f"{path}: fichier inaccessible depuis {INDEX}"

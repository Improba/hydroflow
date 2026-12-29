#!/usr/bin/env python3
"""Vérifie la documentation et les références au catalogue produit."""

import subprocess
from pathlib import Path

from check_docs import catalogue, files, links, mockups, reachability, references, science


def main():
    root = Path.cwd()
    try:
        repository = files.Repository(root)
    except (OSError, subprocess.CalledProcessError) as error:
        print(f"Impossible de lire les fichiers suivis par Git ({error}).")
        return 1

    documents = links.Documents(repository)
    identifiers, catalogue_errors = catalogue.check(repository, documents)
    errors = [
        *documents.errors,
        *reachability.check(repository, documents),
        *catalogue_errors,
        *references.check(repository, identifiers),
        *mockups.check(repository, identifiers),
        *science.check(repository),
    ]
    for error in errors:
        print(error)
    if errors:
        return 1
    print("Documentation vérifiée.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

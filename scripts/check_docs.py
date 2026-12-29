#!/usr/bin/env python3
"""Check documentation and product catalogue references."""

import subprocess
from pathlib import Path

from check_docs import catalogue, files, links, mockups, reachability, references, science, usage


def main():
    root = Path.cwd()
    try:
        repository = files.Repository(root)
    except (OSError, subprocess.CalledProcessError) as error:
        print(f"Cannot read Git-tracked files ({error}).")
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
        *usage.check(repository),
    ]
    for error in errors:
        print(error)
    if errors:
        return 1
    print("Documentation checked.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

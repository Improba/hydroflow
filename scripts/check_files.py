"""Contrôles des fichiers suivis, depuis la racine du dépôt."""

import os
import subprocess
import sys
from pathlib import Path


def tracked():
    names = subprocess.check_output(["git", "ls-files", "-z"])
    return [Path(os.fsdecode(name)) for name in names.split(b"\0") if name]


def exceptions():
    allowed = set()
    for line in Path(".linelimit-allow").read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        name, _, reason = line.partition("\t")
        if not name or reason not in {"code généré", "verrou de dépendances", "données", "jeu d'essai"}:
            sys.exit("Exception sans chemin ou motif valide dans .linelimit-allow")
        allowed.add(Path(name))
    return allowed


def check_lines(paths):
    allowed = exceptions()
    errors = 0
    for path in paths:
        if path.is_symlink():
            continue
        head = str(path) in {"README.md", "AGENTS.md"}
        document = path.suffix.lower() in {".md", ".rst", ".adoc"}
        if not document and path in allowed:
            continue
        # Tout nouveau langage est couvert par défaut, même sans extension.
        with path.open("rb") as stream:
            if b"\0" in stream.read(8192) and not document:
                continue
        with path.open(encoding="utf-8", errors="replace") as stream:
            count = sum(1 for _ in stream)
        limit = 150 if head else 500
        if count > limit and (head or not document):
            print(f"Erreur : {path} contient {count} lignes (maximum {limit})")
            errors += 1
        elif count >= 400:
            print(f"Attention : {path} atteint {count} lignes")
    return errors


def check_format(paths):
    errors = 0
    for path in paths:
        if path.is_symlink():
            continue
        if path.suffix not in {".py", ".sh", ".bash"} and not os.access(path, os.X_OK):
            continue
        with path.open(encoding="utf-8") as script:
            for number, line in enumerate(script, 1):
                if len(line.rstrip("\n").expandtabs()) > 110:
                    print(f"{path}:{number} dépasse 110 caractères")
                    errors += 1
    return errors


def check_secrets(paths):
    bad = [p for p in paths if p.name == ".env" or p.name.startswith(".env.")]
    for path in bad:
        print(f"Fichier d'environnement suivi par Git : {path}")
    return len(bad)


if __name__ == "__main__":
    checks = {"lines": check_lines, "format": check_format, "secrets": check_secrets}
    sys.exit(int(bool(checks[sys.argv[1]](tracked()))))

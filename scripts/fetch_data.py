#!/usr/bin/env python3
"""Télécharge les données publiques du manifeste dans un cache et contrôle leur empreinte."""

import argparse
import hashlib
import os
import re
import sys
import time
import tomllib
import urllib.error
import urllib.request
from pathlib import Path, PurePosixPath
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[1]
# Un fichier ne vient que d'un producteur public instruit dans docs/data/sources.md.
ALLOWED_HOSTS = {"data.geopf.fr"}
DATASET_FIELDS = ("id", "title", "source", "license", "license_url", "attribution", "retrieved")
FILE_FIELDS = ("path", "url", "bytes", "sha256")
CHUNK = 1 << 20
ATTEMPTS = 4


class DataError(Exception):
    """Manifeste, téléchargement ou fichier refusé."""


class SameHostRedirect(urllib.request.HTTPRedirectHandler):
    """Refuse une redirection vers un hôte absent de la liste."""

    def redirect_request(self, request, response, code, message, headers, url):
        if url_error(url):
            raise DataError(f"redirection refusée vers {urlsplit(url).hostname}")
        return super().redirect_request(request, response, code, message, headers, url)


def url_error(url):
    parts = urlsplit(url)
    if parts.scheme != "https" or parts.hostname not in ALLOWED_HOSTS:
        return "adresse hors de la liste des producteurs autorisés"
    return None


def file_errors(entry, seen):
    missing = [name for name in FILE_FIELDS if not entry.get(name)]
    if missing:
        return [f"champs absents : {', '.join(missing)}"]
    errors = []
    path = PurePosixPath(str(entry["path"]))
    if path.is_absolute() or ".." in path.parts or "\\" in str(path):
        errors.append("chemin hors du cache")
    if str(path) in seen:
        errors.append("chemin inscrit deux fois")
    seen.add(str(path))
    if not re.fullmatch(r"[0-9a-f]{64}", str(entry["sha256"])):
        errors.append("empreinte SHA-256 mal formée")
    if type(entry["bytes"]) is not int or entry["bytes"] <= 0:
        errors.append("taille invalide")
    if reason := url_error(str(entry["url"])):
        errors.append(reason)
    return errors


def load(manifest):
    """Lit le manifeste et refuse toute entrée incomplète ou douteuse."""
    try:
        document = tomllib.loads(manifest.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
        raise DataError(f"manifeste illisible : {error}") from error
    if document.get("schema_version") != 1:
        raise DataError("schema_version absent ou inconnu (attendu : 1)")
    datasets = document.get("dataset", [])
    errors, seen, identifiers = [], set(), set()
    for dataset in datasets:
        name = dataset.get("id", "(sans identifiant)")
        missing = [field for field in DATASET_FIELDS if not dataset.get(field)]
        if missing:
            errors.append(f"{name} : champs absents : {', '.join(missing)}")
        if name in identifiers:
            errors.append(f"{name} : identifiant inscrit deux fois")
        identifiers.add(name)
        if not dataset.get("file"):
            errors.append(f"{name} : aucun fichier")
        for entry in dataset.get("file", []):
            label = f"{name}, {entry.get('path', '(sans chemin)')}"
            errors.extend(f"{label} : {reason}" for reason in file_errors(entry, seen))
    if not datasets:
        errors.append("aucun jeu inscrit")
    if errors:
        raise DataError("\n".join(errors))
    return datasets


def select(datasets, names):
    known = {dataset["id"] for dataset in datasets}
    if unknown := sorted(set(names) - known):
        raise DataError(f"jeu inconnu : {', '.join(unknown)}")
    if names:
        return [dataset for dataset in datasets if dataset["id"] in names]
    return [dataset for dataset in datasets if dataset.get("default", False)]


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def problem(path, entry):
    """Dit pourquoi un fichier du cache n'est pas celui du manifeste."""
    if not path.is_file():
        return "absent du cache"
    if path.stat().st_size != entry["bytes"]:
        return f"taille {path.stat().st_size}, attendue {entry['bytes']}"
    if (found := digest(path)) != entry["sha256"]:
        return f"empreinte {found}, attendue {entry['sha256']}"
    return None


def download(entry, target, opener):
    """Écrit à côté de la cible, puis remplace seulement après vérification complète."""
    target.parent.mkdir(parents=True, exist_ok=True)
    partial = target.with_name(f".{target.name}.{os.getpid()}.part")
    request = urllib.request.Request(entry["url"], headers={"User-Agent": "terrain-fetch/1"})
    try:
        with opener(request, timeout=90) as response, partial.open("wb") as stream:
            size = 0
            while block := response.read(CHUNK):
                size += len(block)
                if size > entry["bytes"]:
                    raise DataError(f"réponse plus longue que les {entry['bytes']} octets attendus")
                stream.write(block)
        if reason := problem(partial, entry):
            raise DataError(f"{reason} : le producteur a pu changer la donnée")
        os.replace(partial, target)
    finally:
        partial.unlink(missing_ok=True)


def fetch(entry, target, opener, pause):
    for attempt in range(1, ATTEMPTS + 1):
        try:
            return download(entry, target, opener)
        except (urllib.error.URLError, TimeoutError, ConnectionError) as error:
            permanent = isinstance(error, urllib.error.HTTPError) and error.code not in (429, 500, 502, 503, 504)
            if permanent or attempt == ATTEMPTS:
                raise DataError(f"téléchargement impossible : {error}") from error
            time.sleep(pause * 2**attempt)


def run(arguments, opener=None, pause=1.0):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("datasets", nargs="*", help="jeux voulus ; sans nom, les jeux par défaut")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="contrôler le cache sans réseau")
    mode.add_argument("--lint", action="store_true", help="contrôler le seul manifeste")
    mode.add_argument("--list", action="store_true", help="lister les jeux")
    parser.add_argument("--manifest", type=Path, default=ROOT / "data" / "manifest.toml")
    parser.add_argument("--cache", type=Path, help="dossier du cache (défaut : DATA_CACHE, puis data/cache)")
    options = parser.parse_args(arguments)
    cache = options.cache or Path(os.environ.get("DATA_CACHE") or ROOT / "data" / "cache")
    datasets = load(options.manifest)
    if options.lint:
        print(f"Manifeste vérifié : {len(datasets)} jeux.")
        return 0
    if options.list:
        for dataset in datasets:
            size = sum(entry["bytes"] for entry in dataset["file"]) / 1e6
            mark = "par défaut" if dataset.get("default", False) else "sur demande"
            print(f"{dataset['id']} : {len(dataset['file'])} fichiers, {size:.0f} Mo, {mark}")
        return 0
    if opener is None:
        opener = urllib.request.build_opener(SameHostRedirect).open
    chosen = select(datasets, options.datasets)
    if not chosen:
        raise DataError("aucun jeu par défaut : nommer un jeu")
    failures = downloaded = present = 0
    for dataset in chosen:
        for entry in dataset["file"]:
            target = cache / entry["path"]
            reason = problem(target, entry)
            if reason is None:
                present += 1
                continue
            if options.check:
                print(f"{entry['path']} : {reason}")
                failures += 1
                continue
            try:
                fetch(entry, target, opener, pause)
                downloaded += 1
                print(f"{entry['path']} : téléchargé et vérifié", flush=True)
                time.sleep(pause)  # Le service annonce une requête par seconde.
            except DataError as error:
                print(f"{entry['path']} : {error}")
                failures += 1
    print(f"Conformes : {present}, téléchargés : {downloaded}, en échec : {failures}.")
    return 1 if failures else 0


def main():
    try:
        return run(sys.argv[1:])
    except DataError as error:
        print(error)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())

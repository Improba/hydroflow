#!/usr/bin/env python3
"""Télécharge les données publiques du manifeste dans un cache et contrôle leur empreinte."""

import argparse
import hashlib
import http.client
import os
import re
import sys
import tempfile
import time
import tomllib
import urllib.error
import urllib.request
from pathlib import Path, PurePosixPath
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[1]
# Un fichier ne vient que d'un producteur public instruit dans docs/data/sources.md.
ALLOWED_HOSTS = {"data.geopf.fr"}
ARCHIVE_HOSTS = {"zenodo.org", "datashare.ed.ac.uk"}
DATASET_FIELDS = ("id", "title", "source", "license", "license_url", "attribution", "retrieved")
FILE_FIELDS = ("path", "url", "bytes", "sha256")
CHUNK = 1 << 20
ATTEMPTS = 4
MAX_SECONDS = 600  # Durée totale admise pour un fichier.


class DataError(Exception):
    """Manifeste, téléchargement ou fichier refusé."""


class Interrupted(DataError):
    """Transfert coupé ou trop lent : une nouvelle tentative a un sens."""


class SameHostRedirect(urllib.request.HTTPRedirectHandler):
    """Refuse une redirection vers un hôte absent de la liste."""

    def redirect_request(self, request, response, code, message, headers, url):
        if url_error(url):
            raise DataError("redirection refusée hors des producteurs autorisés")
        return super().redirect_request(request, response, code, message, headers, url)


def url_error(url, allowed_hosts=ALLOWED_HOSTS):
    try:
        parts = urlsplit(url)
    except ValueError:
        return "adresse mal formée"
    # L'autorité entière est comparée : ni port, ni identifiants.
    if parts.scheme != "https" or parts.netloc not in allowed_hosts:
        return "adresse hors de la liste des producteurs autorisés"
    return None


def is_text(value):
    return isinstance(value, str) and bool(value.strip())


def is_relative_path(path):
    return all(part not in ("", ".", "..") for part in path.split("/"))


def file_errors(entry, seen):
    if not isinstance(entry, dict):
        return ["entrée qui n'est pas une table"]
    missing = [name for name in FILE_FIELDS if not entry.get(name)]
    if missing:
        return [f"champs absents : {', '.join(missing)}"]
    if not all(is_text(entry[name]) for name in ("path", "url", "sha256")):
        return ["chemin, adresse et empreinte doivent être des textes"]
    errors = []
    path = PurePosixPath(entry["path"])
    if path.is_absolute() or not path.parts or ".." in path.parts or "\\" in entry["path"]:
        errors.append("chemin hors du cache")
    elif any(path == other or path in other.parents or other in path.parents for other in seen):
        errors.append("chemin déjà pris par un autre fichier")
    seen.add(path)
    if not re.fullmatch(r"[0-9a-f]{64}", entry["sha256"]):
        errors.append("empreinte SHA-256 mal formée")
    if type(entry["bytes"]) is not int or entry["bytes"] <= 0:
        errors.append("taille invalide")
    stage_only = entry.get("stage_only", False)
    if type(stage_only) is not bool:
        errors.append("stage_only must be a boolean")
    hosts = ARCHIVE_HOSTS if stage_only is True or "archive_member" in entry else ALLOWED_HOSTS
    if "archive_member" in entry:
        member = entry["archive_member"]
        if not is_text(member) or not member.isprintable() or "\\" in member or not is_relative_path(member):
            errors.append("invalid archive member path")
    if reason := url_error(entry["url"], hosts):
        errors.append(reason)
    return errors


def dataset_errors(dataset, identifiers, seen):
    if not isinstance(dataset, dict):
        return ["jeu qui n'est pas une table"]
    name = dataset.get("id") if is_text(dataset.get("id")) else "(sans identifiant)"
    errors = []
    missing = [field for field in DATASET_FIELDS if not is_text(dataset.get(field))]
    if missing:
        errors.append(f"{name} : champs absents ou non textuels : {', '.join(missing)}")
    if name in identifiers:
        errors.append(f"{name} : identifiant inscrit deux fois")
    identifiers.add(name)
    if not isinstance(dataset.get("default", False), bool):
        errors.append(f"{name} : default doit valoir true ou false")
    entries = dataset.get("file")
    if not isinstance(entries, list) or not entries:
        return [*errors, f"{name} : aucun fichier"]
    for rank, entry in enumerate(entries, 1):
        errors.extend(f"{name}, fichier {rank} : {reason}" for reason in file_errors(entry, seen))
    return errors


def load(manifest):
    """Lit le manifeste et refuse toute entrée incomplète ou douteuse."""
    try:
        document = tomllib.loads(manifest.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
        raise DataError(f"manifeste illisible : {error}") from error
    version = document.get("schema_version")
    if type(version) is not int or version != 1:
        raise DataError("schema_version absent ou inconnu (attendu : 1)")
    datasets = document.get("dataset")
    if not isinstance(datasets, list) or not datasets:
        raise DataError("aucun jeu inscrit")
    identifiers, seen = set(), set()
    errors = [error for dataset in datasets for error in dataset_errors(dataset, identifiers, seen)]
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


def locate(cache, relative):
    """Rend le chemin du fichier, et refuse tout lien symbolique sous le cache."""
    path = cache
    for part in PurePosixPath(relative).parts:
        path = path / part
        if path.is_symlink():
            raise DataError("lien symbolique refusé dans le cache")
    return path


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
    request = urllib.request.Request(entry["url"], headers={"User-Agent": "terrain-fetch/1"})
    deadline = time.monotonic() + MAX_SECONDS
    # Fichier créé de façon exclusive, sous un nom imprévisible.
    descriptor, name = tempfile.mkstemp(prefix=".", suffix=".part", dir=target.parent)
    partial = Path(name)
    try:
        with os.fdopen(descriptor, "wb") as stream, opener(request, timeout=90) as response:
            size = 0
            while block := response.read(CHUNK):
                size += len(block)
                if size > entry["bytes"]:
                    raise DataError(f"réponse plus longue que les {entry['bytes']} octets attendus")
                if time.monotonic() > deadline:
                    raise Interrupted(f"transfert de plus de {MAX_SECONDS} s")
                stream.write(block)
        if size < entry["bytes"]:
            raise Interrupted(f"réponse de {size} octets, attendue {entry['bytes']}")
        if reason := problem(partial, entry):
            raise DataError(f"{reason} : le producteur a pu changer la donnée")
        os.replace(partial, target)
    finally:
        partial.unlink(missing_ok=True)


def fetch(entry, target, opener, pause):
    for attempt in range(1, ATTEMPTS + 1):
        try:
            return download(entry, target, opener)
        except (
            Interrupted, urllib.error.URLError, http.client.HTTPException, TimeoutError, ConnectionError,
        ) as error:
            http_error = isinstance(error, urllib.error.HTTPError)
            permanent = http_error and error.code not in (429, 500, 502, 503, 504)
            if permanent or attempt == ATTEMPTS:
                raise DataError(f"téléchargement impossible : {error}") from error
            time.sleep(pause * 4**attempt)


def handle(entry, cache, check, opener, pause):
    """Contrôle un fichier et le récupère au besoin. Rend l'issue et un message."""
    try:
        target = locate(cache, entry["path"])
        reason = problem(target, entry)
        if reason is None:
            return "present", None
        if check:
            return "failed", reason
        if "archive_member" in entry:
            return "failed", f"{reason}. Stage the archived member using docs/data/sources.md."
        if entry.get("stage_only"):
            return "failed", f"{reason}. Stage the original file using docs/data/sources.md."
        try:
            fetch(entry, target, opener, pause)
        finally:
            time.sleep(pause)  # Le service annonce une requête par seconde.
        return "downloaded", "téléchargé et vérifié"
    except (DataError, OSError) as error:
        return "failed", str(error)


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
            display_size = f"{size:.2f}" if size < 1 else f"{size:.0f}"
            mark = "par défaut" if dataset.get("default", False) else "sur demande"
            print(f"{dataset['id']} : {len(dataset['file'])} fichiers, {display_size} Mo, {mark}")
        return 0
    if opener is None and not options.check:
        opener = urllib.request.build_opener(SameHostRedirect).open
    chosen = select(datasets, options.datasets)
    if not chosen:
        raise DataError("aucun jeu par défaut : nommer un jeu")
    counts = {"present": 0, "downloaded": 0, "failed": 0}
    for dataset in chosen:
        for entry in dataset["file"]:
            outcome, message = handle(entry, cache, options.check, opener, pause)
            counts[outcome] += 1
            if message:
                print(f"{entry['path']} : {message}", flush=True)
    print(
        f"Conformes : {counts['present']}, téléchargés : {counts['downloaded']}, "
        f"en échec : {counts['failed']}."
    )
    return 1 if counts["failed"] else 0


def main():
    try:
        return run(sys.argv[1:])
    except DataError as error:
        print(error)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())

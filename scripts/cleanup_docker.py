"""Nettoyage des seuls objets Docker étiquetés pour HydroFlow."""

import json
import re
import subprocess
from functools import partial


PROJECT = "hydroflow"
BUILDER = "hydroflow-builder"
BUILDER_CONTAINER = f"buildx_buildkit_{BUILDER}0"
BUILDER_VOLUME = f"{BUILDER_CONTAINER}_state"
CACHE = f"cache Docker {BUILDER}"
LABEL_FIELDS = {
    "container": ".Config.Labels", "image": ".Config.Labels", "volume": ".Labels", "network": ".Labels",
}
TYPES = {"container": "conteneur", "image": "image", "volume": "volume", "network": "réseau"}
VOLUME_NAME = re.compile(r"[a-zA-Z0-9][a-zA-Z0-9_.-]*")
OBJECT_ID = re.compile(r"(?:sha256:)?[0-9a-f]{64}")


def _docker(*args):
    try:
        return subprocess.run(
            ["docker", *args], check=True, capture_output=True, text=True, timeout=60,
        ).stdout.strip()
    except FileNotFoundError as error:
        raise RuntimeError("commande Docker introuvable") from error
    except subprocess.TimeoutExpired as error:
        raise RuntimeError("délai de la commande Docker dépassé") from error
    except subprocess.CalledProcessError as error:
        raise RuntimeError(f"commande Docker en échec (code {error.returncode})") from error


def _list(kind, *filters):
    options = ["--quiet"]
    if kind in ("container", "image"):
        options.append("--all")
    if kind != "volume":
        options.append("--no-trunc")
    for expression in filters:
        options.extend(("--filter", expression))
    return sorted(set(_docker(kind, "ls", *options).splitlines()))


def _inspect(kind, identifier, *fields):
    template = "[" + ",".join("{{json " + field + "}}" for field in fields) + "]"
    return json.loads(_docker(kind, "inspect", "--format", template, "--", identifier))


def _owns(kind, identifier, labels):
    current, = _inspect(kind, identifier, LABEL_FIELDS[kind])
    return isinstance(current, dict) and all(current.get(key) == value for key, value in labels.items())


def _remove(kind, identifier, labels):
    # Docker désigne les volumes par leur nom, qui peut être réutilisé après le listage.
    if kind == "volume" and not _owns(kind, identifier, labels):
        raise RuntimeError("étiquettes du volume modifiées depuis le listage")
    options = {"container": ("--force",), "image": ("--no-prune",)}
    _docker(kind, "rm", *options.get(kind, ()), "--", identifier)


def _clean_objects(kind, labels, report, keep_image=None):
    group = f"Docker ({TYPES[kind]})"
    try:
        identifiers = _list(kind, *(f"label={key}={value}" for key, value in labels.items()))
    except (OSError, RuntimeError) as error:
        report.skip(group, str(error))
        return

    for identifier in identifiers:
        name = f"{TYPES[kind]} Docker {identifier}"
        try:
            pattern = VOLUME_NAME if kind == "volume" else OBJECT_ID
            if not pattern.fullmatch(identifier):
                raise ValueError("identifiant Docker inattendu")
            if kind == "image" and keep_image == "sha256:" + identifier.removeprefix("sha256:"):
                report.skip(name, "pinned reference image")
                continue
            if kind == "volume" and identifier == BUILDER_VOLUME:
                continue
            if kind == "container":
                container_name, = _inspect(kind, identifier, ".Name")
                if container_name == f"/{BUILDER_CONTAINER}":
                    continue
            if not _owns(kind, identifier, labels):
                raise ValueError("étiquettes du projet ou du lot absentes")
        except (OSError, RuntimeError, ValueError) as error:
            report.skip(name, str(error))
            continue
        report.remove(name, partial(_remove, kind, identifier, labels))


def _verify_builder(identifier):
    expected_labels = {"project": PROJECT, "builder": BUILDER}
    labels, driver, options = _inspect("volume", BUILDER_VOLUME, ".Labels", ".Driver", "(len .Options)")
    if not isinstance(labels, dict) or driver != "local" or options != 0:
        raise ValueError("volume d’état local du constructeur non attesté")
    if any(labels.get(key) != value for key, value in expected_labels.items()):
        raise ValueError("volume d’état local du constructeur non attesté par ses étiquettes")

    name, program, mounts, running = _inspect(
        "container", identifier, ".Name", ".Path", ".Mounts", ".State.Running",
    )
    if name != f"/{BUILDER_CONTAINER}" or program not in ("buildkitd", "/usr/bin/buildkitd"):
        raise ValueError("conteneur BuildKit attendu introuvable")
    if not isinstance(mounts, list) or len(mounts) != 1 or not isinstance(mounts[0], dict):
        raise ValueError("montage du volume d’état du constructeur non attesté")
    mount = mounts[0]
    if (mount.get("Type"), mount.get("Name"), mount.get("Destination")) != (
            "volume", BUILDER_VOLUME, "/var/lib/buildkit"):
        raise ValueError("montage du volume d’état du constructeur non attesté")
    if running is not True:
        raise ValueError("constructeur arrêté")


def _buildctl(identifier, *args):
    return _docker("exec", identifier, "/usr/bin/buildctl", "--addr", "unix:///run/buildkit/buildkitd.sock",
                   *args)


def _prune_cache(identifier):
    _verify_builder(identifier)
    _buildctl(identifier, "prune", "--all")


def _clean_cache(report):
    try:
        identifiers = _list("container", f"name=^/{BUILDER_CONTAINER}$")
        if not identifiers:
            if BUILDER_VOLUME in _list("volume", f"name=^{BUILDER_VOLUME}$"):
                report.skip(CACHE, "volume d’état présent sans conteneur BuildKit")
            return
        if len(identifiers) != 1 or not re.fullmatch(r"[0-9a-f]{64}", identifiers[0]):
            raise ValueError("identifiant du constructeur ambigu")
        identifier = identifiers[0]
        _verify_builder(identifier)
        usage = _buildctl(identifier, "du", "--verbose")
        if re.search(r"^Reclaimable:\s*true\s*$", usage, re.MULTILINE):
            report.remove(CACHE, partial(_prune_cache, identifier))
        elif re.search(r"^ID:\s*\S", usage, re.MULTILINE):
            report.skip(CACHE, "aucune entrée de cache récupérable")
        elif not re.search(r"^Total:\s*0\s*B\s*$", usage, re.MULTILINE):
            report.skip(CACHE, "état du cache illisible")
    except (OSError, RuntimeError, ValueError) as error:
        report.skip(CACHE, str(error))


def clean_docker(lot, report, *, keep_image=None):
    labels = {"project": PROJECT}
    if lot is not None:
        labels["lot"] = lot
    try:
        _docker("version", "--format", "{{.Server.Version}}")
    except (OSError, RuntimeError) as error:
        report.skip("Docker", str(error))
        return

    _clean_objects("container", labels, report)
    if lot is None:
        for kind in ("image", "volume", "network"):
            _clean_objects(kind, labels, report, keep_image)
        _clean_cache(report)

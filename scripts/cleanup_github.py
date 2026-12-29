"""Nettoyage GitHub d'un seul essai, nommé : ses caches, ses artefacts et sa branche jetable essai/<essai>.

Les autres caches, artefacts et branches du dépôt ne sont pas traités. La clé d'un cache ne prouve
pas son origine : seule sa référence compte.
"""

import json
import os
import re
import subprocess
from functools import partial
from urllib.parse import quote

from cleanup_git import LOCAL, Unsafe, git, origin

HOST = "github.com"
REPO = "repos/Improba/hydroflow"
TRIAL = re.compile(r"e[0-9]+(?:-[a-z0-9]+)+")
SHA = re.compile(r"[0-9a-f]{40}")


def _gh(path, *options):
    """La sortie d'erreur de gh n'est jamais reprise : elle pourrait citer la requête."""
    try:
        # L'hôte est imposé : GH_HOST pourrait désigner un dépôt homonyme ailleurs.
        result = subprocess.run(["gh", "api", "--hostname", HOST, f"{REPO}/{path}", *options],
                                capture_output=True, text=True, timeout=60, stdin=subprocess.DEVNULL)
    except subprocess.TimeoutExpired:
        raise RuntimeError("délai de GitHub dépassé") from None
    except OSError:
        raise RuntimeError("commande gh indisponible") from None
    except ValueError:
        raise RuntimeError("réponse GitHub inattendue") from None
    if result.returncode:
        raise RuntimeError("requête GitHub refusée")
    return result.stdout


def _items(path, query, read):
    lines = _gh(path, "--paginate", "--jq", query).splitlines()
    try:
        return [read(json.loads(line)) for line in lines if line]
    except (ValueError, KeyError, TypeError, AttributeError):
        raise RuntimeError("réponse GitHub inattendue") from None


def _field(item, name, kind):
    """Type exact : une fois converti, un identifiant décimal désignerait un autre objet."""
    value = item[name]
    if type(value) is not kind:
        raise TypeError(name)
    return value


def _read_cache(item):
    return (_field(item, "ref", str), _field(item, "key", str), _field(item, "id", int),
            _field(item, "size_in_bytes", int))


def _read_artifact(item):
    run = item["workflow_run"]
    # Une exécution venue d'un autre dépôt peut porter le même nom de branche.
    same = run and _field(run, "head_repository_id", int) == _field(run, "repository_id", int)
    return (run["head_branch"] if same else None, _field(item, "name", str), _field(item, "id", int),
            _field(item, "size_in_bytes", int), _field(item, "expired", bool))


def _check_idle(branch):
    name = quote(branch, safe="")
    runs = _items(f"actions/runs?branch={name}&per_page=100", ".workflow_runs[]",
                  lambda run: (run["head_branch"], run["status"]))
    if any(head == branch and status != "completed" for head, status in runs):
        raise RuntimeError("exécution en cours")
    pulls = _items("pulls?state=open&per_page=100", ".[]",
                    lambda pull: (pull["head"]["ref"], pull["base"]["ref"]))
    if any(branch in refs for refs in pulls):
        raise RuntimeError("PR ouverte")


def _tip(root, ref):
    lines = git(root, "ls-remote", "--heads", "origin", ref).splitlines()
    found = {name: sha for sha, _, name in (line.partition("\t") for line in lines)}
    sha = found.get(ref)
    if sha is not None and not SHA.fullmatch(sha):
        raise RuntimeError("réponse Git inattendue")
    return sha


def _delete(path):
    _gh(path, "--method", "DELETE")


def _delete_branch(root, ref, tip):
    origin(root)
    # Le bail impose le SHA listé : une poussée concurrente fait échouer la suppression.
    git(root, "push", "--no-follow-tags", "--recurse-submodules=no",
        f"--force-with-lease={ref}:{tip}", "origin", ":" + ref)


def _plan(root, branch):
    ref = LOCAL + branch
    caches = _items("actions/caches?per_page=100", ".actions_caches[]", _read_cache)
    for found, key, identifier, size in caches:
        if found == ref:
            yield f"cache GitHub {key} ({branch})", partial(_delete, f"actions/caches/{identifier}"), size
    artifacts = _items("actions/artifacts?per_page=100", ".artifacts[]", _read_artifact)
    for found, name, identifier, size, expired in artifacts:
        if found == branch and not expired:
            action = partial(_delete, f"actions/artifacts/{identifier}")
            yield f"artefact GitHub {name} ({branch})", action, size
    tip = _tip(root, ref)
    if tip:
        yield f"branche GitHub {branch}", partial(_delete_branch, root, ref, tip), 0


def _delete_if_idle(branch, delete):
    _check_idle(branch)
    delete()


def clean_github(root, trial, report):
    branch = f"essai/{trial}"
    try:
        if not TRIAL.fullmatch(trial):
            raise RuntimeError("nom d'essai invalide")
        if not os.environ.get("GH_TOKEN"):
            raise RuntimeError("GH_TOKEN absent de l'environnement")
        origin(root)
        _check_idle(branch)
        # Tout est lu avant la première suppression : une liste partielle ne supprime rien.
        plan = list(_plan(root, branch))
    except (Unsafe, RuntimeError) as error:
        report.skip(f"GitHub {branch}", str(error))
        return
    for name, callback, size in plan:
        report.remove(name, partial(_delete_if_idle, branch, callback), size)

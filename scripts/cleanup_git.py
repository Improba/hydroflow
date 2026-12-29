"""Ne retirer que les lots dont la fusion dans main sur origin est vérifiable."""

import os
import re
import subprocess
from functools import partial
from pathlib import Path


ORIGIN = re.compile(
    r"(?:git@github\.com:|ssh://git@github\.com/|https://github\.com/)Improba/hydroflow(?:\.git)?"
)
BRANCH = re.compile(r"(?:feat/)?lot/([A-Za-z0-9][A-Za-z0-9_-]*)")
LOCAL = "refs/heads/"
REMOTE = "refs/remotes/origin/"
UNPROVEN = "commit non poussé ou fusion dans origin/main non prouvée"


class Unsafe(ValueError):
    """Le doute interdit la suppression."""


def git(root, *args):
    command = [
        "git", "--no-optional-locks", "--no-replace-objects", "-c", f"core.hooksPath={os.devnull}",
        "-c", "core.fsmonitor=false", "-c", "remote.origin.mirror=false", *args,
    ]
    try:
        result = subprocess.run(command, cwd=root, capture_output=True, timeout=30, stdin=subprocess.DEVNULL,
                                env=dict(os.environ, GIT_TERMINAL_PROMPT="0", GIT_NO_LAZY_FETCH="1"))
    except (OSError, subprocess.TimeoutExpired):
        raise Unsafe(f"git {args[0]} indisponible") from None
    if result.returncode or (args[0] == "status" and result.stderr):
        raise Unsafe(f"échec de git {args[0]}")
    return os.fsdecode(result.stdout).removesuffix("\n")


def origin(root):
    url = git(root, "remote", "get-url", "--all", "origin")
    push = git(root, "remote", "get-url", "--push", "--all", "origin")
    if not ORIGIN.fullmatch(url) or not ORIGIN.fullmatch(push):
        raise Unsafe("origin ne correspond pas au dépôt du projet")


def refs(root):
    lines = git(root, "for-each-ref", "--format=%(refname) %(objectname) %(symref)", LOCAL, REMOTE)
    fields = (line.split(" ", 2) for line in lines.split("\n") if line)
    return {ref: sha if not sym else "" for ref, sha, sym in fields}


def worktrees(root):
    for record in git(root, "worktree", "list", "--porcelain", "-z").split("\0\0"):
        if record:
            yield {field.partition(" ")[0]: field.partition(" ")[2] for field in record.split("\0")}


def check_tree(root, branch, lot, sha):
    path = root / ".work" / "worktrees" / lot
    matches = [
        tree for tree in worktrees(root)
        if tree.get("branch") == LOCAL + branch or Path(tree["worktree"]) == path
    ]
    if not matches and not os.path.lexists(path):
        return None
    expected = {"worktree": str(path), "branch": LOCAL + branch, "HEAD": sha}
    if matches != [expected] or path.resolve(strict=True) != path or path.is_mount():
        raise Unsafe("espace de travail verrouillé, hors périmètre ou incohérent")
    if Path.cwd().is_relative_to(path):
        raise Unsafe("espace de travail courant")
    common = git(path, "rev-parse", "--path-format=absolute", "--git-common-dir")
    if Path(common) != root / ".git" or git(path, "rev-parse", "--show-toplevel") != str(path):
        raise Unsafe("espace de travail d'un autre dépôt")
    admin = Path(git(path, "rev-parse", "--absolute-git-dir"))
    pending = ("MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "rebase-apply", "rebase-merge", "sequencer")
    if any((admin / marker).exists() for marker in pending):
        raise Unsafe("opération Git en cours")
    if git(path, "status", "--porcelain", "-z", "--ignored", "-uall", "--ignore-submodules=none"):
        raise Unsafe("espace de travail modifié, fichiers non suivis ou ignorés")
    if any(item and not item.startswith("H ") for item in git(path, "ls-files", "-v", "-z").split("\0")):
        raise Unsafe("index Git avec des fichiers exclus du contrôle")
    return path


def verify_merge(root, branch, local):
    origin(root)
    ref = LOCAL + branch
    lines = git(root, "ls-remote", "--heads", "origin", LOCAL + "main", ref)
    remote = {name: sha for sha, name in (line.split("\t") for line in lines.splitlines())}
    tip = remote.get(ref)
    if not local and not tip:
        raise Unsafe("suivi distant périmé, actualiser origin")
    if local and tip and local != tip:
        raise Unsafe("commits non poussés ou branche distante différente")
    head, main = local or tip, remote.get(LOCAL + "main")
    if not main:
        raise Unsafe(UNPROVEN)
    try:
        git(root, "merge-base", "--is-ancestor", head, main)
    except Unsafe:
        squash_merged(root, main, head)
        return tip, True
    return tip, False


def squash_merged(root, main, head):
    """Une fusion par écrasement ne laisse pas d'ascendance : la preuve porte sur le contenu.

    La branche a modifié des fichiers, et la fusionner dans main n'y changerait plus rien.
    Un pilote de fusion ou un sous-module pourrait fausser ce calcul : dans le doute, refus.
    """
    keys = git(root, "config", "--list", "--name-only").splitlines()
    if any(re.fullmatch(r"merge\..+\.driver", key) for key in keys):
        raise Unsafe(f"{UNPROVEN} : pilote de fusion configuré")
    try:
        base = git(root, "merge-base", main, head)
        changes = [line.split("\t")[0].split() for line in
                   git(root, "diff-tree", "-r", base, head).splitlines()]
        if any("160000" in (old.lstrip(":"), new) for old, new, *_ in changes):
            raise Unsafe("sous-module")
        merged = git(root, "merge-tree", "--write-tree", main, head)
        if not changes or merged != git(root, "rev-parse", "--verify", main + "^{tree}"):
            raise Unsafe("contenu absent de main")
    except Unsafe as error:
        detail = " : sous-module modifié" if str(error) == "sous-module" else ""
        raise Unsafe(UNPROVEN + detail) from None


def remove(root, branch, lot, local, tip, tree, squashed):
    origin(root)
    if refs(root).get(LOCAL + branch) != local or check_tree(root, branch, lot, local) != tree:
        raise Unsafe("état local modifié depuis le listage")
    if tree:
        git(root, "worktree", "remove", "--", str(tree))
    if local and squashed:
        # Git ne reconnaît pas une fusion par écrasement. La référence n'est retirée que si
        # elle porte encore le commit vérifié : un commit arrivé entre-temps la sauve.
        git(root, "update-ref", "-d", LOCAL + branch, local)
    elif local:
        git(root, "branch", "-d", "--", branch)
    if tip:
        # Une suppression simple écraserait une poussée concurrente. Le bail impose le SHA vérifié.
        ref = LOCAL + branch
        git(root, "push", "--no-follow-tags", "--recurse-submodules=no",
            f"--force-with-lease={ref}:{tip}", "origin", ":" + ref)


def clean_git(root, lot, report):
    try:
        heads = refs(root)
        names = {name[len(LOCAL if name.startswith(LOCAL) else REMOTE):] for name in heads}
        for tree in worktrees(root):
            path = Path(tree["worktree"])
            if path.parent == root / ".work" / "worktrees" and lot in (None, path.name):
                if tree.get("branch") not in (LOCAL + "lot/" + path.name, LOCAL + "feat/lot/" + path.name):
                    report.skip(str(path.relative_to(root)), "branche du lot absente ou inattendue")
            elif lot is None and path != root and path.parent not in (
                    root / ".work", root / ".work" / "worktrees"):
                # Un listage de phase vide ne doit pas cacher un espace que le script ne gère pas.
                branch = tree.get("branch", "tête détachée").removeprefix(LOCAL)
                report.skip(f"espace de travail {path.name} ({branch})",
                            "hors de .work/worktrees, à retirer à la main après fusion")
    except Unsafe as error:
        report.skip("Git", str(error))
        return
    for branch in sorted(names):
        match = BRANCH.fullmatch(branch)
        if not match or lot not in (None, match[1]):
            continue
        local = heads.get(LOCAL + branch)
        try:
            if local == "" or heads.get(REMOTE + branch) == "":
                raise Unsafe("référence symbolique")
            tree = check_tree(root, branch, match[1], local)
            tip, squashed = verify_merge(root, branch, local)
        except (Unsafe, OSError, RuntimeError) as error:
            report.skip(branch, str(error) if isinstance(error, Unsafe) else "chemin invérifiable")
            continue
        targets = []
        if tree:
            targets.append(str(tree.relative_to(root)))
        if local:
            targets.append("branche locale")
        if tip:
            targets.append("branche distante")
        action = partial(remove, root, branch, match[1], local, tip, tree, squashed)
        report.remove(f"{branch} ({', '.join(targets)})", action)

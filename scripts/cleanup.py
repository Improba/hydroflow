"""Nettoyage Linux du projet. Les opérations passent toutes par le même compte rendu."""

import argparse
import os
import re
import select
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

from cleanup_docker import clean_docker
from cleanup_git import clean_git
from cleanup_github import TRIAL, clean_github

IDENTIFIER = re.compile(r"[a-zA-Z0-9][a-zA-Z0-9_-]*")
ERRORS = (OSError, ValueError, RuntimeError, subprocess.SubprocessError)


class Report:
    def __init__(self, apply):
        self.apply = apply
        self.listed = self.removed = self.skipped = self.size = 0
        self.failed = False

    def skip(self, name, reason):
        self.skipped += 1
        print(f"Conservé : {name} ({reason})")

    def remove(self, name, callback, size=0):
        self.listed += 1
        print(f"Candidat : {name}")
        if self.apply:
            try:
                callback()
            except ERRORS as error:
                self.skip(name, str(error))
                self.failed = True
            else:
                print(f"Supprimé : {name}")
                self.removed += 1
                self.size += size

    def summary(self):
        print(f"Candidats : {self.listed}, supprimés : {self.removed}, signalés : {self.skipped}.")
        print(f"Espace rendu estimé (fichiers mesurés) : {self.size} octets.")


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def inspect_tree(path, cutoff=None):
    """Refuser aussi les liens intermédiaires, dépôts imbriqués et preuves conservées."""
    if path.resolve() != path or not path.is_dir() or path.is_mount():
        raise ValueError("répertoire non sûr")
    if cutoff and path.stat().st_mtime >= cutoff:
        raise ValueError("compilation récente")
    size = 0
    for entry in path.iterdir():
        if entry.name in {".git", "validation", "usage-reserve", "gates", ".env"}:
            raise ValueError(f"{entry.name} protégé")
        if entry.is_symlink() or entry.is_mount():
            raise ValueError("lien ou montage")
        if entry.is_dir():
            size += inspect_tree(entry, cutoff)
        elif entry.is_file():
            info = entry.stat()
            if cutoff and info.st_mtime >= cutoff:
                raise ValueError("compilation récente")
            if info.st_nlink == 1:
                size += info.st_blocks * 512
        else:
            raise ValueError("fichier spécial")
    return size


def temporary(path, report, *, prototype=False, cutoff=None):
    name = "/".join(path.parts[-2:])

    def check():
        size = inspect_tree(path, cutoff)
        repo = path.parents[1] if prototype else path.parents[2]
        if Path(git("-C", str(repo), "rev-parse", "--show-toplevel")) != repo:
            raise ValueError("dépôt inattendu")
        relative = str(path.relative_to(repo))
        if git("-C", str(repo), "ls-files", "--", relative):
            raise ValueError("fichier suivi par Git")
        if prototype:
            marker = path / ".hydroflow"
            if not marker.is_file() or marker.read_text().strip() != "project=hydroflow":
                raise ValueError("prototype sans étiquette")
            if git("-C", str(repo), "check-ignore", "--", relative) != relative:
                raise ValueError("prototype non ignoré")
        return size

    def delete():
        check()
        shutil.rmtree(path)

    try:
        report.remove(name, delete, check())
    except ERRORS as error:
        report.skip(name, error)


def stop_process(record, lot, report):
    """Le descripteur Linux évite d'envoyer le signal à un PID réutilisé."""
    name = f"processus {lot}/{record.name}"
    try:
        if record.is_symlink() or not record.is_file() or not record.name.isdecimal():
            raise ValueError("registre invalide")
        pid = int(record.name)
        if not 1 < pid < 2**31:
            raise ValueError("PID invalide")
        handle = os.pidfd_open(pid)
        try:
            proc = Path("/proc") / record.name
            start = (proc / "stat").read_text().rsplit(")", 1)[1].split()[19]
            if record.read_text().strip() != start or proc.stat().st_uid != os.getuid():
                raise ValueError("identité différente")
            env = (proc / "environ").read_bytes().split(b"\0")
            if f"HYDROFLOW_LOT={lot}".encode() not in env:
                raise ValueError("étiquette absente")

            def terminate():
                poller = select.poll()
                poller.register(handle, select.POLLIN)
                signal.pidfd_send_signal(handle, signal.SIGTERM)
                if not poller.poll(2000):
                    raise ValueError("arrêt non confirmé")
                record.unlink()

            report.remove(name, terminate)
        finally:
            os.close(handle)
    except ERRORS as error:
        report.skip(name, error)


def local_files(root, lot, prototype, report):
    work = root / ".work"
    if work.is_symlink() or work.is_mount():
        report.skip(".work", "racine non sûre")
        return
    folders = ["pids", "lots"] if lot else ["pids", "lots", "build", "expired"]
    try:
        entries = sorted(work.iterdir()) if work.is_dir() else []
    except OSError:
        report.skip(".work", "racine illisible")
        return
    if not lot:
        # Un reste inconnu, comme un clone de porte, est signalé plutôt que passé sous silence.
        for path in entries:
            if path.name not in {*folders, "worktrees"}:
                report.skip(f".work/{path.name}", "emplacement non géré par le script")
    for folder in folders:
        base = work / folder
        if base.is_symlink() or base.is_mount():
            report.skip(folder, "racine non sûre")
            continue
        if not base.is_dir():
            continue
        for path in sorted(base.iterdir()):
            if lot and path.name != lot:
                continue
            if (not IDENTIFIER.fullmatch(path.name) or path.is_symlink() or not path.is_dir()
                    or path.is_mount() or path.name in {"validation", "usage-reserve", "gates"}):
                report.skip(path.name, "emplacement non géré")
            elif folder == "pids":
                for record in path.iterdir():
                    stop_process(record, path.name, report)
            else:
                cutoff = time.time() - 14 * 86400 if folder == "build" else None
                temporary(path, report, cutoff=cutoff)
    if prototype:
        path = root.parent / "conception" / "essais" / prototype
        if path.exists():
            temporary(path, report, prototype=True)


def main():
    parser = argparse.ArgumentParser(
        prog="scripts/clean.sh", allow_abbrev=False, description=__doc__,
        usage=("%(prog)s {lot ID | phase [--prototype SUJET | --trial ESSAI | "
               "--keep-image ID]} [--apply]"),
    )
    parser.add_argument("scope", choices=["lot", "phase"])
    parser.add_argument("lot", nargs="?")
    parser.add_argument("--prototype", metavar="SUJET", help="prototype jetable de la phase")
    parser.add_argument("--trial", metavar="ESSAI", help="ne traiter que l'essai GitHub essai/ESSAI")
    parser.add_argument("--keep-image", metavar="ID", help="retain one pinned reference image by full ID")
    parser.add_argument("--apply", action="store_true", help="supprimer les candidats sûrs")
    args = parser.parse_args()
    if args.keep_image is not None:
        if args.scope != "phase" or args.trial or args.prototype:
            parser.error("--keep-image requires phase without --trial or --prototype")
        if not re.fullmatch(r"sha256:[0-9a-f]{64}", args.keep_image):
            parser.error("--keep-image expects a full sha256 image ID")
    if args.scope == "lot" and (not args.lot or args.prototype or args.trial is not None):
        parser.error("un lot exige un identifiant et n'accepte ni prototype ni essai")
    if args.scope == "phase" and args.lot:
        parser.error("la portée phase ne prend pas d'identifiant de lot")
    for value in (args.lot, args.prototype):
        if value is not None and not IDENTIFIER.fullmatch(value):
            parser.error("identifiant simple requis")
    if args.trial is not None and args.prototype:
        parser.error("--trial et --prototype s'excluent")
    if args.trial is not None and not TRIAL.fullmatch(args.trial):
        parser.error("nom d'essai requis, par exemple e7-ci")
    root = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir")).resolve().parent
    if root / ".git" != Path(git("-C", str(root), "rev-parse", "--absolute-git-dir")):
        parser.error("clone principal introuvable")

    report = Report(args.apply)
    print("Nettoyage demandé" if args.apply else "Listage seul, aucune suppression")
    if args.trial:
        clean_github(root, args.trial, report)
    else:
        local_files(root, args.lot, args.prototype, report)
        clean_git(root, args.lot, report)
        clean_docker(args.lot, report, keep_image=args.keep_image)
    report.summary()
    return int(report.failed)


if __name__ == "__main__":
    sys.exit(main())

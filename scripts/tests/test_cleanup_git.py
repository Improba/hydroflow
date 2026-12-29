"""Nettoyage de vrais espaces Git avec un dépôt distant local, réseau interdit."""

import os
import re
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from scripts import cleanup_git


class Report:
    def __init__(self, apply):
        self.apply = apply
        self.skipped = {}
        self.removed = []

    def skip(self, name, reason):
        self.skipped[name] = reason

    def remove(self, name, callback, size=0):
        self.removed.append(name)
        if self.apply:
            callback()


class GitCleanup(unittest.TestCase):
    def setUp(self):
        work = Path(__file__).resolve().parents[2] / ".work"
        work.mkdir(exist_ok=True)
        folder = tempfile.TemporaryDirectory(dir=work)
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.remote = self.root / "distant.git"
        self.tree = self.root / ".work" / "worktrees" / "A"
        self.branch = "feat/lot/A"
        env = patch.dict(os.environ, PATH=os.environ["PATH"], HOME=str(self.root), clear=True,
                         GIT_ALLOW_PROTOCOL="file", GIT_CONFIG_NOSYSTEM="1")
        env.start()
        self.addCleanup(env.stop)
        url = patch.object(cleanup_git, "ORIGIN", re.compile(re.escape(str(self.remote))))
        url.start()
        self.addCleanup(url.stop)
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "Test")
        self.git("config", "user.email", "test@example.invalid")
        self.git("init", "-q", "--bare", "-b", "main", str(self.remote))
        self.git("remote", "add", "origin", str(self.remote))
        (self.root / ".gitignore").write_text(".work/\ncache/\n", encoding="utf-8")
        self.git("add", ".gitignore")
        self.git("commit", "-qm", "Départ")
        self.git("worktree", "add", "-qb", self.branch, str(self.tree))
        self.git("push", "origin", "main", self.branch)

    def git(self, *args, cwd=None):
        command = ["git", "-c", f"core.hooksPath={os.devnull}", *args]
        result = subprocess.run(command, cwd=cwd or self.root, text=True, capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout.strip()

    def clean(self, lot="A", apply=True):
        report = Report(apply)
        cleanup_git.clean_git(self.root, lot, report)
        return report

    def preserved(self, reason):
        report = self.clean()
        self.assertFalse(report.removed)
        self.assertIn(reason, report.skipped[self.branch])
        self.assertTrue(self.tree.exists())
        self.assertIn(self.branch, self.git("branch"))
        self.assertIn(self.branch, self.git("branch", cwd=self.remote))

    def test_modified(self):
        (self.tree / ".gitignore").write_text("à garder", encoding="utf-8")
        self.preserved("modifié")

    def test_ignored(self):
        cache = self.tree / "cache"
        cache.mkdir()
        (cache / "preuve").touch()
        self.preserved("ignorés")
        self.assertTrue((cache / "preuve").exists())

    def test_unpushed_then_unmerged(self):
        self.git("commit", "-qm", "Nouveau", "--allow-empty", cwd=self.tree)
        self.preserved("non poussés")
        self.git("push", "origin", self.branch)
        self.preserved("non prouvée")

    def test_wrong_push_url(self):
        self.git("remote", "set-url", "--push", "origin", str(self.root))
        self.preserved("origin")

    def test_wrong_location(self):
        self.git("worktree", "move", str(self.tree), "ailleurs")
        self.tree = self.root / "ailleurs"
        self.preserved("hors périmètre")

    def test_hidden_changes(self):
        self.git("update-index", "--assume-unchanged", ".gitignore", cwd=self.tree)
        (self.tree / ".gitignore").write_text("à garder", encoding="utf-8")
        self.preserved("index")

    def test_concurrent_push(self):
        ref = "refs/heads/lot/B"
        self.git("push", "origin", "main:" + ref)

        def intervene(report, name, callback):
            self.git("commit", "-qm", "Concurrent", "--allow-empty")
            self.git("push", "origin", "main:" + ref)
            callback()

        with patch.object(Report, "remove", intervene), self.assertRaisesRegex(ValueError, "git push"):
            self.clean("B")
        self.assertEqual(self.git("rev-parse", ref, cwd=self.remote), self.git("rev-parse", "main"))

    def test_merged(self):
        self.git("commit", "-qm", "Apport", "--allow-empty", cwd=self.tree)
        self.git("merge", "--ff-only", self.branch)
        self.git("push", "origin", "main", self.branch)
        self.assertFalse(self.clean(lot="B").removed)
        preview = self.clean(apply=False)
        self.assertFalse(preview.skipped)
        self.assertEqual(len(preview.removed), 1)
        self.assertTrue(self.tree.exists())
        self.assertIn(self.branch, self.git("branch", cwd=self.remote))
        self.assertEqual(self.clean().removed, preview.removed)
        self.assertFalse(self.tree.exists())
        self.assertNotIn(self.branch, self.git("branch"))
        self.assertNotIn(self.branch, self.git("branch", cwd=self.remote))
        self.assertFalse(self.clean().removed)

    def test_squash_merge_is_kept_and_reported(self):
        (self.tree / "apport").write_text("contenu", encoding="utf-8")
        self.git("add", "apport", cwd=self.tree)
        self.git("commit", "-qm", "Apport", cwd=self.tree)
        self.git("merge", "--squash", self.branch)
        self.git("commit", "-qm", "Apport écrasé")
        self.git("push", "origin", "main", self.branch)
        self.preserved("non prouvée par ascendance")

    def test_phase_reports_unmanaged_trees(self):
        outside = [self.root / "voisin", self.root / ".work" / "ailleurs"]
        for number, path in enumerate(outside):
            self.git("worktree", "add", "-qb", f"feat/voisin{number}", str(path))
        report = self.clean(None, apply=False)
        for number, path in enumerate(outside):
            self.assertIn("hors de", report.skipped[f"espace de travail {path} (feat/voisin{number})"])
        lot = self.clean("A", apply=False)
        self.assertFalse(any(name.startswith("espace de travail") for name in lot.skipped))
        self.assertTrue(all(path.exists() for path in outside))

    def test_phase_reports_tree_in_place_of_managed_folder(self):
        self.git("worktree", "remove", str(self.tree))
        managed = self.root / ".work" / "worktrees"
        managed.rmdir()
        self.git("worktree", "add", "-qb", "feat/voisin", str(managed))
        report = self.clean(None, apply=False)
        self.assertIn(f"espace de travail {managed} (feat/voisin)", report.skipped)
        self.assertTrue(managed.exists())

    def test_reports_managed_tree_without_usable_branch(self):
        dotted = self.root / ".work" / "worktrees" / "A.1"
        orphan = self.root / ".work" / "worktrees" / "B"
        self.git("worktree", "add", "-qb", "feat/lot/A.1", str(dotted))
        self.git("worktree", "add", "-q", "--detach", str(orphan))
        self.git("switch", "-q", "--orphan", "feat/lot/B", cwd=orphan)
        for scope, names in ((None, ("A.1", "B")), ("B", ("B",))):
            report = self.clean(scope, apply=True)
            for name in names:
                reason = report.skipped[f".work/worktrees/{name}"]
                self.assertIn("sans commit ou identifiant invalide", reason)
        self.assertTrue(dotted.exists() and orphan.exists())

    def test_phase_includes_remote_only(self):
        self.git("push", "origin", "main:refs/heads/lot/B", "main:refs/heads/feat/autre")
        self.git("worktree", "lock", str(self.tree))
        report = self.clean(None)
        self.assertIn(self.branch, report.skipped)
        branches = self.git("branch", cwd=self.remote)
        self.assertNotIn("lot/B", branches)
        self.assertIn("feat/autre", branches)
        self.assertIn("main", branches)

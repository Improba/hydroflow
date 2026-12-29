"""Témoins du nettoyage GitHub : API simulée, réseau interdit. Un seul témoin emploie un vrai dépôt Git."""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import cleanup_github as cleanup

TRIAL = "e7-ci"
BRANCH = f"essai/{TRIAL}"
REF = f"refs/heads/{BRANCH}"
SHA = "a" * 40
IDLE = ("actions/runs", "pulls")
LISTED = ("actions/caches", "actions/artifacts")


class Report:
    def __init__(self, apply):
        self.apply = apply
        self.actions = {}
        self.skipped = {}

    def skip(self, name, reason):
        self.skipped[name] = str(reason)

    def remove(self, name, callback, size=0):
        self.actions[name] = callback
        if self.apply:
            try:
                callback()
            except (RuntimeError, ValueError) as error:
                self.skip(name, error)


def cache(identifier, key, ref):
    return {"id": identifier, "key": key, "ref": ref, "size_in_bytes": 10}


def artifact(identifier, branch, head=1):
    run = {"head_branch": branch, "head_repository_id": head, "repository_id": 1}
    return {"id": identifier, "name": "mesures", "expired": False, "size_in_bytes": 1, "workflow_run": run}


class GitHubCleanup(unittest.TestCase):
    def setUp(self):
        self.deleted = []
        self.failing = None
        self.after_listing = lambda: None
        self.answers = {
            "actions/runs": [{"head_branch": "main", "status": "in_progress"}],
            "pulls": [{"head": {"ref": "lot/D0-1"}, "base": {"ref": "main"}}],
            "actions/caches": [
                cache(1, "e7-rust", REF), cache(2, "node", REF), cache(3, "e7-x", "refs/heads/main"),
                cache(4, "e12-prod", "refs/pull/3/merge"), cache(5, "e7-rust", "refs/heads/essai/e1-rendu")],
            "actions/artifacts": [
                artifact(6, BRANCH), artifact(7, "main"), artifact(8, "essai/e1-rendu"),
                artifact(9, BRANCH, head=2), {**artifact(10, BRANCH), "workflow_run": None}],
        }
        env = dict(GH_TOKEN="essai", GH_HOST="ailleurs.invalid")
        for patcher in (patch.dict(os.environ, env), patch.object(cleanup.subprocess, "run", self.gh),
                        patch.object(cleanup, "origin"), patch.object(cleanup, "git", self.git)):
            patcher.start()
            self.addCleanup(patcher.stop)

    def git(self, root, command, *args):
        if command == "push":
            self.deleted.append(args[-1])
            return ""
        self.assertEqual((command, args[-1]), ("ls-remote", REF))
        self.after_listing()
        return f"{SHA}\t{REF}\n"

    def gh(self, command, **_):
        host = command[command.index("--hostname") + 1] if "--hostname" in command else os.environ["GH_HOST"]
        self.assertEqual(host, "github.com")
        path = next(item for item in command if item.startswith("repos/"))
        path = path.removeprefix("repos/Improba/hydroflow/")
        if "DELETE" in command:
            self.deleted.append(path)
            return subprocess.CompletedProcess(command, 0, "", "")
        name = path.split("?")[0]
        if name == self.failing:
            return subprocess.CompletedProcess(command, 1, "", "secret")
        answer = self.answers[name]
        text = answer if isinstance(answer, str) else "\n".join(map(json.dumps, answer))
        return subprocess.CompletedProcess(command, 0, text, "")

    def clean(self, apply=True, trial=TRIAL):
        report = Report(apply)
        cleanup.clean_github(Path("."), trial, report)
        return report

    def assert_intact(self, reason, **options):
        report = self.clean(**options)
        self.assertEqual(list(report.skipped.values()), [reason])
        self.assertEqual((report.actions, self.deleted), ({}, []))

    def test_lists_without_deleting(self):
        self.assertEqual(len(self.clean(apply=False).actions), 4)
        self.assertEqual(self.deleted, [])

    def test_only_the_named_trial_is_deleted(self):
        self.assertEqual(self.clean().skipped, {})
        self.assertEqual(self.deleted, ["actions/caches/1", "actions/caches/2", "actions/artifacts/6",
                                        ":" + REF])

    def test_cache_key_alone_never_suffices(self):
        self.answers["actions/caches"] = [cache(3, "e7-x", "refs/heads/main"),
                                          cache(4, "e12-prod", "refs/pull/3/merge")]
        self.answers["actions/artifacts"] = []
        self.assertEqual(list(self.clean().actions), [f"branche GitHub {BRANCH}"])

    def test_identifiers_are_strict_integers(self):
        for path in LISTED:
            for identifier in (1.0, 1.9, True, "1", None):
                changed = [{**self.answers[path][0], "id": identifier}]
                with self.subTest(path, id=identifier), patch.dict(self.answers, {path: changed}):
                    self.assert_intact("réponse GitHub inattendue")

    def test_open_pull_request_or_running_workflow_protects(self):
        source = {"head": {"ref": BRANCH}, "base": {"ref": "main"}}
        target = {"head": {"ref": "lot/A"}, "base": {"ref": BRANCH}}
        run = {"head_branch": BRANCH, "status": "queued"}
        cases = (("pulls", source, "PR ouverte"), ("pulls", target, "PR ouverte"),
                 ("actions/runs", run, "exécution en cours"))
        for path, item, reason in cases:
            busy = [*self.answers[path], item]
            with self.subTest(reason, moment="avant le listage"), patch.dict(self.answers, {path: busy}):
                self.assert_intact(reason)
            with self.subTest(reason, moment="après le listage"), patch.dict(self.answers):
                self.after_listing = lambda: self.answers.update({path: busy})
                report = self.clean()
                self.assertEqual((len(report.actions), set(report.skipped.values())), (4, {reason}))
                self.assertEqual((len(report.skipped), self.deleted), (4, []))
                self.after_listing = lambda: None

    def test_failed_or_unexpected_answer_deletes_nothing(self):
        for path in (*IDLE, *LISTED):
            with self.subTest(path, cas="refus"):
                self.failing = path
                self.assert_intact("requête GitHub refusée")
                self.failing = None
            for answer in ("<html>", "[]", "null", '{"autre": 1}'):
                with self.subTest(path, answer=answer), patch.dict(self.answers, {path: answer}):
                    self.assert_intact("réponse GitHub inattendue")

    def test_missing_command_token_name_or_origin_stops(self):
        unreadable = UnicodeDecodeError("utf-8", b"\xff", 0, 1, "illisible")
        for error, reason in ((FileNotFoundError(), "commande gh indisponible"),
                              (unreadable, "réponse GitHub inattendue")):
            with patch.object(cleanup.subprocess, "run", side_effect=error):
                self.assert_intact(reason)
        with patch.dict(os.environ, GH_TOKEN=""):
            self.assert_intact("GH_TOKEN absent de l'environnement")
        for trial in ("", "e7", "E7-ci", "../main", "e7-ci/x", "e7-*"):
            self.assert_intact("nom d'essai invalide", trial=trial)
        with patch.object(cleanup, "origin", side_effect=cleanup.Unsafe("origin étranger")):
            self.assert_intact("origin étranger")


class BranchLease(unittest.TestCase):
    def test_push_after_listing_keeps_the_branch(self):
        work = Path(__file__).resolve().parents[2] / ".work"
        work.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=work) as folder, patch.object(cleanup, "origin"):
            def git(*args):
                subprocess.run(["git", *args], cwd=folder, check=True, capture_output=True)

            git("init", "-q", "-b", "main")
            git("remote", "add", "origin", folder)
            identity = ("-c", "user.name=Test", "-c", "user.email=test@example.invalid")
            git(*identity, "commit", "-qm", "Listé", "--allow-empty")
            git("branch", BRANCH)
            listed = cleanup._tip(folder, REF)
            git(*identity, "commit", "-qm", "Poussé ensuite", "--allow-empty")
            git("branch", "-f", BRANCH)
            with self.assertRaisesRegex(cleanup.Unsafe, "échec de git push"):
                cleanup._delete_branch(folder, REF, listed)
            current = cleanup._tip(folder, REF)
            self.assertNotEqual(current, listed)
            cleanup._delete_branch(folder, REF, current)
            self.assertIsNone(cleanup._tip(folder, REF))


if __name__ == "__main__":
    unittest.main()

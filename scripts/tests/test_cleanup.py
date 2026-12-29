"""Témoin de bout en bout, sans Docker ni accès à un dépôt distant."""

import os
import shutil
import signal
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CLEAN = ROOT / "scripts/clean.sh"


class CleanupTests(unittest.TestCase):
    def setUp(self):
        work = ROOT / ".work"
        work.mkdir(exist_ok=True)
        folder = tempfile.TemporaryDirectory(dir=work)
        self.addCleanup(folder.cleanup)
        self.base = Path(folder.name)
        self.repo = self.base / "clone"
        self.repo.mkdir()
        tools = self.base / "bin"
        tools.mkdir()
        for name in ("bash", "git", "python3", "dirname"):
            (tools / name).symlink_to(shutil.which(name))
        self.env = dict(os.environ, PATH=str(tools), GIT_CONFIG_GLOBAL=os.devnull, GIT_ALLOW_PROTOCOL="file")
        self.git("init", "-q", "-b", "main")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                 "commit", "-qm", "Départ", "--allow-empty")
        self.work = self.repo / ".work"
        self.files = self.work / "lots" / "A"
        self.files.mkdir(parents=True)
        (self.files / "temp").write_text("jetable")

    def git(self, *args):
        subprocess.run(["git", *args], cwd=self.repo, env=self.env, check=True, capture_output=True)

    def clean(self, *args, cwd=None, code=0):
        result = subprocess.run([CLEAN, *args], text=True, capture_output=True,
                                cwd=cwd or self.repo, env=self.env)
        self.assertEqual(result.returncode, code, result.stderr + result.stdout)
        return result.stdout

    def process(self, register):
        proc = subprocess.Popen(["sleep", "60"], env=dict(os.environ, HYDROFLOW_LOT="A"))
        self.addCleanup(proc.wait)
        self.addCleanup(proc.kill)
        if register:
            record = self.work / "pids" / "A" / str(proc.pid)
            record.parent.mkdir(parents=True)
            record.write_text(Path(f"/proc/{proc.pid}/stat").read_text().rsplit(")", 1)[1].split()[19])
        return proc

    def test_preview_then_apply(self):
        tree = self.work / "worktrees" / "A"
        self.git("worktree", "add", "-qb", "feat/lot/A", str(tree))
        protected = [self.repo / "hors-travail", tree / "modification",
                     self.work / "lots" / "B" / "autre", self.repo / "validation" / "preuve"]
        for path in protected:
            path.parent.mkdir(exist_ok=True, parents=True)
            path.touch()
        tagged = self.process(True)
        other = self.process(False)
        preview = self.clean("lot", "A")
        self.assertIn("Candidat : lots/A", preview)
        self.assertTrue(self.files.exists())
        self.assertIsNone(tagged.poll())
        applied = self.clean("lot", "A", "--apply")
        self.assertIn("espace de travail modifié", applied)
        self.assertIn("Supprimé : lots/A", applied)
        self.assertFalse(self.files.exists())
        self.assertEqual(tagged.wait(timeout=3), -signal.SIGTERM)
        self.assertIsNone(other.poll())
        self.assertTrue(all(path.exists() for path in protected))
        print(preview + applied, end="")
        print("Intacts : arbre modifié, fichier externe, autre lot, preuve, PID non inscrit.")

    def test_proof_and_symlink(self):
        (self.files / "validation").mkdir()
        (self.files.parent / "B").symlink_to(self.repo)
        (self.work / "gate-clone").mkdir()
        self.assertNotIn("gate-clone", self.clean("lot", "A"))
        result = self.clean("phase", "--apply")
        self.assertIn("Conservé : .work/gate-clone (emplacement non géré par le script)", result)
        self.assertTrue((self.work / "gate-clone").is_dir())
        self.assertIn("validation protégé", result)
        self.assertTrue((self.files / "temp").exists())
        self.assertTrue((self.files.parent / "B").is_symlink())

    def test_prototype_from_linked_tree(self):
        design = self.base / "conception"
        trial = design / "essais" / "exemple"
        trial.mkdir(parents=True)
        reserve = design / "usage-reserve"
        reserve.mkdir()
        self.git("-C", str(design), "init", "-q")
        (design / ".gitignore").write_text("essais/\n")
        tree = self.work / "worktrees" / "B"
        self.git("worktree", "add", "-q", "--detach", str(tree))
        args = ("phase", "--prototype", "exemple", "--apply")
        self.clean(*args, cwd=tree)
        self.assertTrue(trial.exists())
        (trial / ".hydroflow").write_text("project=hydroflow")
        self.clean(*args, cwd=tree)
        self.assertFalse(trial.exists())
        self.assertTrue(reserve.exists())

    def test_old_build_with_new_content(self):
        cache = self.work / "build" / "old"
        cache.mkdir(parents=True)
        product = cache / "recent"
        product.touch()
        os.utime(cache, (1, 1))
        self.clean("phase", "--apply")
        self.assertTrue(product.exists())
        os.utime(product, (1, 1))
        self.clean("phase", "--apply")
        self.assertFalse(cache.exists())

    def test_invalid_arguments(self):
        self.clean("lot", "A", "--app", code=2)
        for args in (("lot",), ("lot", ".."), ("lot", "A/B"), ("phase", "--prototype", "../usage-reserve")):
            self.clean(*args, "--apply", code=2)
        self.assertTrue(self.files.exists())

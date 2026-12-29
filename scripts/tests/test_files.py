"""Les contrôles lisent un vrai index Git, sans modifier celui de la session."""

import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parents[1]


class FileChecks(unittest.TestCase):
    def setUp(self):
        work = SCRIPTS.parent / ".work"
        work.mkdir(exist_ok=True)
        folder = tempfile.TemporaryDirectory(dir=work)
        self.addCleanup(folder.cleanup)
        self.repo = Path(folder.name)
        subprocess.run(["git", "init", "-q"], cwd=self.repo, check=True)
        self.track(".linelimit-allow", "")

    def track(self, name, text):
        path = self.repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        subprocess.run(["git", "add", "-f", "--", name], cwd=self.repo, check=True)

    def check(self, rule, expected, message=""):
        command = [SCRIPTS / "check_lines.sh"] if rule == "lines" else [
            "python3", SCRIPTS / "check_files.py", rule
        ]
        result = subprocess.run(command, cwd=self.repo, text=True, capture_output=True)
        self.assertEqual(result.returncode, expected, result.stderr + result.stdout)
        self.assertIn(message, result.stdout)

    def test_code_and_tests(self):
        for name in ("source.rs", "tests/un test.py", "script", "page.tsx", "style.css"):
            with self.subTest(name=name):
                self.track(name, "\n" * 500 + "#")
                self.check("lines", 1, f"{name} contient 501")
                self.track(name, "\n" * 500)
                self.check("lines", 0, f"{name} atteint 500")

    def test_warning(self):
        self.track("source.py", "\n" * 400)
        self.check("lines", 0, "atteint 400")

    def test_documents(self):
        self.track("docs/README.md", "\n" * 501)
        self.check("lines", 0, "atteint 501")
        for name in ("README.md", "AGENTS.md"):
            self.track(name, "\n" * 151)
            self.check("lines", 1, f"{name} contient 151")
            self.track(name, "\n" * 150)
            self.check("lines", 0)

    def test_exception_requires_reason(self):
        self.track("input.csv", "\n" * 501)
        self.track(".linelimit-allow", "input.csv\n")
        self.check("lines", 1)
        self.track(".linelimit-allow", "input.csv\tdonnées\n")
        self.check("lines", 0)

    def test_width(self):
        self.track("scripts/hello.sh", "#" * 111)
        self.check("format", 1, "hello.sh:1")
        self.track("scripts/hello.sh", "#" * 110)
        self.check("format", 0)

    def test_tracked_env(self):
        (self.repo / ".env").touch()
        self.check("secrets", 0)
        self.track("nested/.env", "")
        self.check("secrets", 1, "nested/.env")
        self.track(".env.local", "")
        self.check("secrets", 1, ".env.local")

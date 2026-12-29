"""Inventaire Git et lecture de la copie de travail."""

import os
import subprocess
from pathlib import PurePosixPath


def read_text(path):
    with path.open("rb") as file:
        prefix = file.read(8192)
        if prefix.startswith((b"\xff\xfe", b"\xfe\xff")):
            encoding = "utf-16"
        elif b"\0" in prefix:
            return None
        else:
            encoding = "utf-8-sig"
        try:
            return (prefix + file.read()).decode(encoding)
        except UnicodeDecodeError:
            return None


class Repository:
    def __init__(self, root):
        output = subprocess.check_output(["git", "ls-files", "-z", "--cached"], cwd=root)
        self.files = {}
        self.directories = set()
        for name in sorted(set(output.split(b"\0")) - {b""}):
            relative = PurePosixPath(os.fsdecode(name))
            path = root / relative
            if path.resolve() != path or not path.is_file():
                continue
            self.files[relative] = read_text(path)
            self.directories.update(relative.parents)

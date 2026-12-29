"""Inventaire Git et lecture de la copie de travail."""

import os
import re
import subprocess
from pathlib import PurePosixPath

CONTROL_BYTES = re.compile(rb"[\x00-\x08\x0e-\x1f]")


def read_text(path):
    with path.open("rb") as file:
        prefix = file.read(8192)
        if prefix.startswith((b"\xff\xfe\0\0", b"\0\0\xfe\xff")):
            return (prefix + file.read()).decode("utf-32", errors="replace")
        if prefix.startswith((b"\xff\xfe", b"\xfe\xff")):
            return (prefix + file.read()).decode("utf-16", errors="replace")
        if not CONTROL_BYTES.search(prefix):
            content = prefix + file.read()
            if not CONTROL_BYTES.search(content):
                try:
                    return content.decode("utf-8-sig")
                except UnicodeDecodeError:
                    return content.decode("latin-1")
    return None


class Repository:
    def __init__(self, root):
        output = subprocess.check_output(["git", "ls-files", "-z", "--cached"], cwd=root)
        self.files = {}
        self.directories = set()
        for name in sorted(set(output.split(b"\0")) - {b""}):
            relative = PurePosixPath(os.fsdecode(name))
            path = root / relative
            if path.is_symlink() or not path.is_file() or path.resolve() != path:
                continue
            self.files[relative] = read_text(path)
            self.directories.update(relative.parents)

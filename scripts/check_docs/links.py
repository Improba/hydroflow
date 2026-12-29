"""Vérification des liens et résolution de leurs destinations locales."""

import posixpath
import re
from pathlib import PurePosixPath
from urllib.parse import unquote, urlsplit

from . import markdown

MARKDOWN = {".md", ".markdown"}
HTML = {".html", ".htm", ".svg"}
LINE_RANGE = re.compile(r"L([1-9][0-9]*)(?:-L([1-9][0-9]*))?")


class Documents:
    def __init__(self, repository):
        self.repository = repository
        self.anchors = {}
        self.references = {}
        self.destinations = {}
        self.errors = []

        pages = {}
        for path, content in repository.files.items():
            if content is None:
                continue
            suffix = path.suffix.lower()
            if suffix in MARKDOWN:
                page = markdown.prepare(content)
                self.anchors[path] = markdown.anchors(page)
                self.references[path] = markdown.definitions(page)
                pages[path] = markdown.links(page, self.references[path])
            elif suffix in HTML:
                tags = markdown.Tags(content)
                self.anchors[path] = tags.anchors
                pages[path] = tags.links

        for path, links in pages.items():
            self.destinations[path] = set()
            for link in links:
                target, error = self.resolve(path, link.target)
                if error:
                    self.errors.append(f"{path}:{link.line}: {error} : {link.target!r}")
                elif target in repository.files:
                    self.destinations[path].add(target)

    def resolve(self, source, target):
        try:
            parts = urlsplit(target)
            path = unquote(parts.path, errors="strict")
            anchor = unquote(parts.fragment, errors="strict")
        except ValueError:
            return None, "lien invalide"

        if parts.scheme in {"http", "https"} or target.startswith("//"):
            return (None, None) if parts.hostname else (None, "adresse externe invalide")
        if parts.scheme:
            return None, None

        if path:
            relative = path.lstrip("/") if path.startswith("/") else str(source.parent / path)
            destination = PurePosixPath(posixpath.normpath(relative))
        else:
            destination = source

        if destination not in self.repository.files and destination not in self.repository.directories:
            return None, "lien local cassé"
        if path.endswith("/") and destination not in self.repository.directories:
            return None, "lien local cassé"
        if anchor and not self.has_anchor(destination, anchor):
            return None, "ancre locale introuvable"
        return destination, None

    def has_anchor(self, path, anchor):
        if path in self.anchors:
            return anchor in self.anchors[path]
        content = self.repository.files.get(path)
        match = LINE_RANGE.fullmatch(anchor)
        if content is None or match is None:
            return False
        line_count = len(content.splitlines())
        first = int(match[1])
        last = int(match[2]) if match[2] else first
        return 1 <= first <= last <= line_count

    def has_proof(self, source, proof):
        for link in markdown.links(proof, self.references.get(source, {})):
            if link.image or not link.target:
                continue
            destination, error = self.resolve(source, link.target)
            external = link.target.lower().startswith(("https://", "http://", "//"))
            if not error and (destination in self.repository.files or external):
                return True
        return False

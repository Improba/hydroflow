"""Extraction des liens et des ancres dans les documents Markdown."""

import re
import string
import unicodedata
from dataclasses import dataclass
from html import unescape
from html.parser import HTMLParser

LABEL = r"\[(?P<label>(?:\\.|[^\[\]\\\n]|\[[^\[\]\n]*\])*)\]"
DESTINATION = r"(?P<target><[^<>\n]*>|(?:\\.|[^()\s<>\\]|\((?:\\.|[^()\s\\])*\))*)"
TITLE = r"""(?:[ \t]+(?:"[^"\n]*"|'[^'\n]*'|\([^)\n]*\)))?"""
DEFINITION = re.compile(rf"(?m)^ {{0,3}}{LABEL}:[ \t]*{DESTINATION}{TITLE}[ \t]*$")
LINK_SYNTAX = re.compile(
    rf"(?<!\\)(?P<image>!)?{LABEL}(?:\(\s*{DESTINATION}{TITLE}\s*\)|\[(?P<reference>[^\[\]\n]*)\])?"
)
AUTOLINK = re.compile(r"<((?:https?://)[^\s<>]+)>", re.IGNORECASE)
CODE_FENCE = re.compile(r"^ {0,3}(?P<fence>`{3,}|~{3,})(?P<rest>.*)$")
INLINE_CODE = re.compile(r"(?<![\\`])(`+)(?!`)(.+?)(?<!`)\1(?!`)", re.DOTALL)
ATX_HEADING = re.compile(r"^ {0,3}#{1,6}(?:[ \t]+|$)(.*?)(?:[ \t]+#+)?[ \t]*$")
SETEXT_HEADING = re.compile(r"^ {0,3}(?:=+|-+)[ \t]*$")
MASK = re.compile(r"[^\n]")
ESCAPE = re.compile(r"\\([" + re.escape(string.punctuation) + r"])")


@dataclass(frozen=True)
class Link:
    target: str
    line: int
    image: bool = False


class Tags(HTMLParser):
    def __init__(self, content):
        super().__init__()
        self.anchors = set()
        self.links = []
        self.feed(content)
        self.close()

    def handle_starttag(self, tag, attrs):
        attributes = dict(attrs)
        if attributes.get("id"):
            self.anchors.add(attributes["id"])
        if tag == "a" and attributes.get("name"):
            self.anchors.add(attributes["name"])
        if tag == "a" and attributes.get("href") is not None:
            self.links.append(Link(attributes["href"], self.getpos()[0]))
        if tag in {"img", "source", "video", "audio", "iframe"} and attributes.get("src") is not None:
            self.links.append(Link(attributes["src"], self.getpos()[0], image=True))


def mask(content):
    return MASK.sub(" ", content)


def without_code_blocks(content):
    fence = ""
    lines = []
    for line in content.splitlines(keepends=True):
        match = CODE_FENCE.match(line)
        if fence:
            lines.append(mask(line))
            if match and match["fence"].startswith(fence):
                if not match["rest"].strip():
                    fence = ""
        elif match:
            fence = match["fence"]
            lines.append(mask(line))
        else:
            lines.append(line)
    return "".join(lines)


def prepare(content):
    without_comments = re.sub(r"<!--.*?(?:-->|$)", lambda m: mask(m.group()), content, flags=re.DOTALL)
    return without_code_blocks(without_comments)


def clean_target(target):
    if target.startswith("<") and target.endswith(">"):
        target = target[1:-1]
    return unescape(ESCAPE.sub(r"\1", target))


def reference_key(label):
    return " ".join(label.split()).casefold()


def definitions(content):
    result = {}
    for match in DEFINITION.finditer(content):
        result.setdefault(reference_key(match["label"]), clean_target(match["target"]))
    return result


def links(content, references):
    content = DEFINITION.sub(lambda m: mask(m.group()), content)
    content = INLINE_CODE.sub(lambda m: mask(m.group()), content)
    balises = Tags(content)
    for match in LINK_SYNTAX.finditer(content):
        target = match["target"]
        if target is not None:
            target = clean_target(target)
        else:
            target = references.get(reference_key(match["reference"] or match["label"]))
        if target is not None:
            yield Link(target, content.count("\n", 0, match.start()) + 1, bool(match["image"]))
    for match in AUTOLINK.finditer(content):
        yield Link(match[1], content.count("\n", 0, match.start()) + 1)
    yield from balises.links


def headings(content):
    previous = ""
    for line in content.splitlines():
        match = ATX_HEADING.fullmatch(line)
        if match:
            yield match[1]
            previous = ""
        elif previous and SETEXT_HEADING.fullmatch(line):
            yield previous
            previous = ""
        elif line.strip() and not line.lstrip().startswith(("|", "#")):
            previous = line.strip()
        else:
            previous = ""


def heading_anchor(heading):
    heading = LINK_SYNTAX.sub(lambda m: m["label"] if m["target"] is not None else m.group(), heading)
    heading = unescape(re.sub(r"<[^>]*>", "", heading)).lower()
    heading = re.sub(r"(?<!\w)(_+)(\S(?:.*?\S)?)\1(?!\w)", r"\2", heading)
    return "".join(
        "-" if character == " " else character
        for character in heading
        if character in " _-" or unicodedata.category(character)[0] in "LMN"
    )


def anchors(content):
    explicit = Tags(INLINE_CODE.sub(lambda m: mask(m.group()), content)).anchors
    generated = set()
    for heading in headings(content):
        base = heading_anchor(heading)
        anchor = base
        suffix = 1
        while anchor in generated:
            anchor = f"{base}-{suffix}"
            suffix += 1
        generated.add(anchor)
    return explicit | generated

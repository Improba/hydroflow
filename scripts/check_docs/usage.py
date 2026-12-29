"""Static checks for the English README and the preregistered studio missions."""

import re
import tomllib
from html import unescape
from pathlib import PurePosixPath

from . import markdown

ROOT = PurePosixPath("validation/usage")
README = PurePosixPath("README.md")
TERMS = ROOT / "readme/terms.toml"
RUBRIC = ROOT / "readme/rubric.toml"
PROTOCOL = ROOT / "protocol.toml"
ROLES = {"engineer", "reviewer", "newcomer"}
KINDS = {"reference", "read", "compare", "quality", "recovery", "provenance"}
FIXTURES = {"offline_example", "completed_study", "paired_studies", "failed_convergence", "invalid_terrain"}
WORD = re.compile(r"[^\W_]+(?:[-'’][^\W_]+)*")
BLOCK = re.compile(r"^\s*(?:#{1,6}\s|[-*+]\s|\d+[.)]\s|\||>)")


def sentences(content):
    """Keep the text of links, join wrapped prose and separate headings, list items and table cells."""
    text = markdown.DEFINITION.sub("", markdown.prepare(content))
    text = markdown.LINK_SYNTAX.sub(lambda match: match["label"], text)
    text = unescape(re.sub(r"<[^>]*>", "", text)).translate(str.maketrans("", "", "*_`"))
    blocks = []
    for line in text.splitlines():
        if not line.strip() or BLOCK.match(line) or not blocks or not blocks[-1]:
            blocks.append(line.strip())
        else:
            blocks[-1] += " " + line.strip()
    for block in blocks:
        block = re.sub(r"^\d+[.)]\s+", "", block)
        for sentence in re.split(r"(?<=[.!?])\s+|\|", block):
            if WORD.search(sentence):
                yield " ".join(sentence.split())


def prose_errors(content, rules):
    terms = rules.get("terms")
    limit = rules.get("max_sentence_words")
    if type(limit) is not int or limit < 1 or not isinstance(terms, dict) or not terms:
        yield f"{TERMS}: specify a positive sentence length and a nonempty terms table"
        return
    lines = list(sentences(content))
    for line in lines:
        length = len(WORD.findall(line))
        if length > limit:
            yield f"{README}: sentence has {length} words (limit {limit}): {line[:64]}"
    prose = "\n".join(lines)
    for term, meaning in terms.items():
        if not term.strip() or not isinstance(meaning, str) or not meaning.strip():
            yield f"{TERMS}: empty term or definition"
            continue
        found = re.search(rf"(?<!\w){re.escape(term)}s?(?!\w)", prose, re.IGNORECASE)
        if found:
            definition = rf"(?: (?:is|are) |, | \(){re.escape(meaning)}(?!\w)"
            if not re.match(definition, prose[found.end():], re.IGNORECASE):
                yield f"{README}: define {term!r} in plain language at first use"


def strings(values):
    return isinstance(values, list) and values and all(isinstance(s, str) and s.strip() for s in values)


def rubric_errors(data):
    if data.get("version") != 2 or "providers" in data:
        yield f"{RUBRIC}: expected independent model criteria, version 2"
    required = {
        "readers": 3, "main_models": 2, "small_model_required": True, "summary_sentences": 5,
        "min_correct_per_reader": 8, "max_misconceptions_per_reader": 0, "max_undefined_terms": 0,
    }
    if any(data.get(k) != v for k, v in required.items()) or not strings(data.get("summary_ideas")):
        yield f"{RUBRIC}: expected summary ideas and README review criteria"
    if not strings([data.get("reader_instruction"), data.get("grading")]):
        yield f"{RUBRIC}: missing instructions for the reader or judge"
    questions = data.get("questions")
    if not isinstance(questions, list) or len(questions) != 10:
        yield f"{RUBRIC}: expected ten questions"
        return
    for i, question in enumerate(questions, 1):
        if not isinstance(question, dict) or question.get("id") != i or not strings(
            [question.get("question"), question.get("answer")]
        ):
            yield f"{RUBRIC}: incomplete question {i}"


def mission_errors(data, name):
    """Validate a mission without executing it or exposing its answer key to a tester."""
    if data.get("id") != name or not re.fullmatch(r"[a-z][a-z0-9-]*", name):
        yield "mission id must match filename"
    if data.get("persona") not in sorted(ROLES) or data.get("kind") not in sorted(KINDS):
        yield "unknown persona or mission kind"
    reference = data.get("kind") == "reference"
    if data.get("start") != ("readme_only" if reference else "written_assignment"):
        yield "wrong starting point"
    if data.get("fixture") not in sorted(FIXTURES) or not strings([data.get("task")]):
        yield "missing task or unknown fixture"
    path, budget = data.get("reference_path"), data.get("budget")
    duration = 600 if reference or data.get("kind") == "recovery" else 300
    if not strings(path) or not isinstance(budget, dict) or budget.get("actions") != 3 * len(path):
        yield "missing reference path or incorrect action budget"
    if not isinstance(budget, dict) or budget.get("seconds") != duration:
        yield "incorrect time budget"
    checks = data.get("checks")
    if not isinstance(checks, dict) or not checks:
        yield "missing machine-verifiable checks"
    else:
        for key, value in checks.items():
            if key == "fixture_inputs" and reference:
                continue
            if key == "original_unchanged" and value is True:
                continue
            if key not in {"archives_valid", "changed_inputs", "observed_in_order"} or not strings(value):
                yield "invalid machine-verifiable check"
        if reference and checks.get("archives_valid") != ["original", "copy"]:
            yield "both archives are required"
        if reference:
            only_flow = checks.get("changed_inputs") == ["incoming_flow"]
            if checks.get("original_unchanged") is not True or not only_flow:
                yield "verify the unchanged original and only the incoming flow change in its copy"
            expected = {"original": "offline_example.original", "copy": "offline_example.reduced"}
            if data.get("fixture") != "offline_example" or checks.get("fixture_inputs") != expected:
                yield "verify both input digests against the prescribed fixture"
    questions = data.get("questions")
    if not isinstance(questions, list) or not questions:
        yield "missing reading questions"
        return
    seen = set()
    for item in questions:
        if not isinstance(item, dict) or not strings([item.get(k) for k in ("id", "text", "expected")]):
            yield "incomplete reading question"
            continue
        if item["id"] in seen or item.get("compare") not in ("exact", "depth_m"):
            yield "duplicate question id or unknown comparison"
        seen.add(item["id"])
        if not re.fullmatch(r"[a-z_]+(?:\.[a-z_]+)+", item["expected"]):
            yield "expected answer must identify an observation"


def protocol_errors(data, missions):
    execution = data.get("execution")
    counts = data.get("public_missions"), data.get("reserved_missions")
    if counts != (len(missions), len(missions) // 2) or len(missions) % 2:
        yield f"{PROTOCOL}: one third of all missions must be held in reserve"
    if not isinstance(execution, dict):
        yield f"{PROTOCOL}: missing execution policy"
        return
    if data.get("version") != 2 or "providers" in execution:
        yield f"{PROTOCOL}: expected independent model criteria, version 2"
    required = {"main_models": 2, "small_model_required": True, "passes_per_model_per_mission": 3,
                "max_passes_per_execution": 50, "fresh_session": True, "budget_exhaustion": "fail"}
    if any(execution.get(key) != value for key, value in required.items()):
        yield f"{PROTOCOL}: invalid execution policy"
    batches = execution.get("public_batches")
    if not isinstance(batches, list) or not all(strings(batch) for batch in batches):
        yield f"{PROTOCOL}: expected nonempty mission batches"
    elif sorted(name for batch in batches for name in batch) != sorted(missions):
        yield f"{PROTOCOL}: schedule every public mission exactly once"
    elif any(len(batch) * 9 > 50 for batch in batches):
        yield f"{PROTOCOL}: batch exceeds 50 passes"
    if data.get("mandatory") != dict(reference_successes_per_main_model=2, max_wrong_readings=0,
                                     max_unhandled_console_errors=0):
        yield f"{PROTOCOL}: missing mandatory thresholds"
    if data.get("reading") != dict(decimal_places_m=2, rounding="nearest_ties_away_from_zero",
                                   missing_or_nonfinite="fail"):
        yield f"{PROTOCOL}: invalid depth comparison or missing value policy"
    observations = data.get("observations")
    if not isinstance(observations, dict) or not strings(observations.get("record")):
        yield f"{PROTOCOL}: missing observations"
    elif observations.get("action_ratio") != 2 or observations.get("revisit_count") != 3:
        yield f"{PROTOCOL}: incorrect thresholds for difficulty observations"


def check(repository):
    files = repository.files
    # Minimal git repositories in unrelated documentation tests have no usage suite or root README.
    if README not in files and not any(ROOT in path.parents for path in files):
        return
    parsed = {}
    for path in sorted(files):
        if ROOT not in path.parents or path.suffix != ".toml":
            continue
        try:
            parsed[path] = tomllib.loads(files[path] or "")
        except tomllib.TOMLDecodeError as error:
            yield f"{path}: {error}"
    for path in (README, TERMS, RUBRIC, PROTOCOL):
        if not files.get(path):
            yield f"{path}: missing or empty file"
    yield from prose_errors(files.get(README) or "", parsed.get(TERMS, {}))
    yield from rubric_errors(parsed.get(RUBRIC, {}))
    roles, missions, kinds = set(), [], set()
    for path, data in parsed.items():
        if path.parent == ROOT / "personas":
            roles.add(path.stem)
            if data.get("id") != path.stem or not strings([data.get("role"), data.get("brief")]):
                yield f"{path}: incomplete or mismatched persona"
        elif path.parent == ROOT / "missions":
            missions.append(path.stem)
            if isinstance(data.get("kind"), str):
                kinds.add(data["kind"])
            for error in mission_errors(data, path.stem):
                yield f"{path}: {error}"
    if roles != ROLES or kinds != KINDS:
        yield f"{ROOT}: missing or unexpected roles or mission kinds"
    yield from protocol_errors(parsed.get(PROTOCOL, {}), missions)

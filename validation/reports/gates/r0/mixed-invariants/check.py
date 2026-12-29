"""Verify the R0 mixed-case split and emit a review-only migration preview."""

import argparse
import difflib
import hashlib
import json
import math
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from decimal import Decimal
from pathlib import Path


FOLDER = Path(__file__).resolve().parent
AUDIT = "seuils/audit-seuils2.txt"
REPLAY = "threshold-review/targeted-replay.json"
EVIDENCE = {
    AUDIT: "6a44f50e67603a87287f8180a05421ae3e545680839a69578df23a6f1e66d8d0",
    REPLAY: "2574b2bc0b2ad191a6fc7059c1c293f4b3c95e353e903336dd90ac933ba100bb",
}
CASES = {
    "a05-rupture-fond-mouille": (
        "5c2b1092fe447108c6186b2fabbf9a4584e0d2e50de6a7ef8b45754b58acb333",
        "The scheme reproduces the rarefaction, shock and intermediate state at the oracle error level.",
        "Exchanging the coordinate axes preserves depth on the transposed strip at the final time.",
    ),
    "a06-rupture-fond-sec": (
        "678df48b11bbd64f7b60b0a866463d08fa3dbf089b671108b888be5cfd01aaaf",
        "The scheme reproduces the advancing dry front at the oracle error level.",
        "Depth stays nonnegative and exchanging the coordinate axes preserves final depth.",
    ),
    "a10-mise-au-repos": (
        "2de31fe22e9d8a571a8d1632bdecfe2aca2a217c854066b5b94a80a50d176cf6",
        "The frictional decay of longitudinal discharge follows the reference at the oracle error level.",
        "Implicit Manning friction preserves the sign of the longitudinal discharge.",
    ),
    "a11-thacker-plan": (
        "00d7dbf5c5d02971a502a1a8cbee6a4f54a58108eb5001b7a335255f93f06782",
        "The case checks depth and discharge errors after one period of planar Thacker oscillation.",
        "The closed basin conserves volume and stays nonnegative through one period.",
    ),
    "l02-thacker-dix-periodes": (
        "4d6da6b56e027415aaa9688252e6320d831e89c16c082e68a50ad1bda0c051ea",
        "The case checks depth, amplitude drift and spurious surface oscillations over ten periods.",
        "Each closed basin conserves its own initial volume through ten periods.",
    ),
}
EXACT = {
    "negative-depth-part", "discharge-sign-changes", "max-transposition-gap", "relative-volume-drift",
}
CAPS = {
    "min-depth": ("0", "injected_negative_depth",
                  "Nonnegative depth requires the negative part of the minimum to be exactly zero."),
    "sign-changes": ("0", "injected_flipped_friction_sign",
                     "Sign preservation allows zero reversals."),
    "transposition": ("1e-14", "injected_one_cell_shift",
                      "Historical bound rounded up to a power of ten "
                      "from 10 x {} steps x 2.2e-16 x 0.005 m."),
    "volume-drift": ("1e-12", "injected_one_cell_mass_loss",
                     "Historical bound rounded up to a power of ten from 10 x 385 steps x 2.2e-16 x 1."),
}
EXPECTED = {
    "a05": {"transposition"}, "a06": {"transposition", "min-depth"}, "a10": {"sign-changes"},
    "a11": {"min-depth", "volume-drift"}, "l02": {"volume-drift-planar", "volume-drift-radial"},
}


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def digest(content):
    return hashlib.sha256(content.encode("utf-8") if isinstance(content, str) else content).hexdigest()


def read_pinned(path, sha256):
    content = path.read_bytes()
    require(digest(content) == sha256, f"Source digest mismatch: {path}")
    return content.decode("utf-8")


def case_parts(content):
    case = tomllib.loads(content)
    head, sep, body = content.partition("[[metric]]\n")
    require(sep, f"Missing metrics: {case['id']}")
    blocks, sep, verification = (sep + body).partition("[verification]\n")
    require(sep, f"Missing verification: {case['id']}")
    blocks = re.findall(r"^\[\[metric\]\]\n.*?(?=^\[\[metric\]\]\n|\Z)", blocks, re.M | re.S)
    metrics = {tomllib.loads(block)["metric"][0]["name"]: block for block in blocks}
    require(len(metrics) == len(case["metric"]), f"Invalid or duplicate metric blocks: {case['id']}")
    return head, metrics, sep + verification


def setup_section(content):
    return content.partition("[setup]\n")[2].partition("[reference]\n")[0]


def replace_field(head, field, value):
    assignment = f"{field} = {json.dumps(value)}"
    changed, count = re.subn(rf"^{field} = .*?$", lambda _: assignment, head, flags=re.M)
    require(count == 1, f"Missing or duplicate field: {field}")
    return changed


def audit_caps(root):
    audit = read_pinned(root / "validation/reports/gates/r0" / AUDIT, EVIDENCE[AUDIT])
    replay = read_pinned(root / "validation/reports/gates/r0" / REPLAY, EVIDENCE[REPLAY])
    rows = {
        (case, metric): cap
        for case, metric, cap in re.findall(
            r"^(\S+)\s+(\S+)\s+\S+\s+(\S+) max\s+floating-point ", audit, re.M
        )
    }
    replay = json.loads(replay)
    for case_id, (sha256, _, _) in CASES.items():
        short_id = case_id.split("-")[0]
        if short_id != "l02":
            require(replay["case_sha256"][short_id] == sha256, f"Replay setup mismatch: {case_id}")
    events = replay["results"]["witnesses"]
    return rows, {(event["case"], event["metric"]): event for event in events}


def finite(value):
    require(type(value) in (float, int) and math.isfinite(value), "Missing or nonfinite observation")
    return value


def below(value, cap):
    require(finite(value) >= 0 and finite(cap) >= 0, "Negative deviation or tolerance")
    return value <= cap


def threshold_block(case_id, metric, rows, witnesses):
    name = metric["name"]
    require(not metric.get("threshold"), f"Unexpected existing threshold: {case_id}/{name}")
    if name not in CAPS:
        require(case_id.startswith("l02") and name in EXPECTED["l02"], f"Missing cap for {case_id}/{name}")
        require((case_id, name) not in rows and (case_id, name) not in witnesses,
                f"Unexpected evidence: {name}")
        return "", {"candidate": None, "status": "pending", "reason": "No historical cap for this setup"}

    cap, fault_key, rationale = CAPS[name]
    if name == "transposition":
        steps = 135 if case_id.startswith("a05") else 154
        rationale = rationale.format(steps)
        check_roundoff_cap(cap, steps, "0.005")
    if name == "volume-drift":
        check_roundoff_cap(cap, 385, "1")
    key = case_id, name
    event = witnesses[key]
    cap_value = float(cap)
    require(float(rows[key]) == cap_value == event["old_candidate"], f"Archive threshold disagreement: {key}")
    require(below(event["nominal"], cap_value), f"Archived nominal exceeds proposed cap: {key}")
    require(not below(event[fault_key], cap_value),
            f"Archived negative control within proposed cap: {key}")
    block = (
        "\n[[metric.threshold]]\n"
        'config = "order1"\n'
        'kind = "max"\n'
        f"value = {cap}\n"
        'basis = "floating-point"\n'
        f"justification = {json.dumps(rationale)}\n\n"
    )
    return block, {
        "candidate": cap_value, "status": "unfrozen", "nominal": event["nominal"], "fault": event[fault_key],
        "fault_key": fault_key, "basis": "floating-point",
    }


def check_roundoff_cap(cap, steps, scale):
    estimate = 10 * steps * Decimal("2.2e-16") * Decimal(scale)
    ceiling = Decimal(cap)
    require(ceiling / 10 < estimate <= ceiling, "Historical cap fails roundoff rule")


def verify_pair(source_text, parent_text, exact_text, exact_id, bounds):
    source, parent, exact = map(tomllib.loads, (source_text, parent_text, exact_text))
    require(parent["status"] == exact["status"] == source["status"] == "draft", "Preview must stay draft")
    require(parent["family"] == source["family"] == "error-level", "Changed parent family")
    require(parent["class"] == source["class"], "Changed parent class")
    require(exact["id"] == exact_id and exact["family"] == "exact-invariant", "Wrong exact companion")
    require(exact["class"] == "non-negotiable" and exact["reference"]["kind"] == "exact",
            "Exact class/reference")
    for field in ("setup", "profile", "model", "requires"):
        require(parent[field] == exact[field] == source[field], f"Pair differs on {field}")
    for text in (parent_text, exact_text):
        require(setup_section(text) == setup_section(source_text), "Setup bytes differ within pair")
    require(parent["reference"] == source["reference"], "Changed parent reference")
    exact_original = [m for m in source["metric"] if m.get("observable") in EXACT]
    accuracy_original = [m for m in source["metric"] if m.get("observable") not in EXACT]
    require(parent["metric"] == accuracy_original, "Changed or removed an accuracy metric")
    for metric in parent["metric"]:
        for threshold in metric.get("threshold", []):
            require(threshold["basis"] in ("oracle", "third-party"), "Invalid accuracy threshold basis")
    exact_body = [{k: v for k, v in metric.items() if k != "threshold"} for metric in exact["metric"]]
    require(exact_body == exact_original, "Changed or removed an invariant metric")
    for metric in exact["metric"]:
        name = metric["name"]
        candidate = bounds[name]["candidate"]
        thresholds = metric.get("threshold", [])
        if candidate is None:
            require(not thresholds, f"Unqualified cap: {name}")
        else:
            require(len(thresholds) == 1, f"Missing or duplicate cap: {name}")
            threshold = thresholds[0]
            expected = candidate, "floating-point", "max", "order1"
            actual = tuple(threshold[field] for field in ("value", "basis", "kind", "config"))
            require(actual == expected, f"Changed historical cap: {name}")


def preview(root):
    rows, witnesses = audit_caps(root)
    cases = root / "validation/cases"
    found = set()
    for path in sorted(cases.glob("*/case.toml")):
        case = tomllib.loads(path.read_text(encoding="utf-8"))
        if case["family"] == "error-level" and any(m.get("observable") in EXACT for m in case["metric"]):
            found.add(case["id"])
    require(found == set(CASES), "Unexpected mixed error-level case inventory")
    records, changes = {}, {}
    for case_id, (sha256, accuracy_claim, exact_claim) in CASES.items():
        relative = f"validation/cases/{case_id}/case.toml"
        source = read_pinned(root / relative, sha256)
        case = tomllib.loads(source)
        head, blocks, verification = case_parts(source)
        exact_head = head.partition("[reference]\n")[0]
        exact_id = case_id + "-invariants"
        exact_path = f"validation/cases/{exact_id}/case.toml"
        require(not (root / exact_path).exists(), f"Companion already exists: {exact_id}")
        for field, value in {
            "id": exact_id, "title": f"{case['title']} (exact controls)", "proves": exact_claim,
            "family": "exact-invariant", "class": "non-negotiable",
        }.items():
            exact_head = replace_field(exact_head, field, value)
        exact_head += '[reference]\nkind = "exact"\n'
        exact_head += f'note = "Discrete checks on the identical setup used by {case_id}."\n\n'
        parent_body, exact_body, bounds = [], [], {}
        for metric in case["metric"]:
            name = metric["name"]
            block = blocks[name]
            if metric.get("observable") in EXACT:
                require(metric["kind"] == "scalar", f"Unexpected invariant kind: {case_id}/{name}")
                threshold, bounds[name] = threshold_block(case_id, metric, rows, witnesses)
                exact_body.append(block.rstrip() + "\n" + threshold + ("\n" if not threshold else ""))
            else:
                parent_body.append(block)
        require(set(bounds) == EXPECTED[case_id.split("-")[0]], f"Unexpected invariant inventory: {case_id}")
        parent = replace_field(head, "proves", accuracy_claim) + "".join(parent_body) + verification
        exact = exact_head + "".join(exact_body) + verification
        verify_pair(source, parent, exact, exact_id, bounds)
        changes[relative] = (source, parent)
        changes[exact_path] = ("", exact)
        records[case_id] = {
            "source_sha256": sha256, "setup_sha256": digest(setup_section(source)),
            "accuracy_class": case["class"], "companion": exact_id, "companion_class": "non-negotiable",
            "profile": case["profile"], "status": "draft", "exact_checks": bounds,
        }
    return records, changes


def patch_text(changes):
    return "".join(
        line
        for path, (old, new) in changes.items()
        for line in difflib.unified_diff(
            old.splitlines(keepends=True), new.splitlines(keepends=True),
            fromfile=f"a/{path}" if old else "/dev/null", tofile=f"b/{path}",
        )
    )


def run_xtask(executable, root, *arguments, reject=None):
    command = [str(executable.resolve()), "--root", str(root), "--no-git", *arguments]
    result = subprocess.run(command, capture_output=True, text=True, timeout=30)
    if reject is not None:
        require(result.returncode == 1 and reject in result.stderr, result.stdout + result.stderr)
        return result.stderr
    require(result.returncode == 0, result.stdout + result.stderr)
    return result.stdout


def dry_run(root, executable, records, changes):
    with tempfile.TemporaryDirectory(prefix="hydroflow-mixed-") as directory:
        scratch = Path(directory)
        for item in ("docs", "data", "validation/cases", "validation/references"):
            skip = shutil.ignore_patterns("cache") if item == "data" else None
            shutil.copytree(root / item, scratch / item, ignore=skip)
        lockfile = scratch / "validation/cases.lock"
        shutil.copyfile(root / "validation/cases.lock", lockfile)
        for path, (_, content) in changes.items():
            path = scratch / path
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")
        run_xtask(executable, scratch, "check")
        run_xtask(executable, scratch, "matrix")
        run_xtask(executable, scratch, "matrix", "--check")
        cases = json.loads(run_xtask(executable, scratch, "list", "--json"))
        require(all(case["status"] == "draft" for case in cases), "Preview would contain a non-draft case")
        require(lockfile.read_bytes() == (root / "validation/cases.lock").read_bytes(), "Changed cases lock")
        for profile in ("smoke", "standard"):
            selected = {
                case["id"]
                for case in json.loads(run_xtask(executable, scratch, "list", "--profile", profile, "--json"))
            }
            for case, record in records.items():
                included = record["profile"] == "smoke" or profile == "standard"
                require((case in selected) == (record["companion"] in selected) == included,
                        f"Pair profile selection differs: {case}/{profile}")

        parent = scratch / "validation/cases/a11-thacker-plan/case.toml"
        parent_bytes = parent.read_text(encoding="utf-8")
        bad_accuracy = (
            '[[metric.threshold]]\nconfig = "order1"\nkind = "max"\nvalue = 1e-12\n'
            'basis = "floating-point"\njustification = "Fault fixture."\n\n'
        )
        parent.write_text(parent_bytes.replace("[verification]", bad_accuracy + "[verification]"),
                          encoding="utf-8")
        run_xtask(executable, scratch, "check",
                  reject="base floating-point refusée pour la famille error-level")
        parent.write_text(parent_bytes, encoding="utf-8")
        exact = scratch / "validation/cases/a11-thacker-plan-invariants/case.toml"
        exact_text = exact.read_text(encoding="utf-8")
        optional = exact_text.replace('class = "non-negotiable"', 'class = "pre-registered"')
        exact.write_text(optional, encoding="utf-8")
        run_xtask(executable, scratch, "check", reject="non-negotiable")
        return {
            "draft_cases": len(cases), "git_tracking_checked": False, "matrix_checked": True,
            "lockfile_preserved": True, "profiles_checked": ["smoke", "standard"],
            "negative_checks": ["floating-point accuracy threshold rejected", "optional invariant rejected"],
        }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=FOLDER.parents[4])
    parser.add_argument("--patch", action="store_true", help="Emit the draft migration patch instead of JSON")
    parser.add_argument("--xtask", type=Path, help="Run the migration in a disposable copy with this binary")
    args = parser.parse_args()
    if args.patch and args.xtask:
        parser.error("--patch and --xtask are mutually exclusive")
    records, changes = preview(args.root)
    patch = patch_text(changes)
    if args.patch:
        print(patch, end="")
    else:
        report = {"purpose": "R0 review-only migration", "archive_sha256": EVIDENCE,
                  "migration_patch_sha256": digest(patch), "cases": records}
        if args.xtask:
            report["xtask_dry_run"] = dry_run(args.root, args.xtask, records, changes)
        print(json.dumps(report, indent=2, allow_nan=False))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, subprocess.TimeoutExpired) as exc:
        sys.exit(f"Mixed invariant preview rejected: {exc}")

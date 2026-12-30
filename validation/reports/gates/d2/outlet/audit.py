"""Check the frozen scientific metrics, verdicts and adaptive-error record against D1."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import sys


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def summary(current):
    d1 = Path("validation/reports/gates/d1/evidence")
    reference = {"rapide": d1 / "rapide.json", "standard": Path("validation/reports/standard.json")}
    keys = ["id", "status", "verdict", "metrics", "thresholds", "reason", "missing_capabilities"]
    result = {"fields_compared": keys}
    for profile, ref in reference.items():
        prev = json.loads(ref.read_bytes())
        path = current / (profile + ".json")
        now = json.loads(path.read_bytes())
        assert now["worktree_dirty"] is False
        assert now["scientific_evidence"] and now["xtask_build_inputs_verified"]
        assert prev["profile"] == now["profile"] == profile
        assert prev["mode"] == now["mode"] == "scientific"
        assert now["filter"] is None
        before = [{key: row[key] for key in keys} for row in prev["cases"]]
        after = [{key: row[key] for key in keys} for row in now["cases"]]
        assert before == after, [row["id"] for row in after if row not in before]
        result[profile] = {
            "reference": prev["commit"], "revision": now["commit"],
            "reference_sha256": digest(ref), "current_sha256": digest(path),
            "verdicts": Counter(row["verdict"] for row in after),
            "matching_rows": len(after),
        }
    first = d1 / "pairs.json"
    second = current / "pairs.json"
    assert json.loads(first.read_bytes()) == json.loads(second.read_bytes())
    result["adaptive_pairs"] = {"reference_sha256": digest(first), "current_sha256": digest(second),
                                "same_json": True}
    return result


if __name__ == "__main__":
    print(json.dumps(summary(Path(sys.argv[1])), indent=2))

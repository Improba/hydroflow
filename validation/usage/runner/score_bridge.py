"""Invoke the independent scoring API against executor-owned records."""

import json
from pathlib import Path
import sys
import tomllib

DIRECTORY = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(DIRECTORY))

import scoring  # noqa: E402


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def mission(key):
    with (DIRECTORY / "missions" / f"{key}.toml").open("rb") as stream:
        return tomllib.load(stream)


def main():
    command, *args = sys.argv[1:]
    if command == "dry-fixture":
        return scoring.dry_fixture()
    if command == "preflight":
        key, path = args
        return scoring.preflight(mission(key), read(Path(path)))
    directory = Path(args[0])
    if command == "attempt":
        attempt = read(directory / "attempt.json")
        key = attempt["mission_id"]
        path = directory.parent / "fixtures" / f"{key}.json"
        fixture = read(path) if path.exists() else {}
        return scoring.score(mission(key), attempt, fixture, read(directory / "final-state.json"))
    if command == "aggregate":
        batch = read(directory / "batch.json")
        scores = [read(directory / row["id"] / "score.json") for row in batch["schedule"]]
        return scoring.aggregate(scores, batch["mission_ids"], batch["testers"])
    raise ValueError(f"Unknown scoring operation: {command}")


if __name__ == "__main__":
    print(json.dumps(main(), allow_nan=False))

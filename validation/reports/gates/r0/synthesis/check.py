"""Audit R-SYN estimates and deferrals. Historical controls need the full Git history."""

from decimal import Decimal
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[5]
PLANS = [f"docs/plans/d{i}.md" for i in range(3)]
DEFER = re.compile(
    r"(à fixer|ouvert, fixé) à la porte R0|(?:set|to be finali[sz]ed) at (?:the )?R0 gate", re.I
)


def check_markers(rev, expected):
    counts = []
    for path in PLANS:
        if rev:
            data = subprocess.check_output(["git", "show", f"{rev}:{path}"], cwd=ROOT, text=True)
        else:
            data = (ROOT / path).read_text()
        counts.append(sum(bool(DEFER.search(line)) for line in data.splitlines()))
    if counts != expected:
        raise ValueError(f"{rev or 'local'}: found {counts}, expected {expected}")
    print(rev or "local", "deferral lines", counts)


if __name__ == "__main__":
    check_markers("d0e4319", [7, 18, 25])
    check_markers("9d7b803", [7, 18, 25])
    check_markers(None, [0, 0, 0])
    for phase, (count, effort, cap) in enumerate([(10, 14, 14), (10, 15, 21), (11, 28, 28)]):
        text = (ROOT / PLANS[phase]).read_text()
        rows = re.findall(rf"^\| D{phase}-(\d+) \|.*?\| ([\d.]+) \|$", text, flags=re.M)
        if [int(k) for k, _ in rows] != list(range(1, count + 1)):
            raise ValueError(f"Check D{phase} work item numbering and cost table")
        if sum(Decimal(v) for _, v in rows) != effort or f"| Time cap | {cap} calendar days" not in text:
            raise ValueError(f"Check D{phase} effort and time cap")
        print(f"D{phase}: {count} baseline items, {effort} agent-days, {cap} calendar days")

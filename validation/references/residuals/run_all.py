"""Lance les neuf validations et écrit leur sortie complète dans REPORT.txt."""

from hashlib import sha256
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parent
DATA = ROOT.parent / "analytic" / "data"
NAMES = ("stoker", "ritter", "bump", "macdonald", "uniform_flow", "friction_decay",
         "thacker_planar", "thacker_radial", "simple_wave")
SAMPLES = (
    ("macdonald_jump_100.csv", "macdonald", "--case", "jump_100", "--cells", "400"),
    ("thacker_radial.csv", "thacker_radial", "--cells", "100"),
)


def run(args, cwd, report):
    result = subprocess.run([sys.executable, "-B", *args], cwd=cwd,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            text=True, encoding="utf-8", check=False)
    report.write(result.stdout)
    if result.stdout and not result.stdout.endswith("\n"):
        report.write("\n")
    report.write(f"Code de sortie {result.returncode} (attendu 0)\n")
    return result.returncode == 0


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def data_checks(report):
    checks = []
    report.write("\n[Empreintes des données]\n")
    manifest = dict((name, checksum) for checksum, name in
                    (line.split() for line in (DATA / "SHA256SUMS").read_text().splitlines()))
    present = {path.name for path in DATA.glob("*.csv")}
    missing, extra = sorted(manifest.keys() - present), sorted(present - manifest.keys())
    checks.append(not (missing or extra))
    report.write(f"Inventaire : {len(present)} CSV présents, {len(manifest)} attendus, "
                 f"manquants {missing}, supplémentaires {extra}\n")
    for filename in sorted(present & manifest.keys()):
        actual, expected = digest(DATA / filename), manifest[filename]
        checks.append(actual == expected)
        report.write(f"{filename} | {actual} | attendu {expected}\n")

    with TemporaryDirectory(prefix=".csv-", dir=ROOT) as temp:
        for filename, module, *args in SAMPLES:
            output = Path(temp) / filename
            report.write(f"\n[Régénération de {filename}]\n")
            succeeded = run(["-m", f"analytic.{module}", *args, "--out", str(output)],
                            ROOT.parent, report)
            actual = digest(output) if succeeded and output.is_file() else "fichier absent"
            expected = digest(DATA / filename) if filename in present else "original absent"
            checks.append(actual == expected and succeeded)
            report.write(f"{filename} régénéré | {actual} | attendu {expected}\n")
    return all(checks)


def main():
    report_path = ROOT / "REPORT.txt"
    with report_path.open("w", encoding="utf-8") as report:
        checks = []
        for name in NAMES:
            script = f"residual_{name}.py"
            report.write(f"\n[{script}]\n")
            passed = run([script], ROOT, report)
            checks.append(passed)
            print(f"{'OK' if passed else 'ÉCHEC'} | {script}")
        passed = data_checks(report)
        checks.append(passed)
        print(f"{'OK' if passed else 'ÉCHEC'} | empreintes CSV")
    return 0 if all(checks) else 1


if __name__ == "__main__":
    sys.exit(main())

"""Combine the exact harmonic inequalities with an independent sampled calculation."""

from fractions import Fraction
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys


HERE = Path(__file__).resolve().parent
SOURCES = ("wave_band.py", "check_wave_band.py", "measure_band.py")


def run(name):
    command = [sys.executable, "-I", "-B", str(HERE / name)]
    result = subprocess.run(command, capture_output=True, check=True, text=True)
    data = json.loads(result.stdout)
    if data["passed"] is not True:
        raise ValueError(f"{name} rejected its evidence")
    return data


def agreement(band, tests):
    """Match the two independent calculations at a given degree, including the horizon."""
    bounds = band["upper_bounds"]
    fields = float(Fraction(bounds["relative_elevation_and_discharge"]))
    return (
        tests["passed"] is True
        and tests["maximum_sampled_k"] == float(Fraction(band["K"]))
        and tests["required_minimum_m"] == 1 - float(Fraction(band["e"]))
        and tests["required_maximum_relative_bed_gain_error"] == float(Fraction(band["r"]))
        and tests["maximum_absolute_phase_cycles"] <= float(Fraction(bounds["phase_cycles"]))
        and tests["peak_absolute_elevation_error"][0] <= fields
        and tests["peak_absolute_discharge_over_c_error"][0] <= fields
        and tests["peak_pressure_error_relative_to_airy_bed_gain"][0]
        <= float(Fraction(bounds["relative_pressure"]))
    )


def main():
    digests = {name: sha256((HERE / name).read_bytes()).hexdigest() for name in SOURCES}
    proof = run("wave_band.py")
    samples = run("check_wave_band.py")
    numeric = samples["band_samples_by_polynomial_degree"]
    bands = proof["bands"]
    settings = samples["sampling"]
    if (
        proof["T"] != settings["last_time_s"]
        or Fraction(proof["dx"]) != settings["dx_m"]
        or Fraction(proof["dt"]) != settings["dt_s"]
        or proof["shear"] != 0
        or [band["degree"] for band in bands] != [3, 5]
        or set(numeric) != {"3", "5"}
    ):
        raise ValueError("Incompatible band definitions")
    for band in bands:
        tests = numeric[str(band["degree"])]
        corrupted = {**tests, "peak_absolute_elevation_error": [1.0, 0.1, 0.0]}
        if agreement(band, corrupted):
            raise ValueError("Missed inconsistent sampled error")
        if not agreement(band, tests):
            raise ValueError("Numerical check contradicts the stated bounds")
    print(json.dumps({
        "scope": "Uniform harmonics at rest, no prediction of relative errors at a probe",
        "sha256": digests,
        "proof": proof,
        "samples": samples,
        "inconsistent_peak_rejected": True,
        "passed": True,
    }, indent=2, allow_nan=False, sort_keys=True))


if __name__ == "__main__":
    main()
